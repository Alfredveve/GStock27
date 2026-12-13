//! Lecture d'un fichier importé (première feuille xlsx ou CSV) en lignes de texte, et parseurs
//! de valeurs. Les montants ne passent jamais par un flottant au-delà de la cellule Excel.

use std::collections::HashMap;

use rust_decimal::Decimal;

use crate::dto::import::RowError;

/// Lignes de données acceptées au plus (hors en-têtes et lignes vides).
pub const MAX_ROWS: usize = 5_000;
const MAX_SCALE: u32 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileFormat {
    Xlsx,
    Csv,
}

pub const XLSX_CONTENT_TYPE: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

impl FileFormat {
    pub fn from_content_type(ct: &str) -> Option<FileFormat> {
        let mime = ct
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        match mime.as_str() {
            XLSX_CONTENT_TYPE => Some(Self::Xlsx),
            "text/csv" | "application/csv" => Some(Self::Csv),
            _ => None,
        }
    }
}

/// Colonne attendue d'un type d'import (`label` = en-tête du modèle).
#[derive(Debug, Clone, Copy)]
pub struct Column {
    pub key: &'static str,
    pub label: &'static str,
    pub required: bool,
    pub help: &'static str,
}

/// Ligne de données : valeurs trimées par clé de colonne.
#[derive(Debug, Clone)]
pub struct Row {
    pub line: u32,
    values: HashMap<&'static str, String>,
}

impl Row {
    /// Valeur de la cellule, `None` si vide ou colonne absente.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.values
            .get(key)
            .map(String::as_str)
            .filter(|v| !v.is_empty())
    }
}

#[derive(Debug, Clone)]
pub struct Sheet {
    pub rows: Vec<Row>,
}

/// Lit le fichier : ligne 1 = en-têtes, rapprochés des `columns` par `normalize_header`.
pub fn read(bytes: &[u8], format: FileFormat, columns: &[Column]) -> Result<Sheet, Vec<RowError>> {
    let raw = match format {
        FileFormat::Xlsx => read_xlsx(bytes),
        FileFormat::Csv => read_csv(bytes),
    }
    .map_err(|e| vec![e])?;
    build(raw, columns)
}

/// Lignes brutes : (numéro de ligne du fichier, cellules).
type RawRows = Vec<(u32, Vec<String>)>;

fn unreadable(msg: impl Into<String>) -> RowError {
    RowError::new(0, None, "UNREADABLE_FILE", msg)
}

fn read_xlsx(bytes: &[u8]) -> Result<RawRows, RowError> {
    use calamine::{Data, Reader, Xlsx};
    let mut wb: Xlsx<_> = Xlsx::new(std::io::Cursor::new(bytes))
        .map_err(|e| unreadable(format!("fichier Excel illisible : {e}")))?;
    let range = match wb.worksheet_range_at(0) {
        Some(r) => r.map_err(|e| unreadable(format!("feuille illisible : {e}")))?,
        None => return Err(unreadable("le classeur ne contient aucune feuille")),
    };
    let (row0, col0) = range.start().unwrap_or((0, 0));
    let mut out = Vec::new();
    for (i, cells) in range.rows().enumerate() {
        let mut values = vec![String::new(); col0 as usize];
        values.extend(cells.iter().map(|c| match c {
            Data::Empty => String::new(),
            Data::String(s) => s.clone(),
            Data::Int(n) => n.to_string(),
            // Représentation décimale la plus courte (1250.5 → "1250.5", 1250.0 → "1250").
            Data::Float(f) => f.to_string(),
            Data::Bool(b) => if *b { "oui" } else { "non" }.to_owned(),
            other => other.to_string(),
        }));
        let line = row0 as usize + i + 1;
        out.push((u32::try_from(line).unwrap_or(u32::MAX), values));
    }
    Ok(out)
}

fn read_csv(bytes: &[u8]) -> Result<RawRows, RowError> {
    let text =
        std::str::from_utf8(bytes).map_err(|_| unreadable("fichier CSV non encodé en UTF-8"))?;
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    // Fins de ligne CRLF ramenées à LF : numéros de ligne exacts (Excel exporte en CRLF).
    let text = text.replace("\r\n", "\n");
    let text = text.as_str();
    let header = text.lines().next().unwrap_or("");
    let delimiter = if header.matches(';').count() > header.matches(',').count() {
        b';'
    } else {
        b','
    };
    let mut rdr = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .has_headers(false)
        .flexible(true)
        .from_reader(text.as_bytes());
    let mut out = Vec::new();
    for rec in rdr.records() {
        let rec = rec.map_err(|e| unreadable(format!("CSV illisible : {e}")))?;
        let line = rec.position().map_or(0, |p| p.line());
        out.push((
            u32::try_from(line).unwrap_or(u32::MAX),
            rec.iter().map(str::to_owned).collect(),
        ));
    }
    Ok(out)
}

fn build(raw: RawRows, columns: &[Column]) -> Result<Sheet, Vec<RowError>> {
    let mut it = raw
        .into_iter()
        .filter(|(_, cells)| cells.iter().any(|c| !c.trim().is_empty()));
    let Some((header_line, headers)) = it.next() else {
        return Err(vec![RowError::new(1, None, "EMPTY_FILE", "fichier vide")]);
    };
    let normalized: Vec<String> = headers.iter().map(|h| normalize_header(h)).collect();
    let mut index: Vec<(&'static str, usize)> = Vec::new();
    let mut errors = Vec::new();
    for c in columns {
        let want = normalize_header(c.label);
        match normalized.iter().position(|h| *h == want) {
            Some(i) => index.push((c.key, i)),
            None if c.required => errors.push(RowError::new(
                header_line,
                Some(c.label),
                "MISSING_COLUMN",
                format!("colonne « {} » absente", c.label),
            )),
            None => {}
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    let mut rows = Vec::new();
    for (line, cells) in it {
        if rows.len() == MAX_ROWS {
            return Err(vec![RowError::new(
                0,
                None,
                "TOO_MANY_ROWS",
                format!("{MAX_ROWS} lignes de données au plus"),
            )]);
        }
        let values = index
            .iter()
            .map(|&(key, i)| (key, cells.get(i).map_or("", |v| v.trim()).to_owned()))
            .collect();
        rows.push(Row { line, values });
    }
    Ok(Sheet { rows })
}

/// En-tête comparable : minuscules, sans accents, espaces simples.
pub fn normalize_header(h: &str) -> String {
    let folded: String = h
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'â' | 'ä' | 'á' | 'ã' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' | 'í' | 'ì' => 'i',
            'ô' | 'ö' | 'ó' | 'ò' | 'õ' => 'o',
            'ù' | 'û' | 'ü' | 'ú' => 'u',
            'ç' => 'c',
            'ÿ' => 'y',
            'ñ' => 'n',
            c => c,
        })
        .collect();
    folded.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn parse_decimal(v: &str) -> Result<Decimal, String> {
    let cleaned: String = v
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '\u{00A0}' && *c != '\u{202F}')
        .map(|c| if c == ',' { '.' } else { c })
        .collect();
    let d: Decimal = cleaned
        .parse()
        .map_err(|_| format!("« {v} » n'est pas un nombre"))?;
    let d = d.normalize();
    if d.scale() > MAX_SCALE {
        return Err(format!("« {v} » : {MAX_SCALE} décimales au plus"));
    }
    Ok(d)
}

/// Montant ≥ 0, 4 décimales au plus.
pub fn money(v: &str) -> Result<Decimal, String> {
    let d = parse_decimal(v)?;
    if d.is_sign_negative() && !d.is_zero() {
        return Err(format!("« {v} » doit être positif ou nul"));
    }
    Ok(d)
}

/// Montant signé, 4 décimales au plus.
pub fn signed_money(v: &str) -> Result<Decimal, String> {
    parse_decimal(v)
}

/// Entier strictement positif.
pub fn positive_int(v: &str) -> Result<i64, String> {
    let cleaned: String = v
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '\u{00A0}' && *c != '\u{202F}')
        .collect();
    match cleaned.parse::<i64>() {
        Ok(n) if n > 0 => Ok(n),
        _ => Err(format!("« {v} » doit être un entier supérieur à 0")),
    }
}

/// oui/non, 1/0, vrai/faux (insensible à la casse).
pub fn boolean(v: &str) -> Result<bool, String> {
    match normalize_header(v).as_str() {
        "oui" | "1" | "vrai" => Ok(true),
        "non" | "0" | "faux" => Ok(false),
        _ => Err(format!("« {v} » : attendu oui ou non")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    const COLS: &[Column] = &[
        Column {
            key: "sku",
            label: "SKU",
            required: true,
            help: "",
        },
        Column {
            key: "price_retail",
            label: "Prix détail",
            required: false,
            help: "",
        },
    ];

    fn dec(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap_or_default()
    }

    #[test]
    fn csv_excel_fr() {
        let bytes = "\u{FEFF}SKU;Prix détail\r\nBIERE-65;1 234,50\r\n".as_bytes();
        let sheet = read(bytes, FileFormat::Csv, COLS).expect("lecture");
        assert_eq!(sheet.rows.len(), 1);
        let row = &sheet.rows[0];
        assert_eq!(row.line, 2);
        assert_eq!(row.get("sku"), Some("BIERE-65"));
        assert_eq!(
            money(row.get("price_retail").unwrap_or("")),
            Ok(dec("1234.50"))
        );
        // Espaces insécables (Excel français) également retirés.
        assert_eq!(money("1\u{202F}234,5"), Ok(dec("1234.5")));
    }

    #[test]
    fn csv_comma() {
        let sheet = read(b"SKU,Prix detail\nX,10.5\n", FileFormat::Csv, COLS).expect("lecture");
        assert_eq!(sheet.rows[0].get("price_retail"), Some("10.5"));
        assert_eq!(money("10.5"), Ok(dec("10.5")));
    }

    #[test]
    fn money_from_float_cell() {
        let mut wb = rust_xlsxwriter::Workbook::new();
        let ws = wb.add_worksheet();
        ws.write_string(0, 0, "SKU").expect("w");
        ws.write_string(0, 1, "Prix détail").expect("w");
        for (i, v) in [1250.5, 0.1, 1250.0].into_iter().enumerate() {
            let r = u32::try_from(i + 1).expect("r");
            ws.write_string(r, 0, "X").expect("w");
            ws.write_number(r, 1, v).expect("w");
        }
        let bytes = wb.save_to_buffer().expect("xlsx");
        let sheet = read(&bytes, FileFormat::Xlsx, COLS).expect("lecture");
        let got: Vec<_> = sheet.rows.iter().map(|r| r.get("price_retail")).collect();
        assert_eq!(got, vec![Some("1250.5"), Some("0.1"), Some("1250")]);
        assert_eq!(sheet.rows[0].line, 2);
        assert_eq!(money("0.1"), Ok(dec("0.1")));
        assert!(money("0.12345").is_err());
        assert!(money("-1").is_err());
        assert_eq!(signed_money("-2000,5"), Ok(dec("-2000.5")));
    }

    #[test]
    fn missing_required_column() {
        let err = read(b"Prix detail\n10\n", FileFormat::Csv, COLS).expect_err("colonne");
        assert_eq!(err.len(), 1);
        assert_eq!(err[0].code, "MISSING_COLUMN");
        assert_eq!(err[0].line, 1);
    }

    #[test]
    fn blank_rows_skipped() {
        let sheet = read(b"SKU;Prix\n\n;\nA;1\n \nB;2\n", FileFormat::Csv, COLS).expect("lecture");
        let lines: Vec<_> = sheet.rows.iter().map(|r| r.line).collect();
        assert_eq!(lines, vec![4, 6]);
        // Colonne facultative absente : valeur vide.
        assert_eq!(sheet.rows[0].get("price_retail"), None);
    }

    #[test]
    fn too_many_rows() {
        let mut csv = String::from("SKU\n");
        for i in 0..=MAX_ROWS {
            csv.push_str(&format!("P{i}\n"));
        }
        let err = read(csv.as_bytes(), FileFormat::Csv, COLS).expect_err("trop");
        assert_eq!(err[0].code, "TOO_MANY_ROWS");
        let mut ok = String::from("SKU\n");
        for i in 0..MAX_ROWS {
            ok.push_str(&format!("P{i}\n"));
        }
        assert_eq!(
            read(ok.as_bytes(), FileFormat::Csv, COLS).map(|s| s.rows.len()),
            Ok(MAX_ROWS)
        );
    }

    #[test]
    fn booleans_and_ints() {
        assert_eq!(boolean("Oui"), Ok(true));
        assert_eq!(boolean("FAUX"), Ok(false));
        assert!(boolean("peut-être").is_err());
        assert_eq!(positive_int("24"), Ok(24));
        assert!(positive_int("0").is_err());
        assert!(positive_int("2.5").is_err());
    }

    #[test]
    fn content_types() {
        assert_eq!(
            FileFormat::from_content_type("text/csv; charset=utf-8"),
            Some(FileFormat::Csv)
        );
        assert_eq!(
            FileFormat::from_content_type(XLSX_CONTENT_TYPE),
            Some(FileFormat::Xlsx)
        );
        assert_eq!(FileFormat::from_content_type("application/json"), None);
    }
}
