// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! With `language tr` or `de` a whole set reads in that language (D-181).

use bimowl_core::model::{Look, Project};
use bimowl_core::resolve::{FsLoader, load_sources};
use bimowl_draw::set::{Entry, View, cover_marks, draw, words};
use bimowl_draw::svg::{Mark, Stamp, title_block};
use bimowl_draw::{Allowed, Drawing, Paper, Shape, lists, say};

fn load(ex: &str, language: &str) -> Project {
    let root = env!("CARGO_MANIFEST_DIR");
    let file = format!("{root}/../../examples/{ex}/main.bimowl");
    let mut p = load_sources(&file, &FsLoader).project.expect("resolves");
    p.language = language.into();
    p.name = "X".into();
    p.title = vec![("client", "1".into()), ("by", "2".into())];
    p
}

/// Every text of every sheet, with title blocks and cover.
fn texts(p: &Project) -> Vec<String> {
    let g = bimowl_geom::build(p);
    let allowed = Allowed::default();
    let mut views = vec![View::Site(&allowed)];
    views.extend(Look::ALL.map(View::Elevation));
    views.extend(p.sections.iter().map(|s| View::Section(&s.name)));
    for l in &p.levels {
        views.extend([
            View::Plan(&l.name),
            View::Services(&l.name),
            View::Power(&l.name),
            View::Foundations(&l.name),
        ]);
    }
    let paper = Paper::default();
    let mut all: Vec<Drawing> = (views.iter())
        .filter_map(|v| draw(p, &g, v, &paper))
        .collect();
    all.extend(lists::lists(p, &g).into_iter().flat_map(|l| l.sheets));
    let risers = bimowl_draw::risers::sheets(p, &g, &paper);
    all.extend(risers.into_iter().map(|r| r.1));
    let boards = bimowl_draw::power::boards(p, &g, &paper);
    all.extend(boards.into_iter().map(|r| r.1));
    let stamp = Stamp {
        number: "101".into(),
        words: words(p),
        ..Stamp::default()
    };
    let entries: Vec<Entry> = all.iter().map(|d| Entry::of(p, d, "101")).collect();
    let mut marks: Vec<Mark> = (cover_marks(p, &entries, "m", &stamp).into_iter())
        .flat_map(|x| x.1)
        .collect();
    let mut out = Vec::new();
    for d in &all {
        marks.extend(title_block(d, "m", &stamp));
        out.extend(d.prims.iter().filter_map(|x| match &x.shape {
            Shape::Text(_, _, t) => Some(t.clone()),
            _ => None,
        }));
    }
    out.extend(marks.into_iter().filter_map(|m| match m {
        Mark::Text { text, .. } => Some(text),
        _ => None,
    }));
    out.sort();
    out.dedup();
    out
}

/// `text` is the phrase with something in its holes.
fn says(phrase: &str, text: &str) -> bool {
    let mut parts = phrase.split('{').enumerate().map(|(i, x)| match i {
        0 => x,
        _ => x.split_once('}').map_or("", |y| y.1),
    });
    let Some(mut left) = text.strip_prefix(parts.next().unwrap_or("")) else {
        return false;
    };
    let rest: Vec<&str> = parts.collect();
    let Some((last, middle)) = rest.split_last() else {
        return left.is_empty();
    };
    for m in middle {
        let Some(i) = left.find(m) else { return false };
        left = &left[i + m.len()..];
    }
    left.ends_with(last)
}

#[test]
fn no_english_is_left_on_the_sheets() {
    for (language, col) in [("tr", 1), ("de", 2)] {
        let mut seen = 0;
        for ex in ["villa", "office", "school"] {
            let all = texts(&load(ex, language));
            for row in say::table() {
                let (en, own) = (row[0].trim_start_matches('='), row[col]);
                if en == own {
                    continue;
                }
                // a word of materials stands in a row of them
                let one = row[0].starts_with('=');
                for t in &all {
                    let left = match one {
                        true => t.split(", ").any(|w| w == en),
                        false => says(en, t) && !says(own, t),
                    };
                    assert!(!left, "{language} {ex}: `{t}` is still `{en}`");
                    seen += usize::from(says(own, t));
                }
            }
            // rooms and what they are for
            for w in ["living", "kitchen", "corridor", "stairs", "classroom"] {
                assert!(!all.iter().any(|t| t == w), "{language} {ex}: {w}");
            }
        }
        assert!(seen > 150, "{language}: only {seen} phrases seen");
    }
}

#[test]
fn a_set_reads_as_an_office_would_write_it() {
    let all = texts(&load("villa", "tr"));
    for t in [
        "X L00 planı (kesit +1200 mm)",
        "L00 planı",
        "S kesiti, B aksı (batıya bakış)",
        "L01 +3,100",
        "160,8 m², %16,2",
        "Çocuk odası 2",
        "51,6 m²",
        "Ölçek 1:100 (A3) · m",
        "alüminyum, antrasit, cam",
        "ST9: 900 geniş, 400 kalın, üst kot -0,340, 7 adet",
    ] {
        assert!(all.iter().any(|x| x == t), "{t}");
    }
    // what the author says counts before the table
    let mut p = load("villa", "tr");
    p.labels.push(("living".into(), "Oturma".into()));
    p.labels.push(("chalk".into(), "kırık beyaz".into()));
    let all = texts(&p);
    for t in ["Oturma", "kırık beyaz"] {
        assert!(all.iter().any(|x| x == t), "{t}");
    }
}

#[test]
fn every_row_of_the_table_has_all_languages_and_the_same_holes() {
    let holes = |t: &str| {
        let mut h: Vec<_> = t
            .split('{')
            .skip(1)
            .map(|x| x.chars().next().unwrap())
            .collect();
        h.sort();
        h
    };
    let mut keys = Vec::new();
    for row in say::table() {
        assert_eq!(row.len(), 3, "{row:?}");
        assert!(row.iter().all(|t| !t.is_empty()), "{row:?}");
        assert!(row.iter().all(|t| holes(t) == holes(row[0])), "{row:?}");
        assert!(!keys.contains(&row[0]), "{} twice", row[0]);
        keys.push(row[0]);
    }
    // braces that are filled in stay as they are
    assert_eq!(say::say("tr", "{0} plan {1}", &["{1}", "a"]), "{1} a planı");
    assert_eq!(say::upper("tr", "iniş"), "İniş");
}
