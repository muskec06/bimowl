// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What working drawings say, in the language of the model (assets/sheets.txt): the English is the
//! key, so a sheet without a language says just that (D-181).

use crate::colour;
use bimowl_core::model::{LANGUAGES, Project};

const SHEETS: &str = include_str!("../../../assets/sheets.txt");

/// The words of the table: English, and the others in the order of [`LANGUAGES`].
pub fn table() -> impl Iterator<Item = Vec<&'static str>> {
    let lines = SHEETS
        .lines()
        .filter(|l| !l.starts_with("# ") && !l.is_empty());
    lines.map(|l| l.split(" | ").map(str::trim).collect())
}

/// A language that is not English.
fn other(language: &str) -> Option<usize> {
    LANGUAGES.iter().position(|l| *l == language && *l != "en")
}

fn found(key: &str, language: &str) -> Option<&'static str> {
    let col = other(language)?;
    table()
        .find(|r| r[0] == key)
        .and_then(|r| r.get(col).copied())
}

/// A word or phrase of the table that has nothing to fill in.
pub fn word(language: &str, en: &'static str) -> &'static str {
    debug_assert!(table().any(|r| r[0] == en), "assets/sheets.txt: {en}");
    found(en, language).unwrap_or(en)
}

/// A phrase of the table with `{0}`, `{1}` … filled in.
pub fn say(language: &str, en: &str, with: &[&str]) -> String {
    debug_assert!(table().any(|r| r[0] == en), "assets/sheets.txt: {en}");
    let mut left = found(en, language).unwrap_or(en);
    let mut out = String::new();
    // in one pass: what is filled in may have braces of its own
    while let Some(i) = left.find('{') {
        let end = left[i..].find('}').map_or(left.len(), |k| i + k);
        out += &left[..i];
        let k: Option<usize> = left[i + 1..end].parse().ok();
        out += k.and_then(|k| with.get(k)).copied().unwrap_or_default();
        left = left.get(end + 1..).unwrap_or_default();
    }
    out + left
}

/// A number as the language writes it: with a decimal comma.
pub fn decimal(language: &str, number: String) -> String {
    match other(language) {
        Some(_) => number.replace('.', ","),
        None => number,
    }
}

/// `+3.000`: a height in m.
pub fn height(language: &str, mm: f64) -> String {
    let sign = if mm < 0.0 { "-" } else { "+" };
    decimal(language, format!("{sign}{:.3}", mm.abs() / 1000.0))
}

/// What the author calls something, or a word both tables may have; as it stands in English.
fn known(p: &Project, w: &str) -> Option<String> {
    other(&p.language)?;
    let own = p.labels.iter().find(|l| l.0 == w).map(|l| l.1.clone());
    let in_table = || found(w, &p.language).map(str::to_string);
    own.or_else(in_table)
}

/// The use of a room.
pub fn usage(p: &Project, w: &str) -> String {
    if other(&p.language).is_none() {
        return w.to_string();
    }
    let ours = known(p, w).filter(|_| colour::word(w, "").is_none());
    ours.map_or_else(|| colour::called(p, w), |t| upper(&p.language, &t))
}

/// What a plan writes over the use of a room: a name with a translation or of the author's own, not the key of
/// a room in a home.
pub fn title(p: &Project, whole: &str) -> Option<String> {
    let last = whole.rsplit('.').next().unwrap_or(whole);
    if other(&p.language).is_none() {
        return Some(whole.to_string());
    }
    if last.parse::<u32>().is_ok() {
        return Some(name(p, whole));
    }
    let said = name(p, last);
    (said != last || last == whole).then_some(said)
}

/// A material, a stuff or a look.
pub fn stuff(p: &Project, w: &str) -> String {
    let key = format!("={w}");
    let floor = || {
        other(&p.language)?;
        let w = colour::word(&key, &p.language)?.1;
        Some(lower(&p.language, w))
    };
    let own = known(p, w).filter(|_| p.labels.iter().any(|l| l.0 == w));
    own.or_else(|| known(p, &key))
        .or_else(floor)
        .unwrap_or_else(|| w.to_string())
}

/// What runs in a shaft or stands in its name.
pub fn plain(p: &Project, w: &str) -> String {
    let room = || {
        other(&p.language)?;
        colour::word(w, &p.language).map(|x| x.1.to_string())
    };
    known(p, w).or_else(room).unwrap_or_else(|| w.to_string())
}

/// The name of a room: `flat-2.bedroom-1` is `Daire 2 / Yatak odası 1` where the words are known.
pub fn name(p: &Project, name: &str) -> String {
    if other(&p.language).is_none() {
        return name.to_string();
    }
    let parts = name.split('.').map(|w| {
        let of = |w: &str| {
            let own = p.labels.iter().find(|l| l.0 == w).map(|l| l.1.clone());
            own.or_else(|| colour::word(w, &p.language).map(|x| x.1.to_string()))
                .or_else(|| known(p, w).map(|t| upper(&p.language, &t)))
        };
        let numbered = || {
            let (w, n) = w.rsplit_once('-')?;
            n.parse::<u32>().ok()?;
            Some(format!("{} {n}", of(w)?))
        };
        of(w).or_else(numbered).unwrap_or_else(|| w.to_string())
    });
    let mut out = String::new();
    for w in parts {
        // the third flat, not a room of it
        let next = w.parse::<u32>().is_ok();
        out += if out.is_empty() {
            ""
        } else if next {
            " "
        } else {
            " / "
        };
        out += &w;
    }
    out
}

/// With a small first letter, as in a row of materials. German nouns keep theirs.
fn lower(language: &str, w: &str) -> String {
    let mut c = w.chars();
    let first = match (language, c.next()) {
        ("de", _) | (_, None) => return w.to_string(),
        ("tr", Some('I')) => "ı".to_string(),
        ("tr", Some('İ')) => "i".to_string(),
        (_, Some(x)) => x.to_lowercase().to_string(),
    };
    first + c.as_str()
}

/// With a capital first letter.
pub fn upper(language: &str, w: &str) -> String {
    let mut c = w.chars();
    let first = match (language, c.next()) {
        (_, None) => return String::new(),
        ("tr", Some('i')) => "İ".to_string(),
        (_, Some(x)) => x.to_uppercase().to_string(),
    };
    first + c.as_str()
}
