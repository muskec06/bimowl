// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Budget export: CSV (RFC 4180) and a minimal XLSX (SpreadsheetML in a stored ZIP), both
//! byte-identical across runs. No dependencies.

use crate::{Cost, decimal, milli};
use bimowl_qto::{ALL, Measure, Takeoff, fmt3};
use std::fmt::Write;

fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// UTF-8 CSV with a byte-order mark and CRLF line ends: one row per item and a total row.
pub fn csv(c: &Cost) -> String {
    let mut s = String::from("\u{feff}code,description,unit,quantity,unit_price,amount\r\n");
    for l in &c.lines {
        let _ = write!(
            s,
            "{},{},{},{},{},{}\r\n",
            csv_field(&l.code),
            csv_field(&l.description),
            l.unit,
            milli(l.quantity),
            decimal(l.price),
            decimal(l.amount)
        );
    }
    let _ = write!(
        s,
        "TOTAL,{},,,,{}\r\n",
        csv_field(&c.currency),
        decimal(c.total)
    );
    s
}

// ---- ZIP (stored, no compression) ----

fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (i, t) in table.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
        *t = c;
    }
    !data.iter().fold(!0u32, |c, &b| {
        table[((c ^ u32::from(b)) & 0xff) as usize] ^ (c >> 8)
    })
}

/// A stored ZIP of `files` in the given order, with a fixed time stamp (1980-01-01 00:00).
pub fn zip(files: &[(&str, Vec<u8>)]) -> Vec<u8> {
    const DATE: u16 = (1 << 5) | 1; // 1980-01-01
    let (mut out, mut central) = (Vec::new(), Vec::new());
    let le16 = |v: &mut Vec<u8>, x: u16| v.extend_from_slice(&x.to_le_bytes());
    let le32 = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&x.to_le_bytes());
    for (name, data) in files {
        let (crc, size, off) = (crc32(data), data.len() as u32, out.len() as u32);
        le32(&mut out, 0x0403_4b50);
        for x in [20, 0, 0, 0, DATE] {
            le16(&mut out, x); // version, flags, method (stored), time, date
        }
        for x in [crc, size, size] {
            le32(&mut out, x);
        }
        le16(&mut out, name.len() as u16);
        le16(&mut out, 0);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);
        le32(&mut central, 0x0201_4b50);
        for x in [20, 20, 0, 0, 0, DATE] {
            le16(&mut central, x);
        }
        for x in [crc, size, size] {
            le32(&mut central, x);
        }
        for x in [name.len() as u16, 0, 0, 0, 0] {
            le16(&mut central, x); // name, extra, comment, disk, internal attributes
        }
        le32(&mut central, 0); // external attributes
        le32(&mut central, off);
        central.extend_from_slice(name.as_bytes());
    }
    let (cd_off, cd_len, n) = (out.len() as u32, central.len() as u32, files.len() as u16);
    out.extend_from_slice(&central);
    le32(&mut out, 0x0605_4b50);
    for x in [0, 0, n, n] {
        le16(&mut out, x);
    }
    le32(&mut out, cd_len);
    le32(&mut out, cd_off);
    le16(&mut out, 0);
    out
}

// ---- XLSX ----

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Column letters for a 0-based index (A … Z, AA …).
fn col(mut i: usize) -> String {
    let mut s = Vec::new();
    loop {
        s.push(b'A' + (i % 26) as u8);
        if i < 26 {
            break;
        }
        i = i / 26 - 1;
    }
    s.reverse();
    String::from_utf8(s).unwrap_or_default()
}

enum Cell {
    Text(String),
    Bold(String),
    /// Number as written (plain decimal), style index.
    Num(String, u8),
    /// Formula with its cached value, style index.
    Formula(String, String, u8),
    Empty,
}

fn sheet(rows: &[Vec<Cell>], widths: &[u32]) -> Vec<u8> {
    let mut s = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">",
    );
    s += "<sheetViews><sheetView workbookViewId=\"0\"><pane ySplit=\"1\" topLeftCell=\"A2\" activePane=\"bottomLeft\" state=\"frozen\"/></sheetView></sheetViews><cols>";
    for (i, w) in widths.iter().enumerate() {
        let _ = write!(
            s,
            "<col min=\"{0}\" max=\"{0}\" width=\"{w}\" customWidth=\"1\"/>",
            i + 1
        );
    }
    s += "</cols><sheetData>";
    for (r, row) in rows.iter().enumerate() {
        let _ = write!(s, "<row r=\"{}\">", r + 1);
        for (c, cell) in row.iter().enumerate() {
            let at = format!("{}{}", col(c), r + 1);
            match cell {
                Cell::Text(t) => {
                    let _ = write!(
                        s,
                        "<c r=\"{at}\" t=\"inlineStr\"><is><t>{}</t></is></c>",
                        esc(t)
                    );
                }
                Cell::Bold(t) => {
                    let _ = write!(
                        s,
                        "<c r=\"{at}\" s=\"1\" t=\"inlineStr\"><is><t>{}</t></is></c>",
                        esc(t)
                    );
                }
                Cell::Num(v, st) => {
                    let _ = write!(s, "<c r=\"{at}\" s=\"{st}\"><v>{v}</v></c>");
                }
                Cell::Formula(f, v, st) => {
                    let _ = write!(s, "<c r=\"{at}\" s=\"{st}\"><f>{f}</f><v>{v}</v></c>");
                }
                Cell::Empty => {}
            }
        }
        s += "</row>";
    }
    s += "</sheetData></worksheet>\n";
    s.into_bytes()
}

const MONEY: u8 = 2;
const QTY: u8 = 3;
const MONEY_BOLD: u8 = 4;

/// XLSX with a "Budget" sheet (items, total as a SUM formula with its value) and a
/// "Takeoff" sheet (one row per element, then one per layer; one column per measure).
pub fn xlsx(c: &Cost, t: &Takeoff) -> Vec<u8> {
    let head = |h: &[&str]| {
        h.iter()
            .map(|x| Cell::Bold((*x).to_string()))
            .collect::<Vec<_>>()
    };
    let mut budget = vec![head(&[
        "Code",
        "Description",
        "Unit",
        "Quantity",
        &format!("Unit price ({})", c.currency),
        &format!("Amount ({})", c.currency),
    ])];
    for l in &c.lines {
        budget.push(vec![
            Cell::Text(l.code.clone()),
            Cell::Text(l.description.clone()),
            Cell::Text(l.unit.to_string()),
            Cell::Num(milli(l.quantity), QTY),
            Cell::Num(decimal(l.price), MONEY),
            Cell::Num(decimal(l.amount), MONEY),
        ]);
    }
    let n = budget.len();
    budget.push(vec![
        Cell::Bold("TOTAL".into()),
        Cell::Empty,
        Cell::Empty,
        Cell::Empty,
        Cell::Empty,
        Cell::Formula(format!("SUM(F2:F{n})"), decimal(c.total), MONEY_BOLD),
    ]);
    let number = |m: Measure, v: Option<f64>| match v {
        Some(v) if m.unit() == "pcs" => Cell::Num(format!("{}", v.round()), 0),
        Some(v) => Cell::Num(fmt3(v), QTY),
        None => Cell::Empty,
    };
    let mut names = vec!["Element", "Kind", "Type", "Level", "Material"];
    // most models count no plants
    let grows = t.site.iter().any(|x| x.get(Measure::Plants).is_some());
    let all = || ALL.into_iter().filter(|m| grows || *m != Measure::Plants);
    names.extend(all().map(Measure::name));
    let mut takeoff = vec![head(&names)];
    let elements = t.rows.iter().map(|r| (None, r));
    for (face, r) in elements.chain(t.layers.iter().map(|x| (Some(x.0), &x.1))) {
        let kind = match face {
            Some(f) => format!("layer on {}", f.name()),
            None => r.kind.as_str().to_string(),
        };
        let mut row = vec![
            Cell::Text(r.id.as_str().to_string()),
            Cell::Text(kind),
            Cell::Text(r.type_name.clone()),
            Cell::Text(r.level.clone()),
            Cell::Text(r.material.clone()),
        ];
        row.extend(all().map(|m| number(m, r.get(m))));
        takeoff.push(row);
    }
    for x in &t.site {
        let text = [
            x.name.clone(),
            format!("terrace {}", x.sort.name()),
            x.number().to_string(),
            "site".to_string(),
            x.material.clone(),
        ];
        let mut row: Vec<Cell> = text.map(Cell::Text).into();
        row.extend(all().map(|m| number(m, x.get(m))));
        takeoff.push(row);
    }
    let mut widths = vec![28, 9, 10, 8, 10];
    widths.extend([10; 9]);
    const XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
    const MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
    const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    const PKG: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
    let ct = format!(
        "{XML}<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/><Override PartName=\"/xl/worksheets/sheet1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/><Override PartName=\"/xl/worksheets/sheet2.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/><Override PartName=\"/xl/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml\"/></Types>\n"
    );
    let rels = format!(
        "{XML}<Relationships xmlns=\"{PKG}\"><Relationship Id=\"rId1\" Type=\"{REL}/officeDocument\" Target=\"xl/workbook.xml\"/></Relationships>\n"
    );
    let wb = format!(
        "{XML}<workbook xmlns=\"{MAIN}\" xmlns:r=\"{REL}\"><sheets><sheet name=\"Budget\" sheetId=\"1\" r:id=\"rId1\"/><sheet name=\"Takeoff\" sheetId=\"2\" r:id=\"rId2\"/></sheets></workbook>\n"
    );
    let wb_rels = format!(
        "{XML}<Relationships xmlns=\"{PKG}\"><Relationship Id=\"rId1\" Type=\"{REL}/worksheet\" Target=\"worksheets/sheet1.xml\"/><Relationship Id=\"rId2\" Type=\"{REL}/worksheet\" Target=\"worksheets/sheet2.xml\"/><Relationship Id=\"rId3\" Type=\"{REL}/styles\" Target=\"styles.xml\"/></Relationships>\n"
    );
    // styles: 0 plain, 1 bold, 2 #,##0.00, 3 #,##0.000, 4 bold #,##0.00
    let styles = format!(
        "{XML}<styleSheet xmlns=\"{MAIN}\"><numFmts count=\"1\"><numFmt numFmtId=\"164\" formatCode=\"#,##0.000\"/></numFmts><fonts count=\"2\"><font><sz val=\"11\"/><name val=\"Calibri\"/></font><font><b/><sz val=\"11\"/><name val=\"Calibri\"/></font></fonts><fills count=\"2\"><fill><patternFill patternType=\"none\"/></fill><fill><patternFill patternType=\"gray125\"/></fill></fills><borders count=\"1\"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs><cellXfs count=\"5\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\"/><xf numFmtId=\"0\" fontId=\"1\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyFont=\"1\"/><xf numFmtId=\"4\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyNumberFormat=\"1\"/><xf numFmtId=\"164\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyNumberFormat=\"1\"/><xf numFmtId=\"4\" fontId=\"1\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyFont=\"1\" applyNumberFormat=\"1\"/></cellXfs><cellStyles count=\"1\"><cellStyle name=\"Normal\" xfId=\"0\" builtinId=\"0\"/></cellStyles></styleSheet>\n"
    );
    zip(&[
        ("[Content_Types].xml", ct.into_bytes()),
        ("_rels/.rels", rels.into_bytes()),
        ("xl/workbook.xml", wb.into_bytes()),
        ("xl/_rels/workbook.xml.rels", wb_rels.into_bytes()),
        ("xl/styles.xml", styles.into_bytes()),
        (
            "xl/worksheets/sheet1.xml",
            sheet(&budget, &[14, 36, 6, 14, 16, 18]),
        ),
        ("xl/worksheets/sheet2.xml", sheet(&takeoff, &widths)),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_and_columns() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(col(0), "A");
        assert_eq!(col(25), "Z");
        assert_eq!(col(26), "AA");
        assert_eq!(col(27), "AB");
    }

    #[test]
    fn csv_quotes_when_needed() {
        assert_eq!(csv_field("a,b"), "\"a,b\"");
        assert_eq!(csv_field("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(csv_field("plain"), "plain");
    }
}
