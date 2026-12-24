// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Ducts, pipes and trays: how high they lie, and their bodies. A round run is a box here, as
//! wide and high as it is; its length and surface are those of the true shape, and `tubes` has it round.

use crate::poly::shared;
use crate::{Item, Prism, Profile, Tube};
use bimowl_core::math::Exact;
use bimowl_core::model::{Hang, Kind, Mm, Point2, Project, Run, Section, Track};

/// Less than this over each other (mm²) is touching.
const OVER: f64 = 5_000.0;

/// Centre lines of the pieces.
pub fn lines(p: &Project, r: &Run) -> Vec<Track> {
    r.pieces.iter().filter_map(|w| p.wall_track(w)).collect()
}

/// The plan of each piece. Where two that turn meet end to end, the first goes on to the far side
/// of the other, which starts beside it; one that meets another on its way starts beside it. At
/// right angles they fill the corner and do not overlap.
pub fn plans(lines: &[Track], width: Mm) -> Vec<Vec<Point2>> {
    let half = width / 2.0;
    // what to add to an end of piece `i`
    let end = |i: usize, at: Point2| {
        let u = dir(&lines[i]);
        let mut add: Mm = 0.0;
        for (k, l) in lines.iter().enumerate() {
            let v = dir(l);
            let (s, off) = l.local(at);
            let on = off.abs() < 1.0 && s > -1.0 && s < l.length() + 1.0;
            if k == i || !on || (u.x * v.y - u.y * v.x).abs() < 0.02 {
                continue;
            }
            let inside = s > 1.0 && s < l.length() - 1.0;
            if k < i || inside {
                return -half;
            }
            add = half;
        }
        add
    };
    let mut out = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let (from, to) = (-end(i, l.a), l.length() + end(i, l.b));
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

/// The round bodies of a run whose boxes are `solids`; none if it is not round.
pub(crate) fn tubes(p: &Project, r: &Run, solids: &[Prism]) -> Vec<Tube> {
    let section = p.types.run.get(&(r.kind, r.run_type.clone()));
    let (Some(Section::Circle { diameter }), Some(box_)) =
        (section.map(|t| t.section), solids.first())
    else {
        return Vec::new();
    };
    let lines = lines(p, r);
    if lines.iter().any(|l| l.arc.is_some()) {
        return Vec::new();
    }
    let near = |a: Point2, b: Point2| (a.x - b.x).hypotenuse(a.y - b.y) < 1.0;
    let mut out = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let d = dir(l);
        let mitres = [(l.a, Point2::new(-d.x, -d.y)), (l.b, d)].map(|(to, u)| {
            // where exactly one other piece goes on: both end in the plane between them
            let mut on = lines.iter().enumerate().filter_map(|(k, o)| {
                let v = dir(o);
                match () {
                    _ if k == i => None,
                    _ if near(o.a, to) => Some(v),
                    _ if near(o.b, to) => Some(Point2::new(-v.x, -v.y)),
                    _ => None,
                }
            });
            match (on.next(), on.next()) {
                (Some(v), None) => {
                    let along = 1.0 + u.x * v.x + u.y * v.y;
                    let left = u.x * v.y - u.y * v.x;
                    // a hairpin has no mitre
                    if along > 0.3 { -left / along } else { 0.0 }
                }
                _ => 0.0,
            }
        });
        let mut add = |from, to, mitre| {
            out.push(Tube {
                from,
                to,
                z: (box_.z0 + box_.z1) / 2.0,
                radius: diameter / 2.0,
                mitre,
            });
        };
        // a tube has one mitre: a piece with two is two of them
        match mitres {
            [0.0, m] => add(l.a, l.b, m),
            [m, 0.0] => add(l.b, l.a, m),
            [m, n] => {
                let mid = Point2::new((l.a.x + l.b.x) / 2.0, (l.a.y + l.b.y) / 2.0);
                add(mid, l.a, m);
                add(mid, l.b, n);
            }
        }
    }
    out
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
