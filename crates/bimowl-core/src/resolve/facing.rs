// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Doors, windows and openings in a wall of several parts by the side they face:
//! `door D90 in drum facing south`, where `drum` is a circle, a loop or a chain of walls.

use super::elements::{Body, Draft, Target, numbered};
use crate::lang::ast::Name;
use crate::model::{Anchor, Compass, ElementData, GridRef, Mm, Point2, Project, Track, WallPath};

/// A stretch of a wall: which draft, where it starts and how long it is.
type Stretch = (usize, Mm, Mm);
/// Most that a straight side may look past the direction asked for: cosine of 22.5 degrees.
const NEAR: f64 = 0.923_879_532_511_286_7;
/// Sine of 22.5 degrees.
const LITTLE: f64 = 0.382_683_432_365_089_8;

/// The walls called `name` or `name.1`, `name.2`, … on a level.
fn parts<'a>(
    grid: &Project,
    drafts: &'a [Draft],
    level: usize,
    name: &str,
) -> Vec<(usize, &'a str, Track)> {
    let own = |d: &Draft| {
        let rest = d.name.strip_prefix(name);
        rest.is_some_and(|r| {
            let part = r.strip_prefix('.');
            r.is_empty() || part.is_some_and(|k| k.bytes().all(|b| b.is_ascii_digit()))
        })
    };
    (numbered(drafts, level).filter(|(_, d)| own(d)))
        .filter_map(|(i, d)| match &d.body {
            Body::Ready(ElementData::Wall(w)) => {
                Some((i, d.name.as_str(), grid.wall_track(&w.path)?))
            }
            _ => None,
        })
        .collect()
}

/// The direction out of a part at its middle: from the centre of an arc, away from the middle of all others.
fn out(track: &Track, mid: Point2) -> Point2 {
    let (at, way) = track.at(track.length() / 2.0, 0.0);
    let from = track.arc.map_or(mid, |a| a.center());
    let right = Point2::new(way.y, -way.x);
    let k = (at.x - from.x) * right.x + (at.y - from.y) * right.y;
    if k < 0.0 {
        Point2::new(-right.x, -right.y)
    } else {
        right
    }
}

fn middle(all: &[(usize, &str, Track)]) -> Point2 {
    let n = (all.len() * 2).max(1) as f64;
    let sum = |f: fn(Point2) -> f64| all.iter().map(|p| f(p.2.a) + f(p.2.b)).sum::<f64>() / n;
    Point2::new(sum(|p| p.x), sum(|p| p.y))
}

/// Where a wall of that name faces that way; what is wrong if it does not, with a hint.
pub(super) fn find(
    grid: &Project,
    drafts: &[Draft],
    level: usize,
    (name, to): (&Name, Compass),
    on: &str,
) -> Result<Stretch, (String, String)> {
    let all = parts(grid, drafts, level, &name.text);
    let mid = middle(&all);
    let d = to.dir();
    let mut found: Vec<(&str, Stretch)> = Vec::new();
    for (i, called, track) in &all {
        let len = track.length();
        let ways = [Some(d), (all.len() == 1).then(|| Point2::new(-d.x, -d.y))];
        for d in ways.into_iter().flatten() {
            let at = match track.arc {
                Some(arc) => {
                    let (o, r) = (arc.center(), arc.radius());
                    let p = Point2::new(o.x + d.x * r, o.y + d.y * r);
                    // in front of the chord, and so on the arc
                    let on = Track::line(arc.a, arc.b).local(p).1 * arc.rise() < 0.0;
                    on.then(|| track.local(p).0)
                        .filter(|u| *u > 1.0 && *u < len - 1.0)
                }
                None => {
                    let n = out(track, mid);
                    (n.x * d.x + n.y * d.y > NEAR - 1e-9).then_some(len / 2.0)
                }
            };
            if let Some(at) = at {
                let half = at.min(len - at);
                found.push((called, (*i, at - half, 2.0 * half)));
                break;
            }
        }
    }
    match found[..] {
        [(_, one)] => Ok(one),
        [] if all.is_empty() => Err((
            format!("no wall \"{}\" on {on}", name.text),
            "name a wall of the same level".into(),
        )),
        [] => Err((
            format!("no part of \"{}\" faces {to} on {on}", name.text),
            format!("its parts: {}", told(&all)),
        )),
        _ => {
            let names: Vec<&str> = found.iter().map(|f| f.0).collect();
            Err((
                format!("{} face {to} on {on}", names.join(" and ")),
                format!("name one: in {}", names[0]),
            ))
        }
    }
}

/// `drum.1 (ne), drum.2 (nw)`: parts and where they face.
fn told(all: &[(usize, &str, Track)]) -> String {
    let mid = middle(all);
    let side = |t: &Track| {
        let n = out(t, mid);
        let dot = |c: &Compass| c.dir().x * n.x + c.dir().y * n.y;
        let all = Compass::NAMES.iter().filter_map(|w| Compass::parse(w));
        all.max_by(|a, b| dot(a).total_cmp(&dot(b)))
    };
    let one = |p: &(usize, &str, Track)| match side(&p.2) {
        Some(c) => format!("{} ({c})", p.1),
        None => p.1.to_string(),
    };
    let first: Vec<String> = all.iter().take(8).map(one).collect();
    let more = if all.len() > 8 { ", …" } else { "" };
    format!("{}{more}", first.join(", "))
}

/// What to say of a wall that is only there in parts.
pub(super) fn in_parts(
    grid: &Project,
    drafts: &[Draft],
    level: usize,
    name: &str,
    on: &str,
) -> Option<(String, String)> {
    let all = parts(grid, drafts, level, name);
    (!all.is_empty()).then(|| {
        (
            format!("\"{name}\" is in parts on {on}: {}", told(&all)),
            format!("in {name} facing {}, or in {}", side_of(&all), all[0].1),
        )
    })
}

fn side_of(all: &[(usize, &str, Track)]) -> &'static str {
    match all.iter().all(|p| p.2.arc.is_some()) {
        true => "south (n, ne, e, …)",
        false => "south",
    }
}

/// A circle is four walls that meet east, north, west and south. Where something faces one of these, they meet
/// an eighth of a right angle and a bit further round, so that all eight directions are clear of a joint.
pub(super) fn turn(grid: &Project, drafts: &mut [Draft]) {
    let mut asked: Vec<(usize, String)> = Vec::new();
    for d in drafts.iter() {
        if let Body::Hosted {
            target: Target::Facing(n, _),
            ..
        } = &d.body
        {
            let one = (d.level, n.text.clone());
            if !asked.contains(&one) {
                asked.push(one);
            }
        }
    }
    for (level, name) in asked {
        let all: Vec<usize> = parts(grid, drafts, level, &name)
            .iter()
            .map(|p| p.0)
            .collect();
        let Some((grid, o, r)) = circle(drafts, &all) else {
            continue;
        };
        let (x, y) = (r * NEAR, r * LITTLE);
        let at = [(x, y), (-y, x), (-x, -y), (y, -x), (x, y)];
        let at = at.map(|(x, y)| Anchor::at(grid.clone()).offset(o.0 + x, o.1 + y));
        for (k, i) in all.into_iter().enumerate() {
            if let Body::Ready(ElementData::Wall(w)) = &mut drafts[i].body
                && let WallPath::Arc { start, end, .. } = &mut w.path
            {
                (*start, *end) = (at[k].clone(), at[k + 1].clone());
            }
        }
    }
}

/// The point and the radius if these are the quarters of a `circle`.
fn circle(drafts: &[Draft], all: &[usize]) -> Option<(GridRef, (Mm, Mm), Mm)> {
    let ends = |i: &usize| match &drafts[*i].body {
        Body::Ready(ElementData::Wall(w)) => match &w.path {
            WallPath::Arc { start, end, .. } => Some((start, end)),
            _ => None,
        },
        _ => None,
    };
    let q: Vec<(&Anchor, &Anchor)> = all.iter().map(ends).collect::<Option<_>>()?;
    let [a, b, c, d] = q[..] else {
        return None;
    };
    let same = |p: &Anchor, q: &Anchor| {
        p.grid == q.grid && (p.dx - q.dx).abs() < 1e-6 && (p.dy - q.dy).abs() < 1e-6
    };
    let round = same(a.1, b.0) && same(b.1, c.0) && same(c.1, d.0) && same(d.1, a.0);
    let r = (a.0.dx - c.0.dx) / 2.0;
    let flat = (a.0.dy - c.0.dy).abs() < 1e-6 && (b.0.dx - d.0.dx).abs() < 1e-6;
    let even = (b.0.dy - d.0.dy - 2.0 * r).abs() < 1e-6;
    (round && flat && even && a.0.grid == c.0.grid && r > 0.0)
        .then(|| (a.0.grid.clone(), (a.0.dx - r, a.0.dy), r))
}

#[cfg(test)]
mod tests {
    use crate::resolve::{MemLoader, load_sources};

    fn load(more: &str) -> (Vec<String>, Vec<String>) {
        let text = format!(
            "building \"T\"\ngrid x A B C at 0 6000 12000\ngrid y 1 2 3 at 0 6000 12000\nlevel L00 at 0\n\
             level L01 at 3000\ntype wall W thickness 200 material concrete\ntype door D size 900x2100\n\
             override L00\n  wall W circle B/2 radius 4000 as drum\n  \
             wall W from A/1 arc 2000 to C/1 as front\n{more}"
        );
        let all = load_sources("m", &MemLoader([("m".to_string(), text)].into()));
        let p = all.project.unwrap_or_default();
        let doors = p.elements.iter().filter_map(|e| match &e.data {
            crate::model::ElementData::Door(d) => Some(format!("{} {:.0}", d.wall, d.at)),
            _ => None,
        });
        (
            doors.collect(),
            (all.diags.iter())
                .filter(|d| d.code != "W0101")
                .map(|d| d.message.clone())
                .collect(),
        )
    }

    #[test]
    fn all_eight_sides_of_a_circle_are_clear_of_its_joints() {
        for (k, side) in ["ne", "n", "nw", "w", "sw", "s", "se", "e"]
            .iter()
            .enumerate()
        {
            let (doors, said) = load(&format!("  door D in drum facing {side}\n"));
            assert!(said.is_empty(), "{side}: {said:?}");
            // a quarter is 6283 long and begins 22.5 degrees round: sides are at 1571 and 4712
            let (part, at) = [
                (1, 1),
                (1, 3),
                (2, 1),
                (2, 3),
                (3, 1),
                (3, 3),
                (4, 1),
                (4, 3),
            ][k];
            let from = f64::from(at) * 1570.796 - 450.0;
            assert_eq!(doors, [format!("drum.{part} {from:.0}")], "{side}");
        }
    }

    #[test]
    fn a_curve_is_met_where_it_looks_that_way() {
        let (doors, said) = load("  door D in front facing s\n");
        assert_eq!((doors, said), (vec!["front 5985".to_string()], vec![]));
        let (_, said) = load("  door D in front facing w\n");
        assert_eq!(said, ["no part of \"front\" faces w on L00"]);
    }
}
