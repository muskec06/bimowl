// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The sheet of what a building gives off: a table by item with a bar for each. The numbers are those of
//! `bimowl carbon`, from a book the user keeps.

use crate::areas::{half, number};
use crate::lists::{GAP, List, PAPER, ROW, Sheet, long};
use crate::{Paper, say};
use bimowl_core::model::{Mm, Project};

/// An item of the book and what it gives off.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub what: String,
    pub quantity: f64,
    pub unit: &'static str,
    pub kg: f64,
    /// Who says so.
    pub from: String,
}

/// So many items are told one by one on a sheet, the heaviest first.
const MOST: usize = 32;
/// Letters of a cell.
const LETTERS: usize = 44;
const HIGH: Mm = 3.0;
const SCALE: f64 = 100.0;

/// `area`: m² gross.
pub fn list(p: &Project, mut rows: Vec<Row>, area: f64) -> List {
    let word = |w: &'static str| say::word(&p.language, w).to_string();
    rows.sort_by(|a, b| b.kg.total_cmp(&a.kg).then_with(|| a.what.cmp(&b.what)));
    let all: f64 = rows.iter().map(|r| r.kg).sum();
    let part = |kg: f64| number(p, 100.0 * kg / all.abs().max(1e-9), 0);
    let short = |t: &str| match t.chars().count() > LETTERS {
        true => t.chars().take(LETTERS - 1).chain(['…']).collect(),
        false => t.to_string(),
    };
    let heads = ["item", "quantity", "kg CO2", "%", "source"];
    let mut cells = vec![heads.map(word).to_vec()];
    for r in rows.iter().take(MOST) {
        cells.push(vec![
            short(&r.what),
            format!("{} {}", number(p, r.quantity, 1), r.unit),
            number(p, r.kg, 0),
            part(r.kg),
            short(&r.from),
        ]);
    }
    let rest: f64 = rows.iter().skip(MOST).map(|r| r.kg).sum();
    if rows.len() > MOST {
        cells.push(vec![
            word("the others"),
            String::new(),
            number(p, rest, 0),
            part(rest),
            String::new(),
        ]);
    }
    cells.push(vec![
        word("in all"),
        String::new(),
        number(p, all, 0),
        String::new(),
        String::new(),
    ]);
    if rows.iter().all(|r| r.from.is_empty()) {
        cells.iter_mut().for_each(|r| r.truncate(4));
    }
    let widths: Vec<Mm> = (0..cells[0].len())
        .map(|i| cells.iter().map(|r| long(&r[i])).fold(0.0, Mm::max) + 4.0)
        .collect();
    let mut s = Sheet::new(p, "carbon", SCALE);
    let table: Vec<Vec<Vec<String>>> = cells
        .into_iter()
        .map(|r| r.into_iter().map(|c| vec![c]).collect())
        .collect();
    s.table((0.0, 0.0), &widths, &table);
    // the bars beside it, the heaviest as long as the sheet lets it
    let left = widths.iter().sum::<Mm>() + GAP;
    let room = (PAPER.0 - left).max(20.0);
    let most = rows.iter().map(|r| r.kg).fold(0.0, f64::max).max(1e-9);
    for (i, r) in rows.iter().take(MOST).enumerate().filter(|x| x.1.kg > 0.0) {
        let y = -ROW * (i + 1) as f64 - (ROW + HIGH) / 2.0;
        s.rect("A-AREA", (left, y), (room * r.kg / most, HIGH));
    }
    let mut y = -ROW * table.len() as f64 - GAP;
    let mut line = |t: &str| {
        s.text((half(t), y), t);
        y -= ROW;
    };
    if area > 0.0 {
        let each = [number(p, all / area, 0), number(p, area, 0)];
        line(&say::say(
            &p.language,
            "{0} kg CO2 for a m2 of {1} m2 gross",
            &[&each[0], &each[1]],
        ));
    }
    line(say::word(
        &p.language,
        "What is built, by the values in the owner's book: a sum, no certificate.",
    ));
    s.d.paper = Paper {
        scale: Some(SCALE),
        ..Paper::default()
    };
    List {
        name: "carbon".into(),
        sheets: vec![s.d],
        csv: String::new(),
    }
}
