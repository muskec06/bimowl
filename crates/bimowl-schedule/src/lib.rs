// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! bimowl-schedule: what stands when (D-151). A `work` line of the price book is one crew: it
//! does its items on the lowest level that has any, then on the next one up. It starts on a level
//! when it is done with the one before and the works it waits for are far enough. Quantities and
//! money are those of `bimowl cost`, to the last kurus. No calendar, no weather, no levelling of
//! crews.
//!
//! - W0203 items with quantities that no `work` line does

pub mod svg;

use bimowl_core::diag::Diagnostic;
use bimowl_core::model::Project;
use bimowl_cost::{Book, Until, amount, shares, site_shares};
use bimowl_qto::Takeoff;
use std::collections::BTreeMap;

/// Money is summed over so many weeks.
pub const MONTH: usize = 4;

/// A crew on one level.
#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    /// Index in [`Schedule::works`].
    pub work: usize,
    pub level: String,
    /// Working days from the first, 0: the first day itself.
    pub start: usize,
    /// The day after its last.
    pub end: usize,
    /// Minor units.
    pub amount: i64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Schedule {
    pub works: Vec<String>,
    /// By work, then from the lowest level up.
    pub tasks: Vec<Task>,
    /// Working days a week.
    pub week: usize,
    /// In minor units: items no work does.
    pub left: i64,
    /// The day after which an element stands, by its id.
    pub stands: BTreeMap<String, usize>,
}

impl Schedule {
    /// The whole of it, in working days.
    pub fn days(&self) -> usize {
        self.tasks.iter().map(|t| t.end).max().unwrap_or(0)
    }

    pub fn weeks(&self) -> usize {
        self.days().div_ceil(self.week)
    }

    /// The week, from 1, a day is in.
    pub fn week_of(&self, day: usize) -> usize {
        day / self.week + 1
    }

    /// First day and the day after the last of a work; `None` if it has nothing to do.
    pub fn span(&self, work: usize) -> Option<(usize, usize)> {
        let of = || self.tasks.iter().filter(|t| t.work == work);
        Some((of().map(|t| t.start).min()?, of().map(|t| t.end).max()?))
    }

    /// Money of every [`MONTH`] weeks, a task spread evenly over its days.
    pub fn money(&self) -> Vec<i64> {
        let days = self.week * MONTH;
        let mut out = vec![0; self.days().div_ceil(days)];
        for t in &self.tasks {
            let n = (t.end - t.start) as i128;
            // what is spent when `d` of its days are over; the last day settles the rounding
            let by = |d: usize| (i128::from(t.amount) * d as i128 / n) as i64;
            for d in t.start..t.end {
                out[d / days] += by(d + 1 - t.start) - by(d - t.start);
            }
        }
        out
    }

    /// Whether an element stands at the end of a week.
    pub fn stands(&self, id: &str, week: usize) -> bool {
        self.stands.get(id).is_some_and(|d| *d <= week * self.week)
    }
}

/// `Err`: the `work` lines cannot be used.
pub fn schedule(
    p: &Project,
    book: &Book,
    t: &Takeoff,
) -> Result<(Schedule, Vec<Diagnostic>), Vec<Diagnostic>> {
    if book.works.is_empty() {
        let hint = "e.g. work frame CONC-SLAB 80, CONC-COL 20 (units a day), then work facade CURTAIN 60 after frame gap 3";
        let msg = "the price book has no `work` lines";
        return Err(vec![
            Diagnostic::error(&book.file, 1, 1, "E0209", msg).with_hint(hint),
        ]);
    }
    let mut bad = Vec::new();
    for w in &book.works {
        for (code, _) in w.items.iter().filter(|i| book.item(&i.0).is_none()) {
            let msg = format!(
                "work {} does {code}, which the book has no item for",
                w.name
            );
            let d = Diagnostic::error(&w.file, w.line, 1, "E0203", msg);
            bad.push(d.with_hint("define it with an item line"));
        }
    }
    if !bad.is_empty() {
        return Err(bad);
    }
    let mut order: Vec<usize> = (0..p.levels.len()).collect();
    order.sort_by(|a, b| p.levels[*a].elevation.total_cmp(&p.levels[*b].elevation));
    let names: Vec<&str> = order.iter().map(|i| p.levels[*i].name.as_str()).collect();
    let rank = |level: &str| names.iter().position(|n| *n == level).unwrap_or(0);

    let all = shares(book, t);
    let mut sums: BTreeMap<(&str, usize), i64> = BTreeMap::new();
    for s in &all {
        *sums.entry((s.code, rank(&s.row.level))).or_insert(0) += s.quantity;
    }
    // an item is rounded once, as in the budget: each level gets what the sum so far adds
    let mut costs: BTreeMap<(&str, usize), i64> = BTreeMap::new();
    let (mut done, mut spent) = (BTreeMap::new(), BTreeMap::new());
    for ((code, level), q) in &sums {
        let price = book.item(code).and_then(|i| i.price).unwrap_or(0);
        let so_far: &mut i64 = done.entry(*code).or_insert(0);
        *so_far += q;
        let paid: &mut i64 = spent.entry(*code).or_insert(0);
        let now = amount(*so_far, price);
        costs.insert((code, *level), now - *paid);
        *paid = now;
    }

    // terraces are done with the lowest level, each item rounded once there too
    let mut plot: BTreeMap<&str, (i64, i64)> = BTreeMap::new();
    for (code, (q, _)) in site_shares(book, t) {
        let price = book.item(code).and_then(|i| i.price).unwrap_or(0);
        plot.insert(code, (q, amount(q, price)));
    }

    // (level, end) of each work, from the lowest level up
    let mut ends: Vec<Vec<(usize, usize)>> = Vec::new();
    // when it is done up to a level, and what it waits for there too: also where it has nothing to do
    let mut ready: Vec<Vec<usize>> = Vec::new();
    let mut tasks = Vec::new();
    for (k, w) in book.works.iter().enumerate() {
        let (mut mine, mut upto, mut free) = (Vec::new(), Vec::new(), 0);
        for (level, name) in names.iter().enumerate() {
            let waits = w.after.iter().map(|a| {
                let other = book.works.iter().position(|x| x.name == a.work);
                let other: &[usize] = other.map_or(&[], |i| &ready[i]);
                let last = names.len() - 1;
                other[match a.until {
                    Until::All => last,
                    Until::Above(n) => (level + n).min(last),
                }]
            });
            let start = waits.max().unwrap_or(0).max(free);
            let here = |i: &(String, f64)| {
                let own = sums.get(&(i.0.as_str(), level));
                let site = plot.get(i.0.as_str()).filter(|_| level == 0);
                (own.is_some() || site.is_some()).then(|| {
                    let q = own.unwrap_or(&0) + site.map_or(0, |x| x.0);
                    q as f64 / 1000.0 / i.1
                })
            };
            let days: Vec<f64> = w.items.iter().filter_map(here).collect();
            if days.is_empty() {
                upto.push(start);
                continue;
            }
            let days = ((days.iter().sum::<f64>() - 1e-9).ceil() as usize).max(1);
            free = start + days;
            upto.push(free);
            mine.push((level, free));
            let paid = |i: &(String, f64)| {
                let site = plot.get(i.0.as_str()).filter(|_| level == 0);
                costs.get(&(i.0.as_str(), level)).unwrap_or(&0) + site.map_or(0, |x| x.1)
            };
            tasks.push(Task {
                work: k,
                level: name.to_string(),
                start,
                end: free,
                amount: w.items.iter().map(paid).sum(),
            });
        }
        ends.push(mine);
        ready.push(upto);
    }

    let work_of = |code: &str| {
        let does = |w: &bimowl_cost::Work| w.items.iter().any(|i| i.0 == code);
        book.works.iter().position(does)
    };
    let until = |k: usize, level: usize| {
        let on = ends[k].iter().find(|s| s.0 == level);
        on.map(|s| s.1)
    };
    let mut stands: BTreeMap<String, usize> = BTreeMap::new();
    for s in &all {
        let day = work_of(s.code).and_then(|k| until(k, rank(&s.row.level)));
        // a wall stands before it is painted; a room is there when its floor is
        if let Some(day) = day.filter(|_| !s.layer || s.row.kind == bimowl_core::model::Kind::Space)
        {
            let at = stands.entry(s.row.id.to_string()).or_insert(0);
            *at = day.max(*at);
        }
    }
    let mut left: Vec<&str> = Vec::new();
    for i in &book.items {
        let any = sums.keys().any(|k| k.0 == i.code) || plot.contains_key(i.code.as_str());
        if any && work_of(&i.code).is_none() {
            left.push(&i.code);
        }
    }
    let rest =
        |code: &&str| spent.get(code).copied().unwrap_or(0) + plot.get(code).map_or(0, |x| x.1);
    let unplanned = left.iter().map(rest).sum();
    let mut diags = Vec::new();
    if !left.is_empty() {
        let msg = format!("no work does {}", left.join(", "));
        let hint = format!("e.g. work fit {} 10 after {}", left[0], book.works[0].name);
        diags.push(Diagnostic::warning(&book.file, 1, 1, "W0203", msg).with_hint(hint));
    }
    // what has no price of its own comes with the last work of its level
    let end = tasks.iter().map(|t| t.end).max().unwrap_or(0);
    for r in &t.rows {
        if !stands.contains_key(r.id.as_str()) {
            let level = rank(&r.level);
            let here = ends.iter().flatten().filter(|s| s.0 == level);
            let day = here.map(|s| s.1).max().unwrap_or(end);
            stands.insert(r.id.to_string(), day);
        }
    }
    let out = Schedule {
        works: book.works.iter().map(|w| w.name.clone()).collect(),
        tasks,
        week: book.week.unwrap_or(5) as usize,
        left: unplanned,
        stands,
    };
    Ok((out, diags))
}

#[cfg(test)]
mod tests;
