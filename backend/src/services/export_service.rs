//! Rendu de tableaux en Excel (XLSX) et PDF (A4, polices standard, WinAnsi) : rapports en
//! paysage, documents commerciaux (facture, avoir) en portrait avec en-tête émetteur/client.
//! Les montants restent des `Decimal` exacts jusqu'au rendu : conversion en nombre Excel
//! (f64, seul type numérique du format) ou en texte formaté « 1 234,5 » pour le PDF.
use printpdf::{
    BuiltinFont, Color, Line, LinePoint, Mm, Op, PaintMode, PdfDocument, PdfFontHandle, PdfPage,
    PdfSaveOptions, Point, Pt, Rect, Rgb, TextItem,
};
use rust_decimal::{Decimal, prelude::ToPrimitive};
use rust_xlsxwriter::{Format, FormatBorder, Workbook};

use crate::errors::{AppError, AppResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Xlsx,
    Pdf,
}

impl ExportFormat {
    pub fn content_type(self) -> &'static str {
        match self {
            Self::Xlsx => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            Self::Pdf => "application/pdf",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Xlsx => "xlsx",
            Self::Pdf => "pdf",
        }
    }
}

#[derive(Debug, Clone)]
pub enum Cell {
    Text(String),
    Int(i64),
    Money(Decimal),
    Empty,
}

#[derive(Debug, Clone)]
pub struct Column {
    pub header: &'static str,
    /// Largeur PDF (mm) ; la largeur Excel en est dérivée.
    pub width_mm: f32,
}

#[derive(Debug, Clone)]
pub struct Table {
    pub title: String,
    pub subtitle: Vec<String>,
    pub columns: Vec<Column>,
    pub rows: Vec<Vec<Cell>>,
    pub totals: Option<Vec<Cell>>,
    /// Lignes après le total (même grille, police normale) : récapitulatif d'un document.
    pub summary: Vec<Vec<Cell>>,
    /// Texte libre en fin de document (PDF : sous le tableau ; Excel : sous le tableau).
    pub notes: Vec<String>,
    /// Libellé de la devise : ajouté à l'en-tête des colonnes de montants (« Montant (GNF) »).
    pub currency: Option<String>,
    /// PDF A4 portrait (documents) plutôt que paysage (rapports).
    pub portrait: bool,
    /// En-tête de document commercial (remplace titre et sous-titres en PDF).
    pub header: Option<DocHeader>,
}

/// Partie d'un document : émetteur ou client.
#[derive(Debug, Clone)]
pub struct Party {
    pub label: &'static str,
    pub name: String,
    /// Code, adresse, téléphone… (lignes non vides).
    pub lines: Vec<String>,
}

/// En-tête d'un document commercial : type, numéro, références, émetteur et client.
#[derive(Debug, Clone)]
pub struct DocHeader {
    /// « Facture », « Avoir ».
    pub kind: &'static str,
    pub number: String,
    /// Références affichées sous le numéro (« Date », « Vente »…).
    pub meta: Vec<(&'static str, String)>,
    pub seller: Party,
    pub buyer: Party,
}

pub fn render(table: &Table, format: ExportFormat) -> AppResult<Vec<u8>> {
    match format {
        ExportFormat::Xlsx => render_xlsx(table),
        ExportFormat::Pdf => Ok(render_pdf(table)),
    }
}

/// « 1234567.5 » → « 1 234 567,5 » (exact, pas d'arrondi).
pub fn format_money(d: Decimal) -> String {
    let s = d.normalize().to_string();
    let (sign, digits) = match s.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", s.as_str()),
    };
    let (int, frac) = digits.split_once('.').unwrap_or((digits, ""));
    let mut grouped = String::with_capacity(int.len() + int.len() / 3);
    for (i, ch) in int.chars().enumerate() {
        if i > 0 && (int.len() - i) % 3 == 0 {
            grouped.push(' ');
        }
        grouped.push(ch);
    }
    if frac.is_empty() {
        format!("{sign}{grouped}")
    } else {
        format!("{sign}{grouped},{frac}")
    }
}

fn cell_text(c: &Cell) -> String {
    match c {
        Cell::Text(s) => s.clone(),
        Cell::Int(n) => format_money(Decimal::from(*n)),
        Cell::Money(d) => format_money(*d),
        Cell::Empty => String::new(),
    }
}

fn xlsx_err(e: rust_xlsxwriter::XlsxError) -> AppError {
    AppError::Internal(format!("export Excel : {e}"))
}

// ---------------------------------------- XLSX ----------------------------------------

fn render_xlsx(t: &Table) -> AppResult<Vec<u8>> {
    let mut wb = Workbook::new();
    let ws = wb.add_worksheet();
    ws.set_name("Rapport").map_err(xlsx_err)?;
    let title = Format::new().set_bold().set_font_size(14);
    let header = Format::new()
        .set_bold()
        .set_border_bottom(FormatBorder::Thin)
        .set_background_color("#E3EEF0");
    let money = Format::new().set_num_format("#,##0.00");
    let int = Format::new().set_num_format("#,##0");
    let bold_money = Format::new().set_bold().set_num_format("#,##0.00");
    let bold_int = Format::new().set_bold().set_num_format("#,##0");
    let bold = Format::new().set_bold();

    ws.write_string_with_format(0, 0, &t.title, &title)
        .map_err(xlsx_err)?;
    let mut row: u32 = 1;
    let doc_lines: Vec<String> = t.header.as_ref().map_or_else(Vec::new, |h| {
        let mut v: Vec<String> = h
            .meta
            .iter()
            .map(|(k, val)| format!("{k} : {val}"))
            .collect();
        for p in [&h.seller, &h.buyer] {
            v.push(format!("{} : {}", p.label, p.name));
            v.extend(p.lines.iter().cloned());
        }
        v
    });
    for s in doc_lines.iter().chain(&t.subtitle) {
        ws.write_string(row, 0, s).map_err(xlsx_err)?;
        row += 1;
    }
    row += 1;
    for (i, c) in t.columns.iter().enumerate() {
        let col = u16::try_from(i).map_err(|_| AppError::Internal("trop de colonnes".into()))?;
        let text = column_header(t, i);
        ws.write_string_with_format(row, col, &text, &header)
            .map_err(xlsx_err)?;
        // Largeur suffisante pour l'en-tête complet (devise comprise).
        let chars = text.chars().count() as f64 + 2.0;
        ws.set_column_width(col, (f64::from(c.width_mm) / 2.0).max(chars))
            .map_err(xlsx_err)?;
    }
    let write_row = |ws: &mut rust_xlsxwriter::Worksheet,
                     r: u32,
                     cells: &[Cell],
                     emphasis: bool|
     -> AppResult<()> {
        for (i, c) in cells.iter().enumerate() {
            let col =
                u16::try_from(i).map_err(|_| AppError::Internal("trop de colonnes".into()))?;
            match c {
                Cell::Text(s) if emphasis => ws.write_string_with_format(r, col, s, &bold),
                Cell::Text(s) => ws.write_string(r, col, s),
                Cell::Int(n) => {
                    // Quantités : entiers exacts tant que |n| < 2^53.
                    let v = Decimal::from(*n).to_f64().unwrap_or_default();
                    ws.write_number_with_format(r, col, v, if emphasis { &bold_int } else { &int })
                }
                Cell::Money(d) => {
                    let v = d.to_f64().unwrap_or_default();
                    ws.write_number_with_format(
                        r,
                        col,
                        v,
                        if emphasis { &bold_money } else { &money },
                    )
                }
                Cell::Empty => continue,
            }
            .map_err(xlsx_err)?;
        }
        Ok(())
    };
    for cells in &t.rows {
        row += 1;
        write_row(ws, row, cells, false)?;
    }
    if let Some(totals) = &t.totals {
        row += 1;
        write_row(ws, row, totals, true)?;
    }
    for cells in &t.summary {
        row += 1;
        write_row(ws, row, cells, false)?;
    }
    row += 1;
    for n in &t.notes {
        row += 1;
        ws.write_string(row, 0, n).map_err(xlsx_err)?;
    }
    wb.save_to_buffer().map_err(xlsx_err)
}

// ----------------------------------------- PDF -----------------------------------------

/// A4 (largeur, hauteur) en mm.
fn page_size(t: &Table) -> (f32, f32) {
    if t.portrait {
        (210.0, 297.0)
    } else {
        (297.0, 210.0)
    }
}
const MARGIN: f32 = 14.0;
const ROW_H: f32 = 6.4;
const FONT_SIZE: f32 = 9.0;
const PT_PER_MM: f32 = 72.0 / 25.4;

/// Palette de la marque (pétrole) : encre, accent, teinte d'en-tête, zébrure, gris.
const INK: (f32, f32, f32) = (0.043, 0.208, 0.251);
const BRAND: (f32, f32, f32) = (0.055, 0.310, 0.361);
const TINT: (f32, f32, f32) = (0.890, 0.933, 0.941);
const ZEBRA: (f32, f32, f32) = (0.965, 0.976, 0.980);
const MUTED: (f32, f32, f32) = (0.400, 0.447, 0.478);
const RULE: (f32, f32, f32) = (0.800, 0.843, 0.863);
const WHITE: (f32, f32, f32) = (1.0, 1.0, 1.0);

fn rgb((r, g, b): (f32, f32, f32)) -> Color {
    Color::Rgb(Rgb {
        r,
        g,
        b,
        icc_profile: None,
    })
}

/// Chasse Helvetica (millièmes d'em, métriques AFM standard ; accents = lettre de base).
fn glyph_units(c: char) -> u32 {
    match c {
        '0'..='9' | 'a' | 'b' | 'd' | 'e' | 'g' | 'h' | 'n' | 'o' | 'p' | 'q' | 'u' => 556,
        'c' | 'k' | 's' | 'v' | 'x' | 'y' | 'z' | 'J' => 500,
        'f' | 't' | 'I' | ' ' | '.' | ',' | ':' | ';' | '/' | '!' => 278,
        'i' | 'j' | 'l' => 222,
        'r' | '-' | '(' | ')' => 333,
        'm' | 'M' => 833,
        'w' | 'C' | 'D' | 'H' | 'N' | 'R' | 'U' => 722,
        'W' => 944,
        'G' | 'O' | 'Q' => 778,
        'F' | 'T' | 'Z' => 611,
        'L' => 556,
        '\'' => 191,
        'é' | 'è' | 'ê' | 'ë' | 'à' | 'â' | 'ù' | 'û' | 'ô' | 'ç' => 556,
        'î' | 'ï' => 278,
        'A'..='Z' => 667,
        _ => 556,
    }
}

/// Largeur approximative (mm) d'un texte Helvetica.
fn text_width_mm(s: &str, size: f32) -> f32 {
    let units: u32 = s.chars().map(glyph_units).sum();
    // Conversion sans perte : u32 → f64 exact, puis f32 pour l'affichage.
    (f64::from(units) / 1000.0) as f32 * size / PT_PER_MM
}

/// Largeur selon le style : en gras Helvetica, les lettres sont ~6 % plus larges (chiffres égaux).
fn styled_width_mm(s: &str, st: Style) -> f32 {
    if st.font != BuiltinFont::HelveticaBold {
        return text_width_mm(s, st.size);
    }
    let units: f64 = s
        .chars()
        .map(|c| {
            let u = f64::from(glyph_units(c));
            if c.is_alphabetic() { u * 1.06 } else { u }
        })
        .sum();
    (units / 1000.0) as f32 * st.size / PT_PER_MM
}

/// Tronque un texte pour tenir dans `max_mm` (ellipse « … » exclue : WinAnsi « ... »).
fn fit(s: &str, max_mm: f32, size: f32) -> String {
    if text_width_mm(s, size) <= max_mm {
        return s.to_string();
    }
    let mut out = String::new();
    for ch in s.chars() {
        out.push(ch);
        if text_width_mm(&out, size) + text_width_mm("...", size) > max_mm {
            out.pop();
            break;
        }
    }
    out.push_str("...");
    out
}

/// Style de texte : police, corps, couleur.
#[derive(Clone, Copy)]
struct Style {
    font: BuiltinFont,
    size: f32,
    color: (f32, f32, f32),
}

const BODY: Style = Style {
    font: BuiltinFont::Helvetica,
    size: FONT_SIZE,
    color: INK,
};
const BOLD: Style = Style {
    font: BuiltinFont::HelveticaBold,
    ..BODY
};
const SMALL: Style = Style {
    size: 8.0,
    color: MUTED,
    ..BODY
};

fn text(ops: &mut Vec<Op>, x: f32, y: f32, s: String, st: Style) {
    ops.extend([
        Op::SetFillColor { col: rgb(st.color) },
        Op::StartTextSection,
        Op::SetTextCursor {
            pos: Point::new(Mm(x), Mm(y)),
        },
        Op::SetFont {
            font: PdfFontHandle::Builtin(st.font),
            size: Pt(st.size),
        },
        Op::ShowText {
            items: vec![TextItem::Text(s)],
        },
        Op::EndTextSection,
    ]);
}

/// Texte aligné à droite sur `right`.
fn text_right(ops: &mut Vec<Op>, right: f32, y: f32, s: String, st: Style) {
    let x = right - styled_width_mm(&s, st);
    text(ops, x, y, s, st);
}

fn rect(ops: &mut Vec<Op>, x: f32, y: f32, w: f32, h: f32, color: (f32, f32, f32)) {
    ops.extend([
        Op::SetFillColor { col: rgb(color) },
        Op::DrawRectangle {
            rectangle: Rect {
                x: Mm(x).into(),
                y: Mm(y).into(),
                width: Mm(w).into(),
                height: Mm(h).into(),
                mode: Some(PaintMode::Fill),
                winding_order: None,
            },
        },
    ]);
}

fn hline(ops: &mut Vec<Op>, x0: f32, x1: f32, y: f32, color: (f32, f32, f32), pt: f32) {
    ops.extend([
        Op::SetOutlineColor { col: rgb(color) },
        Op::SetOutlineThickness { pt: Pt(pt) },
        Op::DrawLine {
            line: Line {
                points: vec![
                    LinePoint {
                        p: Point::new(Mm(x0), Mm(y)),
                        bezier: false,
                    },
                    LinePoint {
                        p: Point::new(Mm(x1), Mm(y)),
                        bezier: false,
                    },
                ],
                is_closed: false,
            },
        },
    ]);
}

/// Largeurs de colonnes (mm), réduites proportionnellement si le tableau dépasse les marges.
fn col_widths(t: &Table) -> Vec<f32> {
    let declared: f32 = t.columns.iter().map(|c| c.width_mm).sum();
    let avail = page_size(t).0 - 2.0 * MARGIN;
    let scale = if declared > avail && declared > 0.0 {
        avail / declared
    } else {
        1.0
    };
    t.columns.iter().map(|c| c.width_mm * scale).collect()
}

fn table_width(t: &Table) -> f32 {
    col_widths(t).iter().sum()
}

/// Ligne du tableau : `y` = ligne de base du texte ; la bande éventuelle couvre la ligne.
fn draw_row(ops: &mut Vec<Op>, t: &Table, y: f32, cells: &[Cell], kind: RowKind, zebra: bool) {
    let w = table_width(t);
    let band = match kind {
        RowKind::Total if t.header.is_some() => Some(BRAND),
        RowKind::Total => Some(TINT),
        RowKind::Body if zebra => Some(ZEBRA),
        _ => None,
    };
    if let Some(c) = band {
        rect(ops, MARGIN, y - 2.1, w, ROW_H, c);
    }
    let st = match kind {
        RowKind::Total if t.header.is_some() => Style {
            color: WHITE,
            ..BOLD
        },
        RowKind::Total => BOLD,
        RowKind::Summary => Style {
            color: MUTED,
            ..BODY
        },
        RowKind::Body => BODY,
    };
    let mut x = MARGIN;
    for (w, cell) in col_widths(t).into_iter().zip(cells) {
        let s = fit(&cell_text(cell), w - 4.0, FONT_SIZE);
        let numeric = matches!(cell, Cell::Int(_) | Cell::Money(_));
        // Récapitulatif : montants en encre, libellés en gris.
        let st = if kind == RowKind::Summary && numeric {
            BODY
        } else {
            st
        };
        if numeric {
            text_right(ops, x + w - 2.0, y, s, st);
        } else {
            text(ops, x + 2.0, y, s, st);
        }
        x += w;
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RowKind {
    Body,
    Total,
    Summary,
}

/// Colonne de montants : au moins une cellule `Money` (lignes, total ou récapitulatif).
fn money_column(t: &Table, i: usize) -> bool {
    t.rows
        .iter()
        .chain(t.totals.iter())
        .chain(t.summary.iter())
        .any(|r| matches!(r.get(i), Some(Cell::Money(_))))
}

/// En-tête affiché : celui de la colonne, suivi de la devise pour une colonne de montants.
pub fn column_header(t: &Table, i: usize) -> String {
    let header = t.columns.get(i).map_or("", |c| c.header);
    match &t.currency {
        Some(cur) if money_column(t, i) => format!("{header} ({cur})"),
        _ => header.to_string(),
    }
}

/// Colonne numérique (en-tête aligné à droite) : aucune cellule texte dans les lignes.
fn numeric_column(t: &Table, i: usize) -> bool {
    !t.rows
        .iter()
        .any(|r| matches!(r.get(i), Some(Cell::Text(_))))
}

fn draw_header(ops: &mut Vec<Op>, t: &Table, y: f32) {
    rect(ops, MARGIN, y - 2.1, table_width(t), ROW_H, TINT);
    let st = Style { size: 8.5, ..BOLD };
    let mut x = MARGIN;
    for (i, w) in col_widths(t).into_iter().enumerate() {
        let s = fit(&column_header(t, i), w - 4.0, st.size);
        if numeric_column(t, i) {
            text_right(ops, x + w - 2.0, y, s, st);
        } else {
            text(ops, x + 2.0, y, s, st);
        }
        x += w;
    }
}

/// Titre de rapport (paysage) ; renvoie le haut de la zone tableau.
fn report_title(ops: &mut Vec<Op>, t: &Table, top: f32) -> f32 {
    let mut y = top - 6.0;
    text(
        ops,
        MARGIN,
        y,
        t.title.clone(),
        Style { size: 15.0, ..BOLD },
    );
    y -= 2.0;
    for s in &t.subtitle {
        y -= 4.6;
        text(ops, MARGIN, y, s.clone(), SMALL);
    }
    // Bande d'en-tête de colonnes : 4,3 mm au-dessus de la ligne de base.
    y - 10.0
}

const LINE: f32 = 4.4;

/// En-tête de document (facture, avoir) ; renvoie le haut de la zone tableau.
fn doc_header(ops: &mut Vec<Op>, h: &DocHeader, page_w: f32, top: f32) -> f32 {
    let right = page_w - MARGIN;
    // Émetteur, à gauche.
    let mut ly = top - 6.0;
    text(
        ops,
        MARGIN,
        ly,
        fit(&h.seller.name, 95.0, 13.0),
        Style { size: 13.0, ..BOLD },
    );
    ly -= 1.2;
    for l in &h.seller.lines {
        ly -= LINE;
        text(ops, MARGIN, ly, fit(l, 95.0, SMALL.size), SMALL);
    }
    // Type, numéro et références, à droite.
    let mut ry = top - 7.0;
    text_right(
        ops,
        right,
        ry,
        h.kind.to_string(),
        Style {
            size: 22.0,
            color: BRAND,
            ..BOLD
        },
    );
    ry -= 6.2;
    text_right(
        ops,
        right,
        ry,
        h.number.clone(),
        Style { size: 10.0, ..BOLD },
    );
    for (k, v) in &h.meta {
        ry -= LINE;
        let v = fit(v, 55.0, SMALL.size);
        let vw = text_width_mm(&v, SMALL.size);
        text_right(ops, right, ry, v, BODY_SMALL);
        text_right(ops, right - vw - 2.5, ry, (*k).to_string(), SMALL);
    }
    let mut y = ly.min(ry) - 6.0;
    hline(ops, MARGIN, right, y, RULE, 0.6);
    // Client, dans un encadré teinté.
    y -= 5.0;
    let box_h = 4.0 + LINE + 1.4 + LINE * h.buyer.lines.len() as f32 + 3.0;
    let box_w = 92.0;
    rect(ops, MARGIN, y - box_h, box_w, box_h, ZEBRA);
    rect(ops, MARGIN, y - box_h, 0.9, box_h, BRAND);
    let mut by = y - 4.6;
    text(ops, MARGIN + 4.0, by, h.buyer.label.to_string(), SMALL);
    by -= LINE + 0.6;
    text(
        ops,
        MARGIN + 4.0,
        by,
        fit(&h.buyer.name, box_w - 8.0, 10.5),
        Style { size: 10.5, ..BOLD },
    );
    by -= 0.8;
    for l in &h.buyer.lines {
        by -= LINE;
        text(
            ops,
            MARGIN + 4.0,
            by,
            fit(l, box_w - 8.0, SMALL.size),
            BODY_SMALL,
        );
    }
    y - box_h - 10.0
}

const BODY_SMALL: Style = Style { size: 8.0, ..BODY };

/// Haut de la zone tableau de la première page (sans rien dessiner).
fn first_body_top(t: &Table, page_w: f32, top: f32) -> f32 {
    let mut scratch = Vec::new();
    match &t.header {
        Some(h) => doc_header(&mut scratch, h, page_w, top),
        None => report_title(&mut scratch, t, top),
    }
}

fn render_pdf(t: &Table) -> Vec<u8> {
    let (page_w, page_h) = page_size(t);
    let top = page_h - MARGIN;
    // Zone tableau : sous l'en-tête de colonnes, au-dessus du pied de page.
    let first_top = first_body_top(t, page_w, top) - ROW_H;
    let body_bottom = MARGIN + 10.0;
    let per_page = |start_y: f32| (((start_y - body_bottom) / ROW_H).floor().max(1.0)) as usize;
    let mut lines: Vec<(&[Cell], RowKind)> = t
        .rows
        .iter()
        .map(|r| (r.as_slice(), RowKind::Body))
        .collect();
    if let Some(tot) = &t.totals {
        lines.push((tot.as_slice(), RowKind::Total));
    }
    lines.extend(t.summary.iter().map(|r| (r.as_slice(), RowKind::Summary)));

    let mut chunks: Vec<&[(&[Cell], RowKind)]> = Vec::new();
    let mut rest = lines.as_slice();
    let first = per_page(first_top).min(rest.len());
    let (a, b) = rest.split_at(first);
    chunks.push(a);
    rest = b;
    let other_top = top - 6.0 - ROW_H;
    let other = per_page(other_top);
    while !rest.is_empty() {
        let n = other.min(rest.len());
        let (a, b) = rest.split_at(n);
        chunks.push(a);
        rest = b;
    }

    // Notes : sous le tableau de la dernière page si la place suffit, sinon page dédiée.
    let notes_h = if t.notes.is_empty() {
        0.0
    } else {
        8.0 + LINE * t.notes.len() as f32
    };
    let last_rows = chunks.last().map_or(0, |c| c.len()) as f32;
    let last_top = if chunks.len() == 1 {
        first_top
    } else {
        other_top
    };
    let notes_page = notes_h > 0.0 && last_top - ROW_H * last_rows - notes_h < body_bottom;
    let total_pages = chunks.len() + usize::from(notes_page);
    let mut pages = Vec::with_capacity(total_pages);
    let n_chunks = chunks.len();
    let label = t
        .header
        .as_ref()
        .map_or_else(|| t.title.clone(), |h| format!("{} {}", h.kind, h.number));
    for (i, chunk) in chunks.into_iter().enumerate() {
        let mut ops = Vec::new();
        let mut y = if i == 0 {
            match &t.header {
                Some(h) => doc_header(&mut ops, h, page_w, top),
                None => report_title(&mut ops, t, top),
            }
        } else {
            top - 6.0
        };
        draw_header(&mut ops, t, y);
        let mut body_index = 0usize;
        for (cells, kind) in chunk {
            y -= ROW_H;
            if *kind == RowKind::Total {
                y -= 1.0;
            }
            let zebra = *kind == RowKind::Body && body_index % 2 == 1;
            if *kind == RowKind::Body {
                body_index += 1;
            }
            draw_row(&mut ops, t, y, cells, *kind, zebra);
            if *kind == RowKind::Total {
                y -= 1.0;
            }
        }
        if i + 1 == n_chunks && !notes_page {
            draw_notes(&mut ops, t, y - 6.0, page_w);
        }
        footer(&mut ops, &label, i + 1, total_pages, page_w);
        pages.push(PdfPage::new(Mm(page_w), Mm(page_h), ops));
    }
    if notes_page {
        let mut ops = Vec::new();
        draw_notes(&mut ops, t, top, page_w);
        footer(&mut ops, &label, total_pages, total_pages, page_w);
        pages.push(PdfPage::new(Mm(page_w), Mm(page_h), ops));
    }
    let mut warnings = Vec::new();
    PdfDocument::new(&t.title)
        .with_pages(pages)
        .save(&PdfSaveOptions::default(), &mut warnings)
}

fn draw_notes(ops: &mut Vec<Op>, t: &Table, mut y: f32, page_w: f32) {
    let max = page_w - 2.0 * MARGIN;
    if !t.notes.is_empty() {
        hline(ops, MARGIN, page_w - MARGIN, y, RULE, 0.4);
        y -= 1.5;
    }
    for n in &t.notes {
        y -= LINE;
        text(ops, MARGIN, y, fit(n, max, SMALL.size), SMALL);
    }
}

fn footer(ops: &mut Vec<Op>, label: &str, page: usize, total: usize, page_w: f32) {
    let y = MARGIN - 4.0;
    hline(ops, MARGIN, page_w - MARGIN, y + 4.0, RULE, 0.4);
    text(
        ops,
        MARGIN,
        y,
        fit(&format!("GStock27 - {label}"), page_w / 2.0, 7.5),
        Style { size: 7.5, ..SMALL },
    );
    text_right(
        ops,
        page_w - MARGIN,
        y,
        format!("Page {page} / {total}"),
        Style { size: 7.5, ..SMALL },
    );
}

/// Mention de la devise des montants (documents et exports).
pub fn amounts_note(label: &str) -> String {
    format!("Montants en {label}.")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn amounts_note_names_currency() {
        assert_eq!(amounts_note("GNF"), "Montants en GNF.");
        assert_eq!(amounts_note("FCFA"), "Montants en FCFA.");
    }

    #[test]
    fn money_is_grouped_and_exact() {
        let d = |s: &str| Decimal::from_str(s).unwrap_or_default();
        assert_eq!(format_money(d("1234567.50")), "1 234 567,5");
        assert_eq!(format_money(d("-1300")), "-1 300");
        assert_eq!(format_money(d("0.0001")), "0,0001");
        assert_eq!(format_money(d("999")), "999");
    }

    fn table(rows: usize) -> Table {
        Table {
            title: "Rapport des ventes".into(),
            subtitle: vec!["Dépôt D1 — période".into()],
            columns: vec![
                Column {
                    header: "Produit",
                    width_mm: 80.0,
                },
                Column {
                    header: "Quantité",
                    width_mm: 30.0,
                },
                Column {
                    header: "CA",
                    width_mm: 40.0,
                },
            ],
            rows: (0..rows)
                .map(|i| {
                    vec![
                        Cell::Text(format!("Bière {i}")),
                        Cell::Int(i64::try_from(i).unwrap_or_default()),
                        Cell::Money(Decimal::new(130_050, 2)),
                    ]
                })
                .collect(),
            totals: Some(vec![
                Cell::Text("Total".into()),
                Cell::Empty,
                Cell::Money(Decimal::ONE),
            ]),
            summary: vec![vec![
                Cell::Text("Payé".into()),
                Cell::Empty,
                Cell::Money(Decimal::ONE),
            ]],
            notes: vec!["Mention".into()],
            currency: None,
            portrait: false,
            header: None,
        }
    }

    #[test]
    fn renders_both_formats() -> AppResult<()> {
        let xlsx = render(&table(3), ExportFormat::Xlsx)?;
        assert!(xlsx.starts_with(b"PK"), "zip/xlsx");
        let pdf = render(&table(120), ExportFormat::Pdf)?;
        assert!(pdf.starts_with(b"%PDF"));
        // Portrait : notes sur une page dédiée quand la dernière est pleine.
        let mut t = table(36);
        t.portrait = true;
        t.notes = (0..10).map(|i| format!("note {i}")).collect();
        assert!(render(&t, ExportFormat::Pdf)?.starts_with(b"%PDF"));
        // Document : en-tête émetteur/client, Excel compris.
        t.header = Some(DocHeader {
            kind: "Facture",
            number: "D1-F2026-000001".into(),
            meta: vec![("Date", "08/12/2026".into())],
            seller: Party {
                label: "Émetteur",
                name: "Dépôt principal".into(),
                lines: vec!["Conakry".into()],
            },
            buyer: Party {
                label: "Client",
                name: "Client test".into(),
                lines: vec![],
            },
        });
        assert!(render(&t, ExportFormat::Pdf)?.starts_with(b"%PDF"));
        assert!(render(&t, ExportFormat::Xlsx)?.starts_with(b"PK"));
        Ok(())
    }

    #[test]
    fn columns_fit_between_margins() {
        let mut t = table(1);
        t.portrait = true;
        t.columns[0].width_mm = 200.0;
        let avail = page_size(&t).0 - 2.0 * MARGIN;
        assert!((table_width(&t) - avail).abs() < 0.01);
        // Tableau étroit : largeurs inchangées.
        assert!((table_width(&table(1)) - 150.0).abs() < 0.01);
    }

    #[test]
    fn long_text_is_truncated() {
        let s = fit(&"x".repeat(200), 20.0, FONT_SIZE);
        assert!(s.ends_with("...") && text_width_mm(&s, FONT_SIZE) <= 20.5);
    }
}
