// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Transfer beams: a column or bearing wall that starts on a beam. Its load goes to what holds
//! the beam on both sides of it, by the lever rule, each span as simply supported (D-080).

use crate::{BESIDE, Body, On, Path, TOUCH, Weight, at, body, len, sub};
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project};
use bimowl_geom::Geometry;
use std::collections::{BTreeMap, HashMap};

/// Beams on beams on beams: no deeper than this.
const DEEP: usize = 6;

/// A load that a beam takes at one point.
#[derive(Debug, Clone, PartialEq)]
pub struct OnBeam {
    pub beam: usize,
    /// Distance from the start of the beam (mm).
    pub x: Mm,
    /// The column or bearing wall it comes from.
    pub from: usize,
    pub load: Weight,
}

/// Beams with what holds them, to pass point loads on.
pub(crate) struct Beams<'a> {
    p: &'a Project,
    bodies: Vec<Option<Body<'a>>>,
    ends: HashMap<usize, &'a [Vec<On>; 2]>,
    posts: Vec<usize>,
}

/// Where a point load of 1 goes.
#[derive(Default)]
pub(crate) struct Way {
    /// Element and share; the shares add up to 1, or there are none.
    pub feet: Vec<(usize, f64)>,
    /// Beam, distance from its start and share.
    pub on: Vec<(usize, Mm, f64)>,
}

impl<'a> Beams<'a> {
    pub fn new(p: &'a Project, g: &'a Geometry, path: &'a Path) -> Self {
        Beams {
            p,
            bodies: p
                .elements
                .iter()
                .zip(&g.items)
                .enumerate()
                .map(|(i, (e, it))| body(i, e.kind(), &it.solids))
                .collect(),
            ends: path.beams.iter().map(|(i, on)| (*i, on)).collect(),
            posts: path
                .columns
                .iter()
                .chain(&path.walls)
                .map(|x| x.0)
                .collect(),
        }
    }

    fn line(&self, i: usize) -> Option<(Point2, Point2, Mm)> {
        let ElementData::Beam(b) = &self.p.elements[i].data else {
            return None;
        };
        let (s, e) = (self.p.grid.resolve(&b.start)?, self.p.grid.resolve(&b.end)?);
        Some((s, e, len(sub(e, s))))
    }

    /// What holds beam `i`, with the distance from its start.
    pub fn holds(&self, i: usize) -> Vec<(Mm, usize)> {
        let (Some((s, e, l)), Some(me)) = (self.line(i), &self.bodies[i]) else {
            return Vec::new();
        };
        let x = |q: Point2| {
            let (d, v) = (sub(e, s), sub(q, s));
            (d.x * v.x + d.y * v.y) / l.max(1e-9)
        };
        let mut out: Vec<(Mm, usize)> = Vec::new();
        let mut hold = |v: Mm, o: usize| {
            if !out.iter().any(|h| (h.0 - v).abs() < 2.0 * BESIDE) {
                out.push((v, o));
            }
        };
        for &o in &self.posts {
            let Some(b) = &self.bodies[o] else { continue };
            if b.z0 > me.z0 - TOUCH || b.z1 < me.z0 - TOUCH || !b.meets(me) {
                continue;
            }
            match b.kind {
                Kind::Column => {
                    let v = x(at(b.low, b.high, 0.5)).clamp(0.0, l);
                    if b.near(at(s, e, v / l), BESIDE) {
                        hold(v, o);
                    }
                }
                // along the beam it holds from its first to its last point there
                _ => {
                    let n = (l / 100.0).ceil().max(1.0) as usize;
                    let on = |k: &usize| b.near(at(s, e, *k as f64 / n as f64), 0.0);
                    let (a, c) = ((0..=n).find(on), (0..=n).rev().find(on));
                    if let Some((a, c)) = a.zip(c) {
                        let (a, c) = (a as f64 / n as f64 * l, c as f64 / n as f64 * l);
                        if c - a < 1000.0 {
                            hold((a + c) / 2.0, o);
                        } else {
                            hold(a, o);
                            hold(c, o);
                        }
                    }
                }
            }
        }
        for (k, v) in [(0, 0.0), (1, l)] {
            let here = self.ends.get(&i).into_iter().flat_map(|e| &e[k]);
            for on in here {
                if let On::Element(o) = on
                    && self.ends.contains_key(o)
                {
                    hold(v, *o);
                }
            }
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out
    }

    /// Follows a share of a load at `q` on beam `i` to columns and bearing walls.
    pub fn follow(&self, i: usize, q: Point2, share: f64, way: &mut Way) {
        self.step(i, q, share, way, 0);
    }

    fn step(&self, i: usize, q: Point2, share: f64, way: &mut Way, deep: usize) {
        let Some((s, e, l)) = self.line(i) else {
            return;
        };
        let holds = self.holds(i);
        if holds.is_empty() || deep > DEEP {
            return;
        }
        let d = sub(e, s);
        let v = sub(q, s);
        let x = ((d.x * v.x + d.y * v.y) / l.max(1e-9)).clamp(0.0, l);
        way.on.push((i, x, share));
        for (k, part) in levers(&holds, x) {
            let (at_x, o) = holds[k];
            if self.ends.contains_key(&o) {
                self.step(o, at(s, e, at_x / l), share * part, way, deep + 1);
            } else {
                way.feet.push((o, share * part));
            }
        }
    }

    /// Follows a load at `q` that stands on several beams, in equal shares.
    pub fn stand(&self, on: &[usize], q: Point2, share: f64, way: &mut Way) {
        for i in on {
            self.follow(*i, q, share / on.len() as f64, way);
        }
    }

    pub fn body(&self, i: usize) -> Option<&Body<'a>> {
        self.bodies[i].as_ref()
    }
}

/// Shares of the supports next to `x`; beyond the last one the next one inside pulls down.
fn levers(holds: &[(Mm, usize)], x: Mm) -> Vec<(usize, f64)> {
    if holds.len() < 2 {
        return vec![(0, 1.0)];
    }
    let k = holds
        .iter()
        .position(|h| h.0 >= x)
        .unwrap_or(holds.len() - 1)
        .max(1);
    let (a, b) = (holds[k - 1].0, holds[k].0);
    let t = (x - a) / (b - a);
    [(k - 1, 1.0 - t), (k, t)]
        .into_iter()
        .filter(|s| s.1.abs() > 1e-9)
        .collect()
}

/// The largest bending moment in kNm that the loads of `on_beams` make in each beam.
pub(crate) fn moments(beams: &Beams, on_beams: &[OnBeam]) -> BTreeMap<usize, f64> {
    let mut by: BTreeMap<usize, Vec<(Mm, f64)>> = BTreeMap::new();
    for o in on_beams {
        by.entry(o.beam).or_default().push((o.x, o.load.sum()));
    }
    by.into_iter()
        .map(|(i, loads)| {
            let holds: Vec<Mm> = beams.holds(i).iter().map(|h| h.0).collect();
            let (Some(&first), Some(&last)) = (holds.first(), holds.last()) else {
                return (i, 0.0);
            };
            // kN and mm
            let out = |far: &dyn Fn(Mm) -> Mm| -> f64 {
                loads.iter().map(|(x, f)| f * far(*x).max(0.0)).sum()
            };
            let mut most = f64::max(out(&|x| first - x), out(&|x| x - last));
            for w in holds.windows(2) {
                let l = w[1] - w[0];
                let here: Vec<(Mm, f64)> = loads
                    .iter()
                    .filter(|(x, _)| *x > w[0] && *x < w[1])
                    .map(|(x, f)| (x - w[0], *f))
                    .collect();
                for (x, _) in &here {
                    let m: f64 = here
                        .iter()
                        .map(|(a, f)| f * a.min(*x) * (l - a.max(*x)) / l)
                        .sum();
                    most = most.max(m);
                }
            }
            (i, most / 1000.0)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lever_rule() {
        let holds = [(0.0, 7), (6000.0, 8), (12000.0, 9)];
        assert_eq!(levers(&holds, 1500.0), [(0, 0.75), (1, 0.25)]);
        assert_eq!(levers(&holds, 6000.0), [(1, 1.0)]);
        // 1.5 m beyond the last one
        assert_eq!(levers(&holds, 13500.0), [(1, -0.25), (2, 1.25)]);
        assert_eq!(levers(&holds[..1], 900.0), [(0, 1.0)]);
    }
}
