// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What of the built area counts for the floor ratio, by the `rule ratio not …` lines of a model.
//!
//! Each part of a level goes to one line: one for cellars before one for all levels, in the order they
//! are written. What a line may not leave out, and what all lines without `apart` leave out over the share of the
//! line for all, counts. That share is of what counts before it, which is on the safe side of a share of what a plan allows.

use crate::{Level, areas};
use bimowl_core::model::{Most, Project, Uncounted};
use bimowl_geom::Geometry;
use bimowl_geom::plot::{Built, built};
use bimowl_homes::{Home, Size, homes, measure};

/// What one line leaves out, in m².
#[derive(Debug, Clone, PartialEq)]
pub struct Left {
    /// Its place in `Project::ratio`.
    pub line: usize,
    pub out: f64,
    /// What there is of it; more than `out` where the line has a most.
    pub of: f64,
}

/// m².
#[derive(Debug, Clone, PartialEq)]
pub struct Counted {
    pub built: f64,
    pub left: Vec<Left>,
    /// Left out by lines that are held together, and how much of that may be; `None`: no such line.
    pub held: f64,
    pub most: Option<f64>,
    pub counts: f64,
}

impl Counted {
    /// What counts because too much would be left out.
    pub fn over(&self) -> f64 {
        self.most.map_or(0.0, |m| (self.held - m).max(0.0))
    }
}

/// `None` where no line says what does not count.
pub fn counted(p: &Project, levels: &[Level], homes: &[(Home, Size)]) -> Option<Counted> {
    if p.ratio.is_empty() {
        return None;
    }
    let line = |what: &str, buried: bool| {
        let takes = |r: &&Uncounted| r.what.iter().any(|w| w == what);
        let find = |below: bool| {
            let mut all = p.ratio.iter();
            all.position(|r| r.below == below && takes(&r))
        };
        find(true).filter(|_| buried).or_else(|| find(false))
    };
    let mut left: Vec<Left> = Vec::new();
    let mut put = |k: usize, of: f64, out: f64| match left.iter_mut().find(|x| x.line == k) {
        Some(x) => (x.of, x.out) = (x.of + of, x.out + out),
        None => left.push(Left { line: k, of, out }),
    };
    for l in levels {
        for x in &l.parts {
            if let Some(k) = line(&x.usage, l.buried).or_else(|| line(x.what.word(), l.buried)) {
                put(k, x.gross, x.gross);
            }
        }
    }
    // balconies are measured by the home; what a wall or a column takes of them is in no level
    let open: f64 = levels.iter().map(|l| l.open).sum();
    let theirs: f64 = homes.iter().map(|h| h.1.open).sum();
    let scale = if theirs > open { open / theirs } else { 1.0 };
    if let Some(k) = line("balcony", false) {
        for (_, s) in homes {
            let of = s.open * scale;
            let most = match p.ratio[k].most {
                Some(Most::Share(v)) => s.net * v / 100.0,
                _ => f64::MAX,
            };
            put(k, of, of.min(most));
        }
        // of no home: a share of nothing is nothing
        let rest = (open - theirs * scale).max(0.0);
        let share = matches!(p.ratio[k].most, Some(Most::Share(_)));
        put(k, rest, if share { 0.0 } else { rest });
    }
    for x in &mut left {
        if let Some(Most::Area(a)) = p.ratio[x.line].most {
            x.out = x.out.min(a);
        }
    }
    left.retain(|x| x.of > 0.005);
    left.sort_by_key(|x| x.line);
    let built: f64 = levels.iter().map(Level::built).sum();
    let sum = |apart: bool| -> f64 {
        let v = left.iter().filter(|x| p.ratio[x.line].apart == apart);
        v.map(|x| x.out).fold(0.0, |a, b| a + b)
    };
    let (held, apart) = (sum(false), sum(true));
    let share = p.ratio.iter().find(|r| r.what.is_empty());
    let most = share.and_then(|r| match r.most {
        Some(Most::Share(v)) => Some((built - held - apart).max(0.0) * v / 100.0),
        _ => None,
    });
    let mut c = Counted {
        built,
        left,
        held,
        most,
        counts: 0.0,
    };
    c.counts = built - apart - held + c.over();
    Some(c)
}

/// What the building takes of its plot; its floor ratio is that of the lines of the model, if it has any.
pub fn plot(p: &Project, g: &Geometry) -> Option<Built> {
    let mut b = built(p, g)?;
    if !p.ratio.is_empty() {
        let homes = homes(p, g);
        let sizes = measure(p, g, &homes);
        let levels = areas(p, g, &homes);
        let homes: Vec<(Home, Size)> = homes.into_iter().zip(sizes).collect();
        b.counts = counted(p, &levels, &homes).map(|c| c.counts);
    }
    Some(b)
}
