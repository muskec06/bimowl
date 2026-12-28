// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
use super::*;
use bimowl_svg::path;

fn page(inner: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"420mm\" height=\"297mm\" viewBox=\"0 0 420 297\">{inner}</svg>"
    )
}

fn text(p: &Pdf) -> String {
    String::from_utf8_lossy(&p.bytes).to_string()
}

#[test]
fn a_page_is_as_large_as_its_paper_and_the_table_leads_to_every_object() {
    let sheets = [page("<path d=\"M0,0H10\"/>"), page("")];
    let p = pdf(&sheets, "İki").unwrap();
    let s = text(&p);
    assert_eq!(s.matches("/MediaBox[0 0 1190.551 841.89]").count(), 2);
    assert!(s.contains("/Title<FEFF0130006B0069>"));
    assert_eq!(p, pdf(&sheets, "İki").unwrap());
    // every place in the table is where its object starts
    let b = &p.bytes;
    let find = |w: &[u8]| b.windows(w.len()).rposition(|x| x == w).unwrap();
    let table = String::from_utf8_lossy(&b[find(b"xref\n0 ")..]).to_string();
    let rows: Vec<&str> = table.lines().filter(|l| l.ends_with(" 00000 n ")).collect();
    assert!(rows.len() > 10);
    for (i, r) in rows.iter().enumerate() {
        let at: usize = r[..10].parse().unwrap();
        assert!(b[at..].starts_with(format!("{} 0 obj", i + 1).as_bytes()));
    }
}

#[test]
fn rules_win_over_attributes_and_reach_inside() {
    let s = page(
        "<style>path{fill:none;stroke:#000}.a path{fill:#f00;stroke:none}.b{fill-opacity:.3}</style>\
         <g class=\"a b\"><path fill=\"#00ff00\" d=\"M1,2h3v4z\"/></g><path d=\"M5,6L7,8\"/>",
    );
    let s = text(&pdf(&[s], "").unwrap());
    assert!(s.contains("1 0 0 rg /G1 gs 1 2 m 4 2 l 4 6 l h f\n"), "{s}");
    assert!(s.contains("5 6 m 7 8 l S\n"), "{s}");
    assert!(s.contains("/G1<</ca 0.3/CA 1>>"));
}

#[test]
fn symbols_and_patterns_are_kept_once() {
    let s = page(
        "<defs><g id=\"p\"><path fill=\"#123456\" d=\"M0,0H9V9Z\"/></g>\
         <pattern id=\"t\" width=\"2\" height=\"3\" patternUnits=\"userSpaceOnUse\"><path d=\"M0,0H1V1Z\"/></pattern>\
         <pattern id=\"u\" href=\"#t\" patternTransform=\"rotate(90)\"/></defs>\
         <use href=\"#p\"/><use href=\"#p\" transform=\"matrix(2 0 0 2 5 5)\"/>\
         <rect width=\"5\" height=\"5\" fill=\"url(#t)\"/><rect width=\"6\" height=\"5\" fill=\"url(#u)\"/>\
         <rect width=\"7\" height=\"5\" fill=\"url(#t)\"/>",
    );
    let s = text(&pdf(&[s], "").unwrap());
    assert_eq!(s.matches("/Subtype/Form").count(), 1);
    assert_eq!(s.matches("/F0 Do").count(), 2);
    assert_eq!(s.matches("/PatternType 1").count(), 2);
    assert_eq!(s.matches("/T0 scn").count(), 2);
    assert!(s.contains("/XStep 2/YStep 3"));
}

#[test]
fn turkish_letters_are_put_together_and_strange_ones_told() {
    let s = page("<text x=\"10\" y=\"10\" font-size=\"10\" text-anchor=\"end\">ağ m² Ж</text>");
    let p = pdf(&[s], "").unwrap();
    assert_eq!(p.missing, ['Ж']);
    let s = text(&p);
    assert!(s.contains("/ActualText<FEFF0061011F0020006D00B200200416>"));
    // a g space m two space ?: 556 556 278 833 333 278 556
    assert!(
        s.contains("/R 10 Tf 1 0 0 -1 -23.9 10 Tm <6167206DB2203F> Tj"),
        "{s}"
    );
    assert!(s.contains("<80> Tj ET EMC"));
}

#[test]
fn arcs_end_where_they_should() {
    let segs = path::path("M10 0A10,10 0 0 1 0,10a5 5 0 1 0-5-5");
    let ends: Vec<(f64, f64)> = segs
        .iter()
        .filter_map(|s| match s {
            Seg::Curve(v) => Some((v[4], v[5])),
            _ => None,
        })
        .collect();
    assert_eq!(ends[0], (0.0, 10.0));
    assert_eq!(*ends.last().unwrap(), (-5.0, 5.0));
    // three quarters of a circle about (0, 5)
    assert_eq!(ends.len(), 4);
    for (x, y) in &ends[1..] {
        assert!(((x * x + (y - 5.0) * (y - 5.0)).sqrt() - 5.0).abs() < 1e-9);
    }
}

#[test]
fn pictures_go_in_as_they_are() {
    // a head of a PNG 2 x 1 and one of a JPEG 3 x 5: only their shape is read
    let chunk = |k: &[u8], d: &[u8]| [&(d.len() as u32).to_be_bytes()[..], k, d, &[0; 4]].concat();
    let png = |colour: u8| {
        let head = [0, 0, 0, 2, 0, 0, 0, 1, 8, colour, 0, 0, 0];
        let own = [
            chunk(b"IHDR", &head),
            chunk(b"IDAT", b"da"),
            chunk(b"IDAT", b"ta"),
        ];
        [
            b"\x89PNG\r\n\x1a\n".to_vec(),
            own.concat(),
            chunk(b"IEND", b""),
        ]
        .concat()
    };
    let p = picture::picture(&png(2)).unwrap();
    assert_eq!(p.size, (2, 1));
    let s = String::from_utf8_lossy(&p.object).to_string();
    assert!(
        s.contains("/Colors 3/") && s.ends_with("stream\ndata\nendstream"),
        "{s}"
    );
    // alpha
    assert!(picture::picture(&png(6)).is_none());
    let jpeg =
        b"\xff\xd8\xff\xe0\x00\x04ab\xff\xc0\x00\x0b\x08\x00\x05\x00\x03\x03\x01\x22\x00\xff\xd9";
    assert_eq!(picture::picture(jpeg).unwrap().size, (3, 5));
    assert!(picture::picture(&jpeg[..9]).is_none());
}

#[test]
fn drawings_in_a_drawing_keep_their_own_names() {
    let inner = |w: u32| {
        let s = format!(
            "<svg viewBox=\"0 0 9 9\"><defs><g id=\"a\"><rect width=\"{w}\" height=\"1\"/></g></defs><use href=\"#a\"/></svg>"
        );
        base64_of(s.as_bytes())
    };
    let sheet = format!(
        "<svg width=\"90mm\" height=\"90mm\" viewBox=\"0 0 90 90\"><image x=\"0\" y=\"0\" width=\"9\" height=\"9\" href=\"data:image/svg+xml;base64,{}\"/><image x=\"20\" y=\"0\" width=\"9\" height=\"9\" href=\"data:image/svg+xml;base64,{}\"/></svg>",
        inner(7),
        inner(5)
    );
    let made = pdf(&[sheet], "t").unwrap();
    let text = String::from_utf8_lossy(&made.bytes);
    // both forms are there, not the first one twice
    assert_eq!(text.matches("/Subtype/Form").count(), 2, "{text}");
}

fn base64_of(b: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in b.chunks(3) {
        let n = c.iter().fold(0_u32, |n, x| n << 8 | u32::from(*x)) << (8 * (3 - c.len()));
        for k in 0..4 {
            match k <= c.len() {
                true => out.push(char::from(T[(n >> (18 - 6 * k) & 63) as usize])),
                false => out.push('='),
            }
        }
    }
    out
}

#[test]
fn broken_files_are_told() {
    for bad in ["", "<svg", "<svg><g></svg>", "<html></html>", "</svg>"] {
        assert!(pdf(&[bad.to_string()], "").is_err(), "{bad}");
    }
}
