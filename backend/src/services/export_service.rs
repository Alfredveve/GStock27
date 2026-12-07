//! Rendu de tableaux en Excel (XLSX) et PDF (A4 paysage, polices standard, WinAnsi).
//! Les montants restent des `Decimal` exacts jusqu'au rendu : conversion en nombre Excel
//! (f64, seul type numérique du format) ou en texte formaté « 1 234,5 » pour le PDF.
use printpdf::{
    BuiltinFont, Color, Line, LinePoint, Mm, Op, PdfDocument, PdfFontHandle, PdfPage,
    PdfSaveOptions, Point, Pt, Rgb, TextItem,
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
        .set_background_color("#E8EEF4");
    let money = Format::new().set_num_format("#,##0.00");
    let int = Format::new().set_num_format("#,##0");
    let bold_money = Format::new().set_bold().set_num_format("#,##0.00");
    let bold_int = Format::new().set_bold().set_num_format("#,##0");
    let bold = Format::new().set_bold();

    ws.write_string_with_format(0, 0, &t.title, &title)
        .map_err(xlsx_err)?;
    let mut row: u32 = 1;
    for s in &t.subtitle {
        ws.write_string(row, 0, s).map_err(xlsx_err)?;
        row += 1;
    }
    row += 1;
    for (i, c) in t.columns.iter().enumerate() {
        let col = u16::try_from(i).map_err(|_| AppError::Internal("trop de colonnes".into()))?;
        ws.write_string_with_format(row, col, c.header, &header)
            .map_err(xlsx_err)?;
        ws.set_column_width(col, f64::from(c.width_mm) / 2.0)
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
    wb.save_to_buffer().map_err(xlsx_err)
}

// ----------------------------------------- PDF -----------------------------------------

const PAGE_W: f32 = 297.0;
const PAGE_H: f32 = 210.0;
const MARGIN: f32 = 12.0;
const ROW_H: f32 = 6.0;
const FONT_SIZE: f32 = 9.0;
const PT_PER_MM: f32 = 72.0 / 25.4;

/// Largeur approximative (mm) d'un texte Helvetica : chasses standard (millièmes d'em).
fn text_width_mm(s: &str, size: f32) -> f32 {
    let units: u32 = s
        .chars()
        .map(|c| match c {
            '0'..='9' => 556,
            ' ' | '.' | ',' | ':' => 278,
            '-' => 333,
            'i' | 'j' | 'l' | 'I' | '\'' => 222,
            'm' | 'w' | 'M' | 'W' => 833,
            'A'..='Z' => 667,
            _ => 556,
        })
        .sum();
    // Conversion sans perte : u32 → f64 exact, puis f32 pour l'affichage.
    (f64::from(units) / 1000.0) as f32 * size / PT_PER_MM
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

fn text(ops: &mut Vec<Op>, x: f32, y: f32, s: String, font: BuiltinFont, size: f32) {
    ops.extend([
        Op::StartTextSection,
        Op::SetTextCursor {
            pos: Point::new(Mm(x), Mm(y)),
        },
        Op::SetFont {
            font: PdfFontHandle::Builtin(font),
            size: Pt(size),
        },
        Op::ShowText {
            items: vec![TextItem::Text(s)],
        },
        Op::EndTextSection,
    ]);
}

fn hline(ops: &mut Vec<Op>, y: f32) {
    ops.extend([
        Op::SetOutlineColor {
            col: Color::Rgb(Rgb {
                r: 0.6,
                g: 0.6,
                b: 0.6,
                icc_profile: None,
            }),
        },
        Op::SetOutlineThickness { pt: Pt(0.5) },
        Op::DrawLine {
            line: Line {
                points: vec![
                    LinePoint {
                        p: Point::new(Mm(MARGIN), Mm(y)),
                        bezier: false,
                    },
                    LinePoint {
                        p: Point::new(Mm(PAGE_W - MARGIN), Mm(y)),
                        bezier: false,
                    },
                ],
                is_closed: false,
            },
        },
    ]);
}

fn draw_row(ops: &mut Vec<Op>, t: &Table, y: f32, cells: &[Cell], font: BuiltinFont) {
    let mut x = MARGIN;
    for (col, cell) in t.columns.iter().zip(cells) {
        let inner = col.width_mm - 2.0;
        let s = fit(&cell_text(cell), inner, FONT_SIZE);
        let numeric = matches!(cell, Cell::Int(_) | Cell::Money(_));
        let tx = if numeric {
            x + col.width_mm - 1.0 - text_width_mm(&s, FONT_SIZE)
        } else {
            x + 1.0
        };
        text(ops, tx, y, s, font, FONT_SIZE);
        x += col.width_mm;
    }
}

fn draw_header(ops: &mut Vec<Op>, t: &Table, y: f32) {
    let mut x = MARGIN;
    for col in &t.columns {
        let s = fit(col.header, col.width_mm - 2.0, FONT_SIZE);
        text(ops, x + 1.0, y, s, BuiltinFont::HelveticaBold, FONT_SIZE);
        x += col.width_mm;
    }
    hline(ops, y - 1.8);
}

fn render_pdf(t: &Table) -> Vec<u8> {
    // Lignes de tableau par page (en-tête de document sur la première page uniquement).
    let top = PAGE_H - MARGIN;
    let first_body_top = top - 8.0 - ROW_H * (t.subtitle.len() as f32) - 4.0 - ROW_H;
    let body_bottom = MARGIN + 8.0;
    let per_page = |start_y: f32| (((start_y - body_bottom) / ROW_H).floor().max(1.0)) as usize;
    let mut lines: Vec<(&[Cell], BuiltinFont)> = t
        .rows
        .iter()
        .map(|r| (r.as_slice(), BuiltinFont::Helvetica))
        .collect();
    if let Some(tot) = &t.totals {
        lines.push((tot.as_slice(), BuiltinFont::HelveticaBold));
    }

    let mut chunks: Vec<&[(&[Cell], BuiltinFont)]> = Vec::new();
    let mut rest = lines.as_slice();
    let first = per_page(first_body_top).min(rest.len());
    let (a, b) = rest.split_at(first);
    chunks.push(a);
    rest = b;
    let other = per_page(top - ROW_H);
    while !rest.is_empty() {
        let n = other.min(rest.len());
        let (a, b) = rest.split_at(n);
        chunks.push(a);
        rest = b;
    }

    let total_pages = chunks.len();
    let mut pages = Vec::with_capacity(total_pages);
    for (i, chunk) in chunks.into_iter().enumerate() {
        let mut ops = Vec::new();
        let mut y = top;
        if i == 0 {
            text(
                &mut ops,
                MARGIN,
                y - 5.0,
                t.title.clone(),
                BuiltinFont::HelveticaBold,
                14.0,
            );
            y -= 8.0;
            for s in &t.subtitle {
                y -= ROW_H;
                text(
                    &mut ops,
                    MARGIN,
                    y,
                    s.clone(),
                    BuiltinFont::Helvetica,
                    FONT_SIZE,
                );
            }
            y -= 4.0;
        }
        y -= ROW_H;
        draw_header(&mut ops, t, y);
        for (cells, font) in chunk {
            if *font == BuiltinFont::HelveticaBold {
                hline(&mut ops, y - ROW_H + 4.2);
            }
            y -= ROW_H;
            draw_row(&mut ops, t, y, cells, *font);
        }
        let footer = format!("Page {} / {}", i + 1, total_pages);
        let fw = text_width_mm(&footer, 8.0);
        text(
            &mut ops,
            PAGE_W - MARGIN - fw,
            MARGIN,
            footer,
            BuiltinFont::Helvetica,
            8.0,
        );
        pages.push(PdfPage::new(Mm(PAGE_W), Mm(PAGE_H), ops));
    }
    let mut warnings = Vec::new();
    PdfDocument::new(&t.title)
        .with_pages(pages)
        .save(&PdfSaveOptions::default(), &mut warnings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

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
        }
    }

    #[test]
    fn renders_both_formats() -> AppResult<()> {
        let xlsx = render(&table(3), ExportFormat::Xlsx)?;
        assert!(xlsx.starts_with(b"PK"), "zip/xlsx");
        let pdf = render(&table(120), ExportFormat::Pdf)?;
        assert!(pdf.starts_with(b"%PDF"));
        Ok(())
    }

    #[test]
    fn long_text_is_truncated() {
        let s = fit(&"x".repeat(200), 20.0, FONT_SIZE);
        assert!(s.ends_with("...") && text_width_mm(&s, FONT_SIZE) <= 20.5);
    }
}
