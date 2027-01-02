// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Beams over columns that lean: what ends at the foot of such a column, a storey further up, ends over its head.

use super::elements::{Body, Draft, numbered};
use crate::math::Exact;
use crate::model::{Anchor, Column, ElementData, Mm, Point2, Project};

/// Two points of a plan that are one.
const SAME: Mm = 1.0;

/// The column of a draft, if it goes up to `level` from the one below.
fn up_to<'a>(levels: &[Mm], level: usize, d: &'a Draft) -> Option<&'a Column> {
    let Body::Ready(ElementData::Column(c)) = &d.body else {
        return None;
    };
    let whole = |h: Mm| (levels[d.level] + h - levels[level]).abs() < SAME;
    (d.level + 1 == level && c.height.is_none_or(whole)).then_some(c)
}

/// The head of a column: its foot and how far it leans.
fn head(c: &Column) -> Anchor {
    let at = c.at.clone();
    let (dx, dy) = (at.dx + c.lean.x, at.dy + c.lean.y);
    at.offset(dx, dy)
}

/// Moves the ends of beams from the feet of leaning columns to their heads.
pub(super) fn reach(grid: &Project, levels: &[Mm], drafts: &mut [Draft]) {
    let leans = |c: &Column| c.lean.x.hypotenuse(c.lean.y) > SAME;
    let any = |d: &Draft| matches!(&d.body, Body::Ready(ElementData::Column(c)) if leans(c));
    if !drafts.iter().any(any) {
        return;
    }
    let near = |a: Point2, b: Point2| (a.x - b.x).hypotenuse(a.y - b.y) < SAME;
    let moved: Vec<(usize, [Option<Anchor>; 2])> = (drafts.iter().enumerate())
        .filter_map(|(i, d)| {
            let Body::Ready(ElementData::Beam(b)) = &d.body else {
                return None;
            };
            let ends = [&b.start, &b.end].map(|end| {
                let q = grid.grid.resolve(end)?;
                let on: Vec<&Column> = numbered(drafts, d.level.checked_sub(1)?)
                    .filter_map(|(_, o)| up_to(levels, d.level, o))
                    .filter(|c| grid.grid.resolve(&c.at).is_some_and(|f| near(f, q)))
                    .collect();
                // two that part from one foot, or an upright one beside it: the point stays
                match on[..] {
                    [one] if leans(one) => Some(head(one)),
                    _ => None,
                }
            });
            ends.iter().any(Option::is_some).then_some((i, ends))
        })
        .collect();
    for (i, [start, end]) in moved {
        if let Body::Ready(ElementData::Beam(b)) = &mut drafts[i].body {
            b.start = start.unwrap_or_else(|| b.start.clone());
            b.end = end.unwrap_or_else(|| b.end.clone());
        }
    }
}

/// The head of the column called `name` on the level below: `beam B50 from front-b to front-c`.
pub(super) fn named(levels: &[Mm], drafts: &[Draft], level: usize, name: &str) -> Option<Anchor> {
    let mut all = drafts.iter().filter(|d| d.name == name && !d.removed);
    all.find_map(|d| up_to(levels, level, d)).map(head)
}
