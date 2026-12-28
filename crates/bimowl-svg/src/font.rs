// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Helvetica, one of the fonts every reader has: nothing is embedded. Readers draw the letters of
//! Western Europe only, so Turkish ones are put together from a letter and its mark.

/// Codes for signs that WinAnsi lacks: names in the order of `MARKS`.
pub const DIFFERENCES: &str = "128/breve/dotaccent/cedilla/dotlessi";
const BREVE: u8 = 128;
const DOT: u8 = 129;
const CEDILLA: u8 = 130;
const DOTLESS: u8 = 131;
/// How much higher a mark sits on a capital, in thousandths of the height.
const CAPITAL: i32 = 195;

/// Widths of the codes 32 to 255 in thousandths of the height.
const REGULAR: [u16; 224] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 278, 278, 584, 584, 584, 556, 1015, 667, 667, 722, 722, 667,
    611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 278, 278, 278, 469, 556, 333, 556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500,
    222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334, 260, 334, 584,
    350, 333, 333, 333, 278, 333, 1000, 556, 556, 333, 1000, 667, 333, 1000, 350, 611, 350, 350,
    222, 222, 333, 333, 350, 556, 1000, 333, 1000, 500, 333, 944, 350, 500, 667, 278, 333, 556,
    556, 556, 556, 260, 556, 333, 737, 370, 556, 584, 333, 737, 333, 400, 584, 333, 333, 333, 556,
    537, 278, 333, 333, 365, 556, 834, 834, 834, 611, 667, 667, 667, 667, 667, 667, 1000, 722, 667,
    667, 667, 667, 278, 278, 278, 278, 722, 722, 778, 778, 778, 778, 778, 584, 778, 722, 722, 722,
    722, 667, 667, 611, 556, 556, 556, 556, 556, 556, 889, 500, 556, 556, 556, 556, 278, 278, 278,
    278, 556, 556, 556, 556, 556, 556, 556, 584, 611, 556, 556, 556, 556, 500, 556, 500,
];
/// Widths of the codes 32 to 255 in thousandths of the height.
const BOLD: [u16; 224] = [
    278, 333, 474, 556, 556, 889, 722, 238, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556,
    556, 556, 556, 556, 556, 556, 556, 333, 333, 584, 584, 584, 611, 975, 722, 722, 722, 722, 667,
    611, 778, 722, 278, 556, 722, 611, 833, 722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667,
    667, 611, 333, 278, 333, 584, 556, 333, 556, 611, 556, 611, 556, 333, 611, 611, 278, 278, 556,
    278, 889, 611, 611, 611, 611, 389, 556, 333, 611, 556, 778, 556, 556, 500, 389, 280, 389, 584,
    350, 333, 333, 333, 278, 500, 1000, 556, 556, 333, 1000, 667, 333, 1000, 350, 611, 350, 350,
    278, 278, 500, 500, 350, 556, 1000, 333, 1000, 556, 333, 944, 350, 500, 667, 278, 333, 556,
    556, 556, 556, 280, 556, 333, 737, 370, 556, 584, 333, 737, 333, 400, 584, 333, 333, 333, 611,
    556, 278, 333, 333, 365, 556, 834, 834, 834, 611, 722, 722, 722, 722, 722, 722, 1000, 722, 667,
    667, 667, 667, 278, 278, 278, 278, 722, 722, 778, 778, 778, 778, 778, 584, 778, 722, 722, 722,
    722, 667, 667, 611, 556, 556, 556, 556, 556, 556, 889, 556, 556, 556, 556, 556, 278, 278, 278,
    278, 611, 611, 611, 611, 611, 611, 611, 584, 611, 611, 611, 611, 611, 556, 611, 556,
];

/// A text ready to be shown.
pub struct Run {
    pub codes: Vec<u8>,
    /// Marks: code, how far from the start, how high; thousandths of the height.
    pub marks: Vec<(u8, i32, i32)>,
    pub width: i32,
}

/// Signs of WinAnsi beyond Latin 1.
const MORE: [(char, u8); 12] = [
    ('\u{2013}', 150),
    ('\u{2014}', 151),
    ('\u{2018}', 145),
    ('\u{2019}', 146),
    ('\u{201c}', 147),
    ('\u{201d}', 148),
    ('\u{201e}', 132),
    ('\u{2022}', 149),
    ('\u{2026}', 133),
    ('\u{152}', 140),
    ('\u{153}', 156),
    ('\u{178}', 159),
];

/// How wide a code is, in thousandths of the height.
pub fn width(code: u8, bold: bool) -> i32 {
    let widths = if bold { &BOLD } else { &REGULAR };
    i32::from(widths[usize::from(code.max(32)) - 32])
}

/// The codes of a text; a letter the font lacks becomes `?` and is told in `missing`.
pub fn run(text: &str, bold: bool, missing: &mut Vec<char>) -> Run {
    let wide = |c: u8| width(c, bold);
    let mut out = Run {
        codes: Vec::new(),
        marks: Vec::new(),
        width: 0,
    };
    for ch in text.chars() {
        let mut plain = |c: char| {
            let more = MORE.iter().find(|m| m.0 == c).map(|m| m.1);
            let known = u8::try_from(u32::from(c)).ok();
            let known = known.filter(|c| (32..127).contains(c) || *c >= 160);
            known.or(more).unwrap_or_else(|| {
                if !missing.contains(&c) {
                    missing.push(c);
                }
                b'?'
            })
        };
        let (code, mark) = match ch {
            'ğ' => (b'g', Some((BREVE, 0))),
            'Ğ' => (b'G', Some((BREVE, CAPITAL))),
            'İ' => (b'I', Some((DOT, CAPITAL))),
            'ş' => (b's', Some((CEDILLA, 0))),
            'Ş' => (b'S', Some((CEDILLA, 0))),
            'ı' => (DOTLESS, None),
            c => (plain(c), None),
        };
        if let Some((m, up)) = mark {
            out.marks
                .push((m, out.width + (wide(code) - wide(m)) / 2, up));
        }
        out.codes.push(code);
        out.width += wide(code);
    }
    out
}

/// Whether readers find another text in the codes than there is.
pub fn composed(text: &str) -> bool {
    text.chars().any(|c| "ğĞİşŞı".contains(c))
}
