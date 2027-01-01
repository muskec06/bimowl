// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Riser diagram of extract: each shaft for air with the rooms it takes air from on every level, the sizes
//! of its ducts and what goes up. Not to scale, levels that are alike once. Made from `bimowl air`.

use crate::risers::{LINE, N, TALL, at, from, wide};
use crate::svg::Paper;
use crate::{Drawing, Shape, pipes, say};
use bimowl_air::{Floor, Stack, Ways, ways};
use bimowl_core::model::{Mm, Project};
use bimowl_geom::Geometry;

/// For the names of the levels, and between two shafts (on paper, as all here).
const LEFT: Mm = 30.0;
const GAP: Mm = 12.0;
/// From one floor to the next: at least this, and so much over the lines of its rooms.
const STOREY: Mm = 14.0;
const OVER: Mm = 6.0;
/// To the left of what goes up, for its size.
const BEFORE: Mm = 16.0;
/// From what goes up to the names of rooms.
const ARM: Mm = 16.0;
/// Half the side of a grille.
const HALF: Mm = 1.0;

/// `D125`; more than the largest size is said as what it carries alone.
fn size(w: &Ways, flow: f64) -> String {
    w.size(flow).map_or("?".into(), |d| format!("D{d:.0}"))
}

fn flow(p: &Project, v: f64) -> String {
    say::decimal(&p.language, format!("{v:.0} m3/h"))
}

/// What a level brings to a shaft: a line for each room, and the size of the last piece before the shaft.
struct Arm {
    rooms: Vec<String>,
    size: String,
}

struct Column<'a> {
    stack: &'a Stack,
    floors: Vec<&'a Floor>,
}

impl Column<'_> {
    fn arm(&self, p: &Project, w: &Ways, level: &str) -> Option<Arm> {
        let f = self.floors.iter().find(|f| f.level == level)?;
        let ways = f.from.iter().zip(&f.takes).filter(|x| x.0.1.is_some());
        let of = ways.map(|((i, _), takes)| {
            let e = &p.elements[*i];
            format!("{} {}", e.name, flow(p, *takes))
        });
        // and the unit where it stands
        let unit = self.stack.unit.map(|u| &p.elements[u]);
        let unit = unit.filter(|e| e.level == level);
        let unit = unit.map(|e| format!("{} {}", e.name, flow(p, self.stack.total)));
        let most = f.legs.iter().map(|l| l.flow).fold(0.0, f64::max);
        Some(Arm {
            rooms: unit.into_iter().chain(of).collect(),
            size: size(w, most),
        })
    }

    /// What goes up from a level, if the shaft is open there.
    fn up(&self, level: &str) -> Option<f64> {
        let mut up = self.stack.up.iter();
        up.find(|u| u.0 == level).map(|u| u.2)
    }
}

/// The sheet, if any room has extract: `air`, or `air-2` and so on where one paper is too small.
pub fn sheets(p: &Project, g: &Geometry, largest: &Paper) -> Vec<(String, Drawing)> {
    let w = ways(p, g);
    let columns: Vec<Column> = (w.stacks.iter())
        .map(|stack| Column {
            stack,
            floors: (w.floors.iter())
                .filter(|f| f.shaft == stack.shaft && f.supply == stack.supply)
                .collect(),
        })
        .collect();
    if columns.is_empty() {
        return Vec::new();
    }
    // what each level says; those that say the same are drawn once
    let mut rows: Vec<(Vec<&str>, Vec<Option<Arm>>)> = Vec::new();
    for l in &p.levels {
        let arms: Vec<_> = (columns.iter()).map(|c| c.arm(p, &w, &l.name)).collect();
        if columns.iter().all(|c| c.up(&l.name).is_none()) && arms.iter().all(Option::is_none) {
            continue;
        }
        let same = |a: &Option<Arm>, b: &Option<Arm>| match (a, b) {
            (Some(a), Some(b)) => a.rooms == b.rooms && a.size == b.size,
            (None, None) => true,
            _ => false,
        };
        // a level where the size of what goes up changes is drawn too
        let up = |l: &str| -> Vec<Option<String>> {
            columns
                .iter()
                .map(|c| c.up(l).map(|v| size(&w, v)))
                .collect()
        };
        let like = rows.last_mut().filter(|r| {
            r.1.iter().zip(&arms).all(|(a, b)| same(a, b)) && up(r.0[0]) == up(&l.name)
        });
        match like {
            Some(r) => r.0.push(&l.name),
            None => rows.push((vec![&l.name], arms)),
        }
    }
    let widths: Vec<Mm> = (0..columns.len())
        .map(|k| {
            let all = rows.iter().filter_map(|r| r.1[k].as_ref());
            let words = all.flat_map(|a| &a.rooms).map(|t| wide(t));
            BEFORE + ARM + words.fold(20.0, Mm::max)
        })
        .collect();
    let highs: Vec<Mm> = (rows.iter())
        .map(|r| {
            let most =
                r.1.iter()
                    .flatten()
                    .map(|a| a.rooms.len())
                    .max()
                    .unwrap_or(0);
            STOREY.max(OVER + LINE * most as f64)
        })
        .collect();
    let notes = notes(p, g);
    let need = LINE * 1.4 * (notes.len() + 1) as f64 + 20.0;
    // the least paper that holds all shafts and levels, else the largest and more sheets
    let papers = Paper::ALL
        .into_iter()
        .filter(|x| x.size.0 <= largest.size.0);
    let papers: Vec<Paper> = papers.collect();
    let all_wide = LEFT + widths.iter().map(|v| v + GAP).sum::<Mm>();
    let all_high = highs.iter().sum::<Mm>() + need;
    let fits = |x: &&Paper| all_wide <= x.room().0 && all_high <= x.room().1;
    let Some(paper) = papers.iter().find(fits).or(papers.last()) else {
        return Vec::new();
    };
    let of = |limit: Mm, first: Mm, sizes: &[Mm]| {
        let (mut out, mut sum): (Vec<Vec<usize>>, Mm) = (vec![Vec::new()], first);
        for (i, v) in sizes.iter().enumerate() {
            if sum + v > limit && out.last().is_some_and(|o| !o.is_empty()) {
                out.push(Vec::new());
                sum = first;
            }
            sum += v;
            if let Some(o) = out.last_mut() {
                o.push(i);
            }
        }
        out
    };
    let gaps: Vec<Mm> = widths.iter().map(|v| v + GAP).collect();
    let across = of(paper.room().0, LEFT, &gaps);
    let over = of(paper.room().1, need, &highs);
    let of = |supply: bool| w.stacks.iter().any(|s| s.supply == supply);
    let title = match (of(false), of(true)) {
        (_, false) => "{0} riser diagram: extract air",
        (false, _) => "{0} riser diagram: supply air",
        _ => "{0} riser diagram: extract and supply air",
    };
    let title = say::say(&p.language, title, &[&p.name]);
    let mut out = Vec::new();
    for some in &across {
        for levels in &over {
            let mut d = Drawing {
                title: title.clone(),
                language: p.language.clone(),
                paper: *paper,
                free: true,
                ..Drawing::default()
            };
            let mut pen = Pen {
                p,
                w: &w,
                d: &mut d,
            };
            let floors = pen.floors(&rows, levels, &highs, some.iter().map(|k| gaps[*k]).sum());
            let mut x = LEFT;
            for k in some {
                let on = levels.iter().zip(&floors);
                let on = on.map(|(l, y)| (*y, highs[*l], &rows[*l].0, rows[*l].1[*k].as_ref()));
                let last = levels.last() == Some(&(rows.len() - 1));
                pen.shaft(&columns[*k], x + BEFORE, &on.collect::<Vec<_>>(), last);
                x += gaps[*k];
            }
            for (k, n) in notes.iter().enumerate() {
                pen.text("A-ANNO", 0.0, -LINE * 1.4 * (k + 1) as f64 - 4.0, n);
            }
            let (x0, y0, x1, y1) = d.bounds();
            let room = paper.room();
            if (x1 - x0) / N <= room.0 && (y1 - y0) / N <= room.1 {
                d.paper.scale = Some(N);
            }
            let name = match out.len() {
                0 => "air".to_string(),
                n => format!("air-{}", n + 1),
            };
            out.push((name, d));
        }
    }
    out
}

/// Metres by size, and what the numbers mean.
fn notes(p: &Project, g: &Geometry) -> Vec<String> {
    let parts = bimowl_air::parts(p, g);
    let of = |supply: bool| parts.iter().filter(move |x| x.supply == supply);
    let mut out = Vec::new();
    for (supply, word) in [(false, "extract air"), (true, "supply air")] {
        if of(supply).next().is_some() {
            let word = say::word(&p.language, word);
            out.push(format!("{word}: {}", metres(p, of(supply))));
        }
    }
    let scale = "Not to scale. Levels that are alike are drawn once; the sums count each of them.";
    out.push(say::word(&p.language, scale).to_string());
    out
}

/// `21.4 m D100; 6.0 m D125`
fn metres<'a>(p: &Project, parts: impl Iterator<Item = &'a bimowl_air::Part>) -> String {
    let mut sums: Vec<(Mm, Mm)> = Vec::new();
    for x in parts {
        match sums.iter_mut().find(|s| s.0 == x.diameter) {
            Some(s) => s.1 += x.length,
            None => sums.push((x.diameter, x.length)),
        }
    }
    sums.sort_by(|a, b| a.0.total_cmp(&b.0));
    let l = &p.language;
    let all = sums.iter().map(|(d, long)| {
        let m = say::decimal(l, format!("{:.1}", long / 1000.0));
        format!("{m} m D{d:.0}")
    });
    all.collect::<Vec<String>>().join("; ")
}

struct Pen<'a> {
    p: &'a Project,
    w: &'a Ways,
    d: &'a mut Drawing,
}

type On<'a> = (Mm, Mm, &'a Vec<&'a str>, Option<&'a Arm>);

impl Pen<'_> {
    fn line(&mut self, layer: &'static str, a: (Mm, Mm), b: (Mm, Mm)) {
        self.d.push(layer, None, Shape::Line(at(a), at(b)));
    }

    /// A text that begins at `x`.
    fn text(&mut self, layer: &'static str, x: Mm, y: Mm, t: &str) {
        let s = Shape::Text(at((from(x, t), y)), 100.0 * TALL, t.to_string());
        self.d.push(layer, None, s);
    }

    /// The floors with their names; how high each is on the sheet.
    fn floors(
        &mut self,
        rows: &[(Vec<&str>, Vec<Option<Arm>>)],
        levels: &[usize],
        highs: &[Mm],
        wide: Mm,
    ) -> Vec<Mm> {
        let (p, mut y, mut out) = (self.p, 0.0, Vec::new());
        for l in levels {
            let names = &rows[*l].0;
            self.line("A-LEVEL", (0.0, y), (LEFT + wide - GAP, y));
            let z = p.level(names[0]).map_or(0.0, |l| l.elevation);
            self.text("A-LEVEL", 0.0, y + 2.0 + LINE, &p.level_ranges(names));
            self.text("A-LEVEL", 0.0, y + 2.0, &say::height(&p.language, z));
            out.push(y);
            y += highs[*l];
        }
        out
    }

    /// What goes up at `x`, and to its right what each level brings.
    fn shaft(&mut self, c: &Column, x: Mm, on: &[On], last: bool) {
        let (p, w) = (self.p, self.w);
        let air = match c.stack.supply {
            true => pipes::SUPPLY,
            false => pipes::EXTRACT,
        };
        // where the duct of a level comes in
        let joins = |o: &On| o.0 + o.1 - 4.0;
        let first = on.iter().position(|o| c.up(o.2[0]).is_some());
        let Some(first) = first else {
            return;
        };
        let begins = on[first].3.map_or(on[first].0, |_| joins(&on[first]));
        self.text(
            "A-ANNO",
            x - BEFORE + 2.0,
            on[first].0 + 1.8,
            &p.shafts[c.stack.shaft].name,
        );
        let mut top = begins;
        for (i, o) in on.iter().enumerate().skip(first) {
            if let Some(arm) = o.3 {
                let y = joins(o);
                self.line(air, (x, y), (x + ARM - 2.0, y));
                self.text(air, x + 1.5, y + 1.6, &arm.size);
                for (k, r) in arm.rooms.iter().enumerate() {
                    let y = y - LINE * k as f64;
                    let q = |a: Mm, b: Mm| at((x + ARM - 2.0 + a * HALF, y + b * HALF));
                    let ring = [q(0.0, -1.0), q(2.0, -1.0), q(2.0, 1.0), q(0.0, 1.0)];
                    self.d.push(air, None, Shape::Polygon(ring.to_vec()));
                    self.text("A-ANNO", x + ARM + 1.5, y, r);
                }
                // the others come to the same duct
                let low = y - LINE * arm.rooms.len().saturating_sub(1) as f64;
                if low < y {
                    self.line(air, (x + ARM - 2.0, y), (x + ARM - 2.0, low));
                }
            }
            let Some(v) = c.up(o.2[o.2.len() - 1]) else {
                continue;
            };
            // to where the next level comes in, or over the roof
            let end = on.get(i + 1).map_or(o.0 + o.1 + 4.0, |n| n.0 + n.1 - 4.0);
            let up = o.3.map_or(o.0, |_| joins(o));
            self.line(air, (x, up.max(top)), (x, end));
            top = end;
            // over a level that brings nothing more it says the same
            if o.3.is_none() && i > first {
                continue;
            }
            let mid = o.0 + o.1 - 1.5 - LINE;
            for (k, t) in [flow(p, v), size(w, v)].iter().enumerate() {
                self.text(air, x - 1.0 - wide(t), mid + LINE * k as f64, t);
            }
        }
        if last && c.stack.unit.is_none() {
            // out over the roof, or in from there
            let (tip, tail) = match c.stack.supply {
                true => (top, top + 2.0),
                false => (top + 2.0, top),
            };
            for side in [-1.5, 1.5] {
                self.line(air, (x, tip), (x + side, tail));
            }
        }
    }
}
