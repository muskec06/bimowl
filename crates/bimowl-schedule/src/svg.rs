// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The schedule as a picture: levels up, weeks across, a colour for each work, and under it the
//! money of every four weeks.

use crate::{MONTH, Schedule, Task};
use bimowl_core::model::Project;
use bimowl_cost::money;
use std::fmt::Write;

/// Hues in a fixed order that colour-blind readers tell apart; further works are grey.
const HUES: [&str; 8] = [
    "#257de0", "#f47230", "#00b894", "#f2a600", "#ee7fac", "#008a17", "#6a4ce2", "#ec4647",
];
const INK: &str = "#1d1d1b";
const SOFT: &str = "#6b6a66";
const LINE: &str = "#e4e2dd";
const BAR: f64 = 11.0;
const WIDTH: f64 = 1200.0;
const RIGHT: f64 = 24.0;

fn text(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('"', "&quot;")
}

/// `12.3M`, `450k`.
fn short(minor: i64) -> String {
    let v = minor as f64 / 100.0;
    match v {
        v if v >= 9.995e6 => format!("{:.0}M", v / 1e6),
        v if v >= 1e6 => format!("{:.1}M", v / 1e6),
        v if v >= 1e3 => format!("{:.0}k", v / 1e3),
        v => format!("{v:.0}"),
    }
}

/// Weeks between two lines, so that some ten are drawn.
fn step(weeks: usize) -> usize {
    let steps = [1, 2, 4, 8, 12, 26, 52];
    let fits = |s: &&usize| weeks / **s <= 16;
    steps.iter().find(fits).copied().unwrap_or(104)
}

pub fn write(p: &Project, s: &Schedule, currency: &str) -> String {
    let mut levels: Vec<_> = p.levels.iter().collect();
    levels.sort_by(|a, b| b.elevation.total_cmp(&a.elevation));
    levels.retain(|l| s.tasks.iter().any(|t| t.level == l.name));
    let longest = levels.iter().map(|l| l.name.len()).max().unwrap_or(0);
    let left = 24.0 + (longest as f64 * 7.0).max(40.0) + 10.0;
    let days = s.days().max(1) as f64;
    let weeks = s.weeks().max(1);
    let x = |day: usize| left + (WIDTH - RIGHT - left) * day as f64 / (weeks * s.week) as f64;
    let hue = |k: usize| HUES.get(k).copied().unwrap_or("#8d8b86");

    let mut out = String::new();
    // the works, in lines of the page
    let (mut lx, mut ly) = (24.0, 62.0);
    let mut legend = String::new();
    for (k, w) in s.works.iter().enumerate() {
        if s.span(k).is_none() {
            continue;
        }
        let wide = 24.0 + w.chars().count() as f64 * 7.2 + 18.0;
        if lx + wide > WIDTH - RIGHT {
            (lx, ly) = (24.0, ly + 20.0);
        }
        let _ = write!(
            legend,
            "<rect x=\"{lx:.0}\" y=\"{:.0}\" width=\"12\" height=\"12\" rx=\"3\" fill=\"{}\"/><text x=\"{:.0}\" y=\"{ly:.0}\">{}</text>",
            ly - 10.0,
            hue(k),
            lx + 18.0,
            text(w)
        );
        lx += wide;
    }
    let top = ly + 38.0;
    let mut y = top;
    let mut bars = String::new();
    for l in &levels {
        let mut here: Vec<&Task> = s.tasks.iter().filter(|t| t.level == l.name).collect();
        here.sort_by_key(|t| (t.start, t.work));
        // works that are there at once lie under each other
        let mut lanes: Vec<usize> = Vec::new();
        for t in here {
            let at = lanes.iter().position(|end| *end <= t.start);
            let at = at.unwrap_or_else(|| {
                lanes.push(0);
                lanes.len() - 1
            });
            lanes[at] = t.end;
            let (a, b) = (x(t.start), x(t.end));
            let _ = write!(
                bars,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{BAR}\" rx=\"2\" fill=\"{}\"><title>{} on {}: week {} to {}, {} days, {currency} {}</title></rect>",
                a + 0.5,
                y + at as f64 * (BAR + 2.0),
                (b - a - 1.0).max(1.0),
                hue(t.work),
                text(&s.works[t.work]),
                text(&t.level),
                s.week_of(t.start),
                s.week_of(t.end - 1),
                t.end - t.start,
                money(t.amount)
            );
        }
        let high = lanes.len().max(1) as f64 * (BAR + 2.0);
        let _ = write!(
            bars,
            "<text x=\"{:.0}\" y=\"{:.1}\" text-anchor=\"end\">{}</text>",
            left - 10.0,
            y + high / 2.0 + 3.0,
            text(&l.name)
        );
        y += high + 5.0;
    }
    let foot = y;
    let mut grid = String::new();
    let each = step(weeks);
    for w in (0..=weeks).step_by(each) {
        let at = x(w * s.week);
        let _ = write!(
            grid,
            "<path d=\"M{at:.1} {:.1}V{foot:.1}\" stroke=\"{LINE}\"/>",
            top - 6.0
        );
        if w > 0 {
            let _ = write!(
                grid,
                "<text x=\"{at:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{SOFT}\">{w}</text>",
                top - 12.0
            );
        }
    }
    let _ = write!(
        grid,
        "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"{SOFT}\">week</text>",
        left - 10.0,
        top - 12.0
    );

    let sums = s.money();
    let most = sums.iter().copied().max().unwrap_or(0).max(1) as f64;
    let (base, tall) = (foot + 150.0, 90.0);
    let mut paid = format!(
        "<text x=\"24\" y=\"{:.1}\" font-weight=\"600\">Money of every {MONTH} weeks, {currency}</text><path d=\"M{left:.1} {base:.1}H{:.1}\" stroke=\"{SOFT}\"/>",
        foot + 34.0,
        WIDTH - RIGHT
    );
    let near = sums.len() <= 20;
    for (i, m) in sums.iter().enumerate() {
        let (a, b) = (x(i * MONTH * s.week), x((i + 1) * MONTH * s.week));
        let b = b.min(WIDTH - RIGHT);
        let h = tall * *m as f64 / most;
        let _ = write!(
            paid,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{h:.1}\" fill=\"{}\"><title>weeks {} to {}: {currency} {}</title></rect>",
            a + 1.0,
            base - h,
            (b - a - 2.0).max(1.0),
            HUES[0],
            i * MONTH + 1,
            (i + 1) * MONTH,
            money(*m)
        );
        if near || *m as f64 == most {
            let _ = write!(
                paid,
                "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\">{}</text>",
                f64::midpoint(a, b),
                base - h - 5.0,
                short(*m)
            );
        }
    }
    let high = base + 24.0;
    let _ = write!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {WIDTH:.0} {high:.0}\" width=\"{WIDTH:.0}\" height=\"{high:.0}\" font-family=\"Helvetica, Arial, sans-serif\" font-size=\"12\" fill=\"{INK}\"><rect width=\"{WIDTH:.0}\" height=\"{high:.0}\" fill=\"#ffffff\"/><text x=\"24\" y=\"34\" font-size=\"18\" font-weight=\"600\">{}: {weeks} weeks</text>",
        text(&p.name)
    );
    let _ = write!(
        out,
        "<text x=\"{:.0}\" y=\"34\" text-anchor=\"end\" fill=\"{SOFT}\">{days:.0} working days, {} a week</text>{legend}{grid}{bars}{paid}</svg>",
        WIDTH - RIGHT,
        s.week
    );
    out.push('\n');
    out
}
