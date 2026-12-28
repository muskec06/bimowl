// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Letters as lines through their middle (assets/letters.txt): drawn for bimowl, so that a picture
//! needs no font, and as wide as those of Helvetica, so that a sheet looks as in a browser.

use crate::flat::{Line, lines};
use bimowl_svg::ONE;
use bimowl_svg::path::path;
use std::collections::HashMap;
use std::sync::OnceLock;

const LETTERS: &str = include_str!("../../../assets/letters.txt");

/// A letter with a mark: codes of Latin 1, the letter, and the mark over it.
fn marked(code: u8) -> Option<(u8, &'static str)> {
    let mark = match code {
        192..=197 | 224..=229 => ["`", "´", "^", "~", "¨", "o"][usize::from((code - 192) % 32)],
        199 | 231 => ",",
        200..=203 | 232..=235 | 204..=207 | 236..=239 => {
            ["`", "´", "^", "¨"][usize::from((code - 200) % 4)]
        }
        209 | 241 => "~",
        210..=214 | 242..=246 => ["`", "´", "^", "~", "¨"][usize::from((code - 210) % 32)],
        217..=220 | 249..=252 => ["`", "´", "^", "¨"][usize::from((code - 217) % 32)],
        221 | 253 => "´",
        255 => "¨",
        _ => return None,
    };
    let small = |a: u8, b: u8| if code >= 224 { b } else { a };
    let of = match code & 31 {
        0..=5 => small(b'A', b'a'),
        7 => small(b'C', b'c'),
        8..=11 => small(b'E', b'e'),
        // an i loses its dot
        12..=15 => small(b'I', 131),
        17 => small(b'N', b'n'),
        18..=22 => small(b'O', b'o'),
        25..=28 => small(b'U', b'u'),
        _ => small(b'Y', b'y'),
    };
    Some((of, mark))
}

/// The mark over a small letter whose middle is at 0.
fn mark(sign: &str) -> &'static str {
    match sign {
        "`" => "M-6,69L4,57",
        "´" => "M6,69L-4,57",
        "^" => "M-9,57L0,68L9,57",
        "~" => "M-12,60Q-6,68 0,63Q6,58 12,66",
        "¨" => "M-9,61V65M9,61V65",
        "o" => "M-6,63A6,6 0 1 1 6,63A6,6 0 1 1 -6,63Z",
        _ => "M0,3Q8,-4 5,-12Q-1,-18 -9,-14",
    }
}

fn known() -> &'static HashMap<u8, Vec<Line>> {
    static ALL: OnceLock<HashMap<u8, Vec<Line>>> = OnceLock::new();
    ALL.get_or_init(|| {
        let rows = LETTERS.lines().filter_map(|l| {
            let (code, d) = l.split_once(' ')?;
            Some((code.parse().ok()?, lines(&path(d), &ONE, 0.6)))
        });
        rows.collect()
    })
}

/// The lines of a letter `width` wide (hundredths of the size); `None` if there is none.
pub fn letter(code: u8, width: f64) -> Option<Vec<Line>> {
    if code == b' ' || code == 160 {
        return Some(Vec::new());
    }
    let Some((of, sign)) = marked(code) else {
        return known().get(&code).cloned();
    };
    let mut all = known().get(&of)?.clone();
    let up = if code < 224 && sign != "," { 19.5 } else { 0.0 };
    let to = [1.0, 0.0, 0.0, 1.0, width / 2.0, up];
    all.extend(lines(&path(mark(sign)), &to, 0.6));
    Some(all)
}
