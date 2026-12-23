// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Ducts, pipes and trays: how high they lie, and their bodies. A round run is a box here, as
//! wide and high as it is; its length and surface are those of the true shape.

use crate::poly::shared;
use crate::{Item, Prism, Profile};
use bimowl_core::model::{Hang, Kind, Mm, Point2, Project, Run, Track};

/// Less than this over each other (mm²) is touching.
const OVER: f64 = 5_000.0;

/// Centre lines of the pieces.
pub fn lines(p: &Project, r: &Run) -> Vec<Track> {
    r.pieces.iter().filter_map(|w| p.wall_track(w)).collect()
}

/// The plan of each piece. Where it turns, a piece goes on to the far side of the next, which
/// starts beside it: at a right angle they fill the corner and do not overlap.
pub fn plans(lines: &[Track], width: Mm) -> Vec<Vec<Point2>> {
    let half = width / 2.0;
    let turns = |a: &Track, b: &Track| {
        let (u, v) = (dir(a), dir(b));
        let joined = (a.b.x - b.a.x).hypot(a.b.y - b.a.y) < 1.0;
        joined && (u.x * v.y - u.y * v.x).abs() > 0.02
    };
    let mut out = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let before = i > 0 && turns(&lines[i - 1], l);
        let after = lines.get(i + 1).is_some_and(|n| turns(l, n));
        let from = if before { half } else { 0.0 };
        let to = l.length() + if after { half } else { 0.0 };
        if to - from > 1.0 {
            out.push(l.strip((-half, half), from, to).0);
        }
    }
    out
}

fn dir(t: &Track) -> Point2 {
    let l = t.length().max(1e-9);
    Point2::new((t.b.x - t.a.x) / l, (t.b.y - t.a.y) / l)
}

/// Underside or top of what the run keeps close to; `None` if there is nothing of it over its
/// way.
pub fn datum(
    p: &Project,
    items: &[Item],
    level: &str,
    r: &Run,
    plans: &[Vec<Point2>],
) -> Option<Mm> {
    let over = |s: &Prism| match &s.profile {
        Profile::Polygon { outer, .. } => plans.iter().any(|v| shared(v, outer) > OVER),
        Profile::Circle { .. } => false,
    };
    let on = |l: &str| {
        let l = l.to_string();
        let all = p.elements.iter().zip(items);
        all.filter(move |(e, _)| e.level == l).map(|(_, it)| it)
    };
    if r.hang == Hang::AboveCeiling {
        let rooms = on(level).filter(|it| it.kind == Kind::Space);
        let tops = rooms.flat_map(|it| &it.parts).flat_map(|c| &c.solids);
        return tops.filter(|s| over(s)).map(|s| s.z1).reduce(f64::max);
    }
    let above = &p.level_above(level)?.name;
    let hung = on(above)
        .filter(|it| it.kind == Kind::Slab || it.kind == Kind::Beam && r.hang == Hang::UnderBeams);
    let feet = hung.flat_map(|it| &it.solids).filter(|s| over(s));
    feet.map(|s| s.z0).reduce(f64::min)
}

/// The bodies of a run on `level`; without its datum it hangs from the next level.
pub(crate) fn solids(p: &Project, items: &[Item], level: &str, r: &Run, next: Mm) -> Vec<Prism> {
    let Some(t) = p.types.run.get(&(r.kind, r.run_type.clone())) else {
        return Vec::new();
    };
    let (width, height) = t.size();
    let plans = plans(&lines(p, r), width);
    let z0 = match (datum(p, items, level, r, &plans), r.hang) {
        (Some(z), Hang::AboveCeiling) => z + r.gap,
        (Some(z), _) => z - r.gap - height,
        (None, _) => next - r.gap - height,
    };
    let body = |v: Vec<Point2>| Prism {
        profile: Profile::poly(v),
        z0,
        z1: z0 + height,
    };
    plans.into_iter().map(body).collect()
}
