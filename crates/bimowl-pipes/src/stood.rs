// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Pipes that stand before works: those to a piece that stays keep their way, size and fall, and new
//! ones join them.

use crate::{Leg, Medium, Net, OnLevel};
use bimowl_core::model::{Mm, Point2, Project, Works};
use bimowl_geom::Geometry;

/// The nets of the building as it stands, for the state after works; none else.
pub(crate) fn before(p: &Project, f: impl Fn(&Project, &Geometry) -> Vec<Net>) -> Vec<Net> {
    match p.works.as_deref() {
        Some(Works::Before(b)) => f(b, &bimowl_geom::build(b)),
        _ => Vec::new(),
    }
}

fn near(a: Point2, b: Point2) -> bool {
    (a.x - b.x).abs() + (a.y - b.y).abs() < 2.0
}

impl OnLevel {
    pub(crate) fn legs(&self) -> impl Iterator<Item = &Leg> {
        self.branches.iter().flat_map(|b| &b.legs)
    }
}

/// What stands on a level from the same place, to most of the same ends.
pub(crate) fn here(
    stood: &[Net],
    medium: Medium,
    level: &str,
    root: Point2,
    to: &[(usize, Point2, f64)],
) -> Option<OnLevel> {
    let nets = stood.iter().filter(|n| n.medium == medium);
    let on = nets.flat_map(|n| &n.levels).filter(|l| l.level == level);
    let on = on.filter(|l| l.legs().next().is_some_and(|x| near(x.a, root)));
    let same = |l: &OnLevel| {
        let ends = l.branches.iter().filter_map(|b| b.legs.last());
        ends.filter(|x| to.iter().any(|t| near(x.b, t.1))).count()
    };
    let most = on.map(|l| (same(l), l)).filter(|x| x.0 > 0);
    let most = most.reduce(|a, b| if b.0 > a.0 { b } else { a });
    most.map(|x| x.1.clone())
}

/// Risers that stand in the same place give theirs to a net.
pub(crate) fn risers(n: &mut Net, stood: &[Net]) {
    let old = stood.iter().filter(|o| o.medium == n.medium);
    let old: Vec<_> = old.flat_map(|o| &o.risers).collect();
    for r in &mut n.risers {
        let same = old.iter().find(|o| o.from == r.from && near(o.at, r.at));
        r.has = same.map(|o| o.size(n.medium));
    }
}

impl Net {
    /// Pipes that stand and are too thin for what joins them, by the size they have and the one they
    /// get, in metres.
    pub fn thin(&self) -> Vec<(usize, usize, f64)> {
        let mut out: Vec<(usize, usize, f64)> = Vec::new();
        let legs = self.levels.iter().flat_map(OnLevel::legs);
        let legs = legs.map(|l| (l.has, l.size(self.medium), l.length()));
        let risers = self.risers.iter();
        let risers = risers.map(|r| (r.has, r.size(self.medium), r.height));
        for (has, k, mm) in legs.chain(risers) {
            let Some(has) = has.filter(|h| *h < k) else {
                continue;
            };
            let m: Mm = mm * self.medium.pipes() / 1000.0;
            match out.iter_mut().find(|x| (x.0, x.1) == (has, k)) {
                Some(x) => x.2 += m,
                None => out.push((has, k, m)),
            }
        }
        out
    }
}
