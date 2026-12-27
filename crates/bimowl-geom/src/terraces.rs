// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Paving higher or lower than the ground beside it: the walls that hold the earth, the guard on
//! them, and the earth that is moved. How thick and how deep such a wall must be is not said
//! here (D-009).

use crate::roof::clip;
use crate::site::{Body, PROUD, Piece, ends, outer};
use crate::{Prism, Profile};
use bimowl_core::model::{FALL, Look, Mm, Patch, Point2, Project};

/// A wall that holds earth stands this much out of it.
const HEAD: Mm = 100.0;
/// Its foot is this far under the lower side.
const FOOT: Mm = 800.0;
/// How thick a guard is drawn.
const GUARD: Mm = 40.0;

/// What paving with a height of its own needs.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Terrace {
    /// `paving.1` has the number 1.
    pub number: usize,
    /// Sides with a wall.
    pub sides: Vec<Look>,
    /// Walls: length in m, m³, and how high the earth is that they hold at most, in mm.
    pub length: f64,
    pub volume: f64,
    pub high: Mm,
    /// Length of the guard in m.
    pub guard: f64,
    /// Earth dug away and filled in, in m³: from the ground to the paving, with the walls.
    pub cut: f64,
    pub fill: f64,
}

/// Every paving with a wall or a `level`.
pub fn terraces(p: &Project) -> Vec<Terrace> {
    let paving = p.site.patches.iter().filter(|x| x.rim.is_none());
    let own = paving
        .enumerate()
        .filter(|(_, x)| x.wall.is_some() || x.level.is_some());
    own.filter_map(|(i, x)| terrace(p, x, i + 1)).collect()
}

fn terrace(p: &Project, x: &Patch, number: usize) -> Option<Terrace> {
    let (top, all) = (p.patch_top(x)?, outer(p, x)?);
    let over = |q: Point2| p.earth(q) - top;
    let mut t = Terrace {
        number,
        cut: under(&clip(&all, over), over) / 1e9,
        fill: under(&clip(&all, |q| -over(q)), |q| -over(q)) / 1e9,
        ..Terrace::default()
    };
    for s in walls(p, x) {
        t.sides.push(s.side);
        t.length += s.length / 1000.0;
        t.high = t.high.max(s.high);
        let bodies = s.pieces.iter().map(|b| match &b.solid.profile {
            Profile::Polygon { outer, .. } => under(outer, |q| b.top(q) - b.solid.z0),
            Profile::Circle { .. } => 0.0,
        });
        t.volume += bodies.sum::<f64>() / 1e9;
        t.guard += s.guard.iter().map(long).sum::<f64>() / 1000.0;
    }
    Some(t)
}

/// The volume over a convex outline under a plane of these heights.
fn under(ring: &[Point2], height: impl Fn(Point2) -> Mm) -> f64 {
    let mut sum = 0.0;
    for i in 1..ring.len().saturating_sub(1) {
        let (a, b, c) = (ring[0], ring[i], ring[i + 1]);
        let area = ((b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y)).abs() / 2.0;
        sum += area * (height(a) + height(b) + height(c)) / 3.0;
    }
    sum
}

/// The longer side of a guard in plan.
fn long(b: &Piece) -> Mm {
    let Profile::Polygon { outer, .. } = &b.solid.profile else {
        return 0.0;
    };
    let (x, y) = (
        ends(outer.iter().map(|q| q.x)),
        ends(outer.iter().map(|q| q.y)),
    );
    (x.1 - x.0).max(y.1 - y.0)
}

struct Side {
    side: Look,
    strip: Vec<Point2>,
    length: Mm,
    high: Mm,
    pieces: Vec<Piece>,
    guard: Vec<Piece>,
}

fn walls(p: &Project, x: &Patch) -> Vec<Side> {
    let (Some(w), Some((c, d)), Some(top)) = (x.wall, p.patch(x), p.patch_top(x)) else {
        return Vec::new();
    };
    let held: Vec<_> = p.beside(x).into_iter().filter(|b| b.steps()).collect();
    let has = |l: Look| held.iter().any(|b| b.side == l);
    // the ones along x go round the corners
    let (west, east) = (
        c.x - if has(Look::West) { w } else { 0.0 },
        d.x + if has(Look::East) { w } else { 0.0 },
    );
    let over = |q: Point2| p.earth(q) - top;
    let made = held.iter().map(|b| {
        // from, to, and the strip `off` the paving and `thick`
        let strip = |off: Mm, thick: Mm| {
            let (a, b) = match b.side {
                Look::South => (
                    Point2::new(west, c.y - off - thick),
                    Point2::new(east, c.y - off),
                ),
                Look::North => (
                    Point2::new(west, d.y + off),
                    Point2::new(east, d.y + off + thick),
                ),
                Look::West => (
                    Point2::new(c.x - off - thick, c.y),
                    Point2::new(c.x - off, d.y),
                ),
                Look::East => (
                    Point2::new(d.x + off, c.y),
                    Point2::new(d.x + off + thick, d.y),
                ),
            };
            crate::site::rect(a, b)
        };
        let own = strip(0.0, w);
        let along = |q: &Point2| if b.side.dir().x == 0.0 { q.x } else { q.y };
        let extent = ends(own.iter().map(along));
        let foot = ends(own.iter().map(|q| p.earth(*q))).0.min(top) - FOOT;
        // above the paving its head goes with the ground, below it is level
        let part = |ring: &[Point2], more: Mm, z0: Option<Mm>| {
            let parts = [(clip(ring, over), true), (clip(ring, |q| -over(q)), false)];
            let made = parts.into_iter().filter(|(v, _)| {
                let e = Profile::poly(v.clone());
                v.len() > 2 && e.area() > 100.0
            });
            let made = made.map(|(v, up)| {
                let (z1, lean) = match (up, p.lie()) {
                    (true, Some((at, k))) => (p.earth(at) + HEAD, Some((at, k))),
                    (true, None) => (p.earth(v[0]) + HEAD, None),
                    (false, _) => (top + PROUD, None),
                };
                let head = |q: &Point2| {
                    z1 + lean.map_or(0.0, |(at, k): (Point2, Point2)| {
                        k.x * (q.x - at.x) + k.y * (q.y - at.y)
                    })
                };
                let z0 = z0.unwrap_or_else(|| ends(v.iter().map(head)).0);
                Piece {
                    solid: Prism {
                        profile: Profile::poly(v),
                        z0,
                        z1: z1 + more,
                    },
                    lean,
                }
            });
            made.collect::<Vec<_>>()
        };
        let mut guard = Vec::new();
        if let Some(h) = x.guard {
            let line = strip((w - GUARD) / 2.0, GUARD);
            for far in [
                clip(&line, |q| over(q) - FALL),
                clip(&line, |q| -over(q) - FALL),
            ] {
                if far.len() > 2 {
                    guard.extend(part(&far, h, None));
                }
            }
        }
        Side {
            side: b.side,
            length: extent.1 - extent.0,
            strip: own.clone(),
            high: b.drop(),
            pieces: part(&own, 0.0, Some(foot)),
            guard,
        }
    });
    made.collect()
}

/// The walls and guards of a paving as bodies of the site, called `terrace.<number>.<side>`.
pub(crate) fn bodies(p: &Project, x: &Patch, number: usize) -> Vec<Body> {
    let mut out = Vec::new();
    for s in walls(p, x) {
        let name = format!("terrace.{number}.{}", s.side.name());
        let mut put = |name: String, look: &str, strip: &[Point2], pieces: Vec<Piece>| {
            let heads = pieces.iter().flat_map(|b| {
                let Profile::Polygon { outer, .. } = &b.solid.profile else {
                    return Vec::new();
                };
                outer.iter().map(|q| b.top(*q)).collect()
            });
            let (z0, z1) = (ends(pieces.iter().map(|b| b.solid.z0)).0, ends(heads).1);
            if !pieces.is_empty() {
                out.push(Body {
                    name,
                    look: look.to_string(),
                    solid: Prism {
                        profile: Profile::poly(strip.to_vec()),
                        z0,
                        z1,
                    },
                    pieces,
                });
            }
        };
        put(name.clone(), "concrete", &s.strip, s.pieces);
        put(format!("{name}.guard"), "glass", &s.strip, s.guard);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimowl_core::resolve::{MemLoader, load};

    /// Ground of 20 x 16 m that falls 4 m to the south, 0.25 m a metre, and is at 0 along the
    /// north axis of a building of 10 x 8 m.
    fn plot(lines: &str) -> (Project, Vec<String>) {
        let src = format!(
            "site ground 5000 north 3000 falls 4000 south\n{lines}\ngrid x A..B every 10000\n\
             grid y 1..2 every 8000\nlevel L at 0\n"
        );
        let l = MemLoader([("t.bimowl".to_string(), src)].into());
        let (p, d) = load("t.bimowl", &l);
        // the storey is empty
        let codes = d.iter().map(|d| d.code.to_string());
        let codes = codes.filter(|c| c != "W0101").collect();
        (p.unwrap_or_else(|| panic!("{d:?}")), codes)
    }

    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-6, "{a} is not {b}");
    }

    #[test]
    fn volumes_agree_with_a_count_by_hand() {
        // 4 x 2 m, walls of 0.5 m on three sides: 5 x 2.5 m filled up to -2 m, where the ground is at
        // the building; at its outer edge the ground is 0.625 m lower
        let (p, codes) = plot("site paving south size 4000x2000 level -2000 wall 500 guard 1000");
        assert!(codes.is_empty(), "{codes:?}");
        let t = &terraces(&p)[0];
        near(t.cut, 0.0);
        near(t.fill, 5.0 * 2.5 * 0.625 / 2.0);
        near(t.high, 500.0);
        // 5 m along the front, 2 m on each side, from 0.8 m under the lowest ground beside each
        near(t.length, 9.0);
        near(
            t.volume,
            5.0 * 0.5 * (0.625 + 0.8 + 0.02) + 2.0 * 2.0 * 0.5 * (0.5 + 0.8 + 0.02),
        );
        // 0.5 m is no fall
        near(t.guard, 0.0);
    }

    #[test]
    fn a_garden_is_dug_on_one_side_and_filled_on_the_other() {
        // its middle is where the ground has its height
        let garden = "site paving east gap 500 size 6000x3000 at 1000 level -1000";
        let (p, codes) = plot(&format!("{garden} wall 200 guard 1000"));
        assert!(codes.is_empty(), "{codes:?}");
        let t = &terraces(&p)[0];
        near(t.cut, 3.4 * 3.2 * 3.2 * 0.25 / 2.0);
        near(t.fill, t.cut);
        assert_eq!(t.sides.len(), 4);
        // the front and the back whole, and what is left of the sides beyond 0.6 m: 2.4 m from the middle
        near(t.guard, 2.0 * 3.4 + 4.0 * 0.6);
        // nothing holds the earth, or nobody
        assert_eq!(plot(garden).1, ["W0569"]);
        assert_eq!(plot(&format!("{garden} wall 200")).1, ["W0570"]);
    }
}
