// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What a piece and a room ask for by themselves. Heights over the floor are the usual ones of fitters'
//! handbooks, rounded; none is a rule of any place (D-202).

use crate::{Around, HALF, JAMB, NEAR, Place, REACH, Stands, asked, dot, go, nearest, sub};
use bimowl_core::math::Exact;
use bimowl_core::model::drain::clip;
use bimowl_core::model::{ElementData, Mm, Point2, Points};
use bimowl_geom::furniture::Frame;
use bimowl_geom::{Geometry, Profile, doors};

/// Cold and hot water stand so far to both sides of the middle: 150 between them, as taps have it.
const TAP: Mm = 75.0;
/// Between two sockets over a worktop, and from one to the middle of sink or hob.
const APART: Mm = 1200.0;
pub(crate) const CLEAR: Mm = 400.0;

/// A point in the measures of a piece: along its back, how far before it (`None`: on the wall behind),
/// how high. Of several places the first with a wall is taken.
struct Ask {
    sort: &'static str,
    count: u32,
    spots: Vec<(Mm, Option<Mm>, Mm)>,
    /// On the wall at the end of the piece, not at its back; `x` counts from its back there.
    end: bool,
}

fn ask(sort: &'static str, x: Mm, z: Mm) -> Ask {
    Ask {
        sort,
        count: 1,
        spots: vec![(x, None, z)],
        end: false,
    }
}

fn floor(sort: &'static str, x: Mm, y: Mm) -> Ask {
    Ask {
        spots: vec![(x, Some(y), 0.0)],
        ..ask(sort, x, 0.0)
    }
}

fn taps(x: Mm, z: Mm) -> [Ask; 2] {
    // hot is left as one looks at them
    [ask("water", x - TAP, z), ask("hot", x + TAP, z)]
}

/// Sockets over a worktop from `a` to `b`, not behind what is at `not`.
fn over_worktop(a: Mm, b: Mm, not: &[Mm]) -> Vec<Ask> {
    let mut out: Vec<Ask> = Vec::new();
    let mut last = Mm::MIN;
    let mut x = a + 200.0;
    while x <= b - 200.0 {
        let free = not.iter().all(|n| (x - n).abs() >= CLEAR);
        if free && x - last >= APART {
            out.push(Ask {
                count: 2,
                ..ask("socket", x, 1100.0)
            });
            last = x;
        }
        x += 50.0;
    }
    out
}

fn asks(s: &Stands) -> Vec<Ask> {
    let (w, d) = (s.f.width / 2.0, s.f.depth);
    match s.shape {
        "basin" => {
            let mut v = Vec::from(taps(0.0, 550.0));
            v.push(ask("waste", 0.0, 500.0));
            v.push(ask("light", 0.0, 1900.0));
            v.push(Ask {
                spots: vec![(-w - 150.0, None, 1100.0), (w + 150.0, None, 1100.0)],
                ..ask("socket", 0.0, 0.0)
            });
            v
        }
        "toilet" => vec![ask("water", -w - 60.0, 200.0), ask("waste", 0.0, 180.0)],
        "bath" => {
            let mut v = Vec::from(taps(0.0, s.height + 150.0));
            v.push(floor("waste", 0.0, d / 2.0));
            v
        }
        "shower" => {
            let mut v = Vec::from(taps(0.0, 1100.0));
            v.push(floor("waste", 0.0, d / 2.0));
            v
        }
        "washer" => vec![
            ask("water", -150.0, 1000.0),
            ask("waste", 150.0, 600.0),
            Ask {
                spots: vec![
                    (0.0, None, 1100.0),
                    (-w - 100.0, None, 1100.0),
                    (w + 100.0, None, 1100.0),
                ],
                ..ask("socket", 0.0, 0.0)
            },
        ],
        "kitchen" if 2.0 * w >= 900.0 => {
            // where the plan draws sink and hob
            let (sink, hob) = (w / 2.0, -w / 2.0);
            let mut v = Vec::from(taps(sink, 550.0));
            v.push(ask("waste", sink, 500.0));
            v.push(ask("power", hob, 300.0));
            v.extend(over_worktop(-w, w, &[sink, hob]));
            v
        }
        "corner-kitchen" => {
            // the short arm is at the left hand or the right one
            let k = if s.f.left { -1.0 } else { 1.0 };
            let a = bimowl_geom::furniture::open(s.shape, &s.f).depth;
            let sink = -k * a / 2.0;
            let mut v = Vec::from(taps(sink, 550.0));
            v.push(ask("waste", sink, 500.0));
            let (from, to) = if s.f.left { (-w + a, w) } else { (-w, w - a) };
            v.extend(over_worktop(from, to, &[sink]));
            if d - a >= 600.0 {
                let hob = f64::midpoint(a, d);
                let end = |x: Ask| Ask { end: true, ..x };
                v.push(end(ask("power", hob, 300.0)));
                v.extend(over_worktop(a - 200.0, d, &[hob]).into_iter().map(end));
            }
            v
        }
        "desk" => vec![
            Ask {
                count: 2,
                ..ask("socket", -100.0, 300.0)
            },
            ask("data", 100.0, 300.0),
        ],
        "lowboard" => vec![
            Ask {
                count: 2,
                ..ask("socket", -100.0, 300.0)
            },
            ask("data", 100.0, 300.0),
        ],
        "nightstand" => vec![ask("socket", 0.0, s.height + 200.0)],
        "floor-lamp" => vec![ask("socket", 0.0, 300.0)],
        _ => Vec::new(),
    }
}

impl Around<'_> {
    /// The place on the wall behind a piece, or in the floor under it if it stands free.
    fn behind(&self, f: &Frame, (x, y, z): (Mm, Option<Mm>, Mm), end: bool) -> Option<Place> {
        if let Some(y) = y {
            return Some((f.at(x, y), z, None));
        }
        let (q, front) = match end {
            false => (f.at(x, 0.0), f.front),
            true => {
                let k = if f.left { -1.0 } else { 1.0 };
                let r = f.right();
                (f.at(k * f.width / 2.0, x), Point2::new(-k * r.x, -k * r.y))
            }
        };
        let (on, far, i) = nearest(&self.ring, q)?;
        let v = sub(self.ring[(i + 1) % self.ring.len()], self.ring[i]);
        let l = dot(v, v).sqrt().max(1e-9);
        let n = Point2::new(-v.y / l, v.x / l);
        (far <= NEAR && dot(n, front) > 0.9).then_some((on, z, Some(n)))
    }

    pub(crate) fn own_pieces(&mut self) {
        let mut new = Vec::new();
        for s in &self.pieces {
            if s.shape == "pendant" {
                let at = s.f.at(0.0, s.f.depth / 2.0);
                new.push((s, "light", 1, (at, self.height, None)));
            }
            for a in asks(s) {
                let current = ["socket", "switch"].contains(&a.sort);
                let mut spots = a.spots.iter().filter_map(|x| self.behind(&s.f, *x, a.end));
                let good =
                    |q: &Place| self.solid(*q) && !(current && self.wet(*q, REACH).is_some());
                let on_wall = spots.clone().next().is_some();
                let place = match (spots.find(good), on_wall) {
                    (Some(q), _) => q,
                    // free in the room: from the floor
                    (None, false)
                        if ["water", "hot", "waste", "power", "socket", "data"]
                            .contains(&a.sort) =>
                    {
                        if s.shape == "floor-lamp"
                            || s.shape == "nightstand"
                            || self
                                .wet((s.f.at(0.0, s.f.depth / 2.0), 0.0, None), REACH)
                                .is_some()
                                && current
                        {
                            continue;
                        }
                        (s.f.at(a.spots[0].0, s.f.depth / 2.0), 0.0, None)
                    }
                    _ => continue,
                };
                new.push((s, a.sort, a.count, place));
            }
        }
        let new: Vec<_> = new
            .into_iter()
            .map(|(s, sort, count, at)| (format!("{}.{sort}", s.name), s.at, sort, count, at))
            .collect();
        for (name, of, sort, count, at) in new {
            self.push(&name, sort, Some(of), count, at);
        }
    }

    /// Finds where rows of lamps hang and how long the light in a border is.
    pub(crate) fn field(&mut self, g: &Geometry) {
        self.field.clone_from(&self.ring);
        let part = g.items[self.room].parts.first();
        let Some(edge) = part.and_then(bimowl_geom::layers::border) else {
            return;
        };
        if let Some((back, _)) = &edge.trough {
            let each = edge.pieces(back).into_iter();
            let each = each.map(|(a, b)| sub(b, a)).map(|v| v.x.hypotenuse(v.y));
            self.line = each.sum::<Mm>() / 1000.0;
        }
        let outer = part.and_then(|x| x.solids.first()).map(|s| &s.profile);
        let Some(Profile::Polygon { outer, .. }) = outer else {
            return;
        };
        match (&edge.line[..], edge.closed) {
            (_, true) => self.field.clone_from(outer),
            ([a, b], _) => {
                let along = sub(*b, *a);
                let side = |q: Point2| {
                    let v = sub(q, *a);
                    along.x * v.y - along.y * v.x
                };
                let up: f64 = outer.iter().map(|q| side(*q)).sum();
                self.field = clip(&self.ring, |q| side(q) * up.signum());
            }
            _ => {}
        }
        if self.field.len() < 3 {
            self.field.clone_from(&self.ring);
        }
    }

    /// A light in the middle where no pendant hangs, a switch and a socket beside the door.
    pub(crate) fn own_room<'a>(
        &mut self,
        g: &Geometry,
        lines: impl Iterator<Item = &'a Points> + Clone,
    ) {
        let hung = self.pieces.iter().any(|x| x.shape == "pendant");
        let room = &g.items[self.room];
        let edge = room.parts.first().and_then(bimowl_geom::layers::border);
        if !hung && !asked(lines.clone(), "light") {
            // beside a strip along one wall in the middle of what hangs higher
            let strip = edge.as_ref().is_some_and(|e| !e.closed);
            let at = match strip && self.field.len() > 2 {
                true => self.middle_of(&self.field),
                false => self.middle(),
            };
            self.push("light", "light", None, 1, (at, self.height, None));
        }
        // the line of light in a border hangs on its cable where its longest side begins
        if let Some((e, (back, _))) = edge.as_ref().and_then(|e| Some((e, e.trough.as_ref()?))) {
            let long = |x: &(Point2, Point2)| dot(sub(x.1, x.0), sub(x.1, x.0));
            let all = e.pieces(back).into_iter();
            let first = all.reduce(|a, b| if long(&b) > long(&a) + 1.0 { b } else { a });
            let at = first.map_or_else(|| self.middle(), |x| x.0);
            let z = e.low + e.high - self.floor;
            self.push("cove", "light", None, 1, (at, z, None));
        }
        let spots = self.beside_doors(g);
        let free = |z: Mm| {
            let good =
                |q: &Place| self.solid(*q) && !self.hidden(*q) && self.wet(*q, REACH).is_none();
            spots.iter().map(|(q, n)| (*q, z, Some(*n))).find(good)
        };
        let (switch, socket) = (free(1100.0), free(300.0));
        if let Some(q) = switch.filter(|_| !asked(lines, "switch")) {
            self.push("switch", "switch", None, 1, q);
        }
        // none where one is wet, but at the basin
        let wet = |x: &Stands| ["toilet", "bath", "shower"].contains(&x.shape);
        if let Some(q) = socket.filter(|_| !self.pieces.iter().any(wet)) {
            self.push("socket", "socket", None, 1, q);
        }
    }

    /// The place so far along a side from its first corner, and the way into the room there. A round wall
    /// goes on from side to side.
    fn along(&self, mut i: usize, mut x: Mm) -> Option<(Point2, Point2)> {
        let n = self.ring.len();
        let side = |i: usize| {
            let (a, b) = (self.ring[i], self.ring[(i + 1) % n]);
            let v = sub(b, a);
            let l = dot(v, v).sqrt().max(1e-9);
            (a, Point2::new(v.x / l, v.y / l), l)
        };
        for _ in 0..n {
            let (a, u, l) = side(i);
            let (before, after) = ((i + n - 1) % n, (i + 1) % n);
            let round = |k: usize| dot(side(k).1, u) > 0.85;
            if x < 0.0 && round(before) {
                x += side(before).2;
                i = before;
            } else if x > l && round(after) {
                x -= l;
                i = after;
            } else {
                let low = if round(before) { 0.0 } else { HALF };
                let high = if round(after) { l } else { l - HALF };
                let good = (low..=high).contains(&x);
                return good.then(|| (go(a, u, x), Point2::new(-u.y, u.x)));
            }
        }
        None
    }

    /// Places beside the doors of the room, that at the handle first; beside open passages after them.
    fn beside_doors(&self, g: &Geometry) -> Vec<(Point2, Point2)> {
        let mut out = Vec::new();
        let level = &self.p.elements[self.room].level;
        let doors = || {
            self.p
                .numbered_on(level)
                .filter(|x| matches!(x.1.data, ElementData::Door(_)))
        };
        let open = || {
            self.p
                .numbered_on(level)
                .filter(|x| matches!(x.1.data, ElementData::Opening(_)))
        };
        for (k, e) in doors().chain(open()) {
            let Some(it) = g.items.get(k) else { continue };
            let Some(s) = it.solids.first().or_else(|| it.voids.first()) else {
                continue;
            };
            // a passage begins at the floor
            if s.z0 > self.floor + 100.0 {
                continue;
            }
            let Profile::Polygon { outer, .. } = &s.profile else {
                continue;
            };
            let n = outer.len() as f64;
            let mid = Point2::new(
                outer.iter().map(|q| q.x).sum::<Mm>() / n,
                outer.iter().map(|q| q.y).sum::<Mm>() / n,
            );
            let Some((_, _, i)) = nearest(&self.ring, mid).filter(|x| x.1 < 400.0) else {
                continue;
            };
            let (a, b) = (self.ring[i], self.ring[(i + 1) % self.ring.len()]);
            let v = sub(b, a);
            let l = dot(v, v).sqrt().max(1e-9);
            let u = Point2::new(v.x / l, v.y / l);
            let x = outer.iter().map(|q| dot(sub(*q, a), u));
            let x = x.fold((Mm::MAX, Mm::MIN), |s, x| (s.0.min(x), s.1.max(x)));
            // behind a wall across the way it is a door of the next room
            let jamb = |x: Mm| nearest(&self.ring, go(a, u, x)).map_or(Mm::MAX, |n| n.1);
            if jamb(x.0).max(jamb(x.1)) > 400.0 {
                continue;
            }
            let hinge = match &e.data {
                ElementData::Door(d) => doors::leaves(&self.p.types, d, it),
                _ => Vec::new(),
            };
            let hinge = match &hinge[..] {
                [one] => dot(sub(one.hinge, a), u),
                _ => x.1,
            };
            let mut spots = [x.0 - JAMB, x.1 + JAMB];
            if hinge < f64::midpoint(x.0, x.1) {
                spots.reverse();
            }
            out.extend(spots.into_iter().filter_map(|x| self.along(i, x)));
        }
        out
    }
}
