// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `cars --grid 28`: the grids a building over a car park may have. Each is drawn as a bare floor of columns with an
//! empty core and laid out as by `--lay`, ramp and all; what holds the bays is told, the smallest first.

use crate::hints::Lines;
use crate::{flag, lay};
use bimowl_core::model::Mm;
use std::process::ExitCode;

/// Three cars between two columns; shorter spans hold far fewer on the same floor (5600: a bay in 75 m2 and more).
const THREE: Mm = 7500.0;
/// Less floor than this for a bay has never held it (m2, the ramp and the core aside).
const BAY: f64 = 29.0;
const REST: f64 = 200.0;
/// A straight ramp with the room before its ends wants so long a side.
const LONG: Mm = 39_000.0;
/// So many grids are laid out, and so many told.
const TRIED: usize = 5;
const TOLD: usize = 2;

/// Of the models that are drawn; nothing is written.
const FILE: &str = "cars-grid.bimowl";

pub struct Wish {
    pub bays: usize,
    /// Of the floor at most, x and y.
    pub within: Option<(Mm, Mm)>,
    /// Side of the columns on the level of the cars.
    pub column: Mm,
    /// From that level to the next.
    pub high: Mm,
}

struct Grid {
    span: Mm,
    /// Axes along x and y.
    n: (usize, usize),
    /// The crossing the core begins at.
    core: (usize, usize),
}

impl Grid {
    fn size(&self) -> (Mm, Mm) {
        (
            self.span * (self.n.0 - 1) as Mm,
            self.span * (self.n.1 - 1) as Mm,
        )
    }

    fn area(&self) -> f64 {
        let (x, y) = self.size();
        x * y / 1e6
    }

    fn letter(i: usize) -> char {
        char::from(b'A' + i as u8)
    }

    /// The region between the columns of a bay.
    fn core(&self) -> String {
        let (x, y) = self.core;
        format!(
            "{}/{} .. {}/{}",
            Self::letter(x),
            y + 1,
            Self::letter(x + 1),
            y + 2
        )
    }

    fn lines(&self) -> String {
        format!(
            "grid x A..{} every {}\ngrid y 1..{} every {}\n",
            Self::letter(self.n.0 - 1),
            self.span,
            self.n.1,
            self.span
        )
    }

    fn model(&self, w: &Wish) -> String {
        let (x, y) = (Self::letter(self.n.0 - 1), self.n.1);
        let c = w.column;
        format!(
            "building \"Grid\"\n{}level B1 at -{}\nlevel L00 at 0\nsite ground 6000\n\
             type slab S30 thickness 300 material concrete\ntype wall W25 thickness 250 material concrete\n\
             type column C section {c}x{c} material concrete\nregion core within {} inset 400\n\
             override B1..L00\n  slab S30 within A/1 .. {x}/{y}\n  column C at */*\n  wall W25 loop core as core\n\
             override B1\n  wall W25 loop A/1 {x}/1 {x}/{y} A/{y} as round\n",
            self.lines(),
            w.high,
            self.core()
        )
    }
}

/// Grids whose floor may hold the bays, the smallest first.
fn grids(w: &Wish) -> Vec<Grid> {
    let span = ((THREE + w.column) / 50.0).ceil() * 50.0;
    let mut out = vec![];
    for nx in 4..=16 {
        for ny in 4..=16 {
            let core = ((nx - 2) / 2, (ny - 2) / 2);
            let g = Grid {
                span,
                n: (nx, ny),
                core,
            };
            let (x, y) = g.size();
            let fits = w.within.is_none_or(|(a, b)| x <= a && y <= b);
            let long = x.max(y);
            if fits
                && long >= LONG
                && long <= 2.2 * x.min(y)
                && g.area() >= BAY * w.bays as f64 + REST
            {
                out.push(g);
            }
        }
    }
    out.sort_by(|a, b| a.area().total_cmp(&b.area()).then(b.n.cmp(&a.n)));
    // one turned by a quarter is the same when there is no plot to fit
    if w.within.is_none() {
        out.retain(|g| g.n.0 >= g.n.1);
    }
    out
}

/// `--grid 28 [--within 50x40] [--column 600] [--high 3300]`.
pub fn asked(args: &[String]) -> ExitCode {
    let number = |f: &str, usual: Mm| match flag(args, f) {
        None => Some(usual),
        Some(t) => t.parse::<Mm>().ok().filter(|n| *n > 0.0),
    };
    let bays = flag(args, "--grid").and_then(|t| t.parse::<usize>().ok());
    let metres = |t: &str| -> Option<(Mm, Mm)> {
        let (a, b) = t.split_once('x')?;
        Some((
            a.parse::<Mm>().ok()? * 1000.0,
            b.parse::<Mm>().ok()? * 1000.0,
        ))
    };
    let within = flag(args, "--within").map(metres);
    let wish = (|| {
        Some(Wish {
            bays: bays.filter(|n| (1..=300).contains(n))?,
            within: match within {
                Some(w) => Some(w?),
                None => None,
            },
            column: number("--column", 600.0).filter(|c| (200.0..=1500.0).contains(c))?,
            high: number("--high", 3300.0).filter(|h| (2500.0..=6000.0).contains(h))?,
        })
    })();
    match wish {
        Some(w) => run(&w),
        None => {
            eprintln!(
                "bimowl cars: --grid takes how many bays, up to 300; --within metres\n  hint: bimowl cars --grid 28 --within 50x40 --column 600 --high 3300"
            );
            ExitCode::from(2)
        }
    }
}

pub fn run(w: &Wish) -> ExitCode {
    let all = grids(w);
    if all.is_empty() {
        println!(
            "cars: no grid with three cars between its columns holds {} bays and a ramp there",
            w.bays
        );
        println!(
            "  hint: about 35 m2 of floor for a bay and 200 for ramp and core, one side of 39 m or more for the ramp; or half of them on each of two levels"
        );
        return ExitCode::from(1);
    }
    let mut told = 0;
    let mut most = 0;
    for g in all.iter().take(TRIED) {
        if told == TOLD {
            break;
        }
        let Some((bays, hard)) = lay::most(&Lines::of(FILE, &g.model(w)), FILE, "B1") else {
            continue;
        };
        most = most.max(bays);
        if bays < w.bays {
            continue;
        }
        let (x, y) = g.size();
        println!(
            "cars: {bays} bays and a ramp on {:.1} x {:.1} m, {:.0} m2{}:",
            x / 1000.0,
            y / 1000.0,
            g.area(),
            if hard > 0 {
                format!(", into {hard} of them only backing up")
            } else {
                String::new()
            }
        );
        g.lines().lines().for_each(|l| println!("  {l}"));
        println!("  region core within {} inset 400", g.core());
        told += 1;
    }
    if told == 0 {
        println!(
            "cars: none of {} grids holds {} bays, the best {most}",
            all.len().min(TRIED),
            w.bays
        );
        return ExitCode::from(1);
    }
    println!(
        "columns of {:.0} there; draw floors, columns and the core, then `bimowl cars <model> --lay <level> --write`",
        w.column
    );
    ExitCode::SUCCESS
}
