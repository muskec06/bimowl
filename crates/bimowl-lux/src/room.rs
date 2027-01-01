// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The lamps, surfaces and points of a room of a model.

use super::back::{Closed, Lamp, Shine, Spot};
use super::{Field, MARGIN, Net, glare};
use bimowl_core::math::Exact;
use bimowl_core::model::{COVE, Kind, LAMPS, Mm, Point2, Project};
use bimowl_geom::poly::inside;
use bimowl_geom::{Geometry, Profile, furniture};
use bimowl_light::{KEPT, Room, TABLE, USUAL};
use bimowl_points::Point;

/// From one point to the next, at least and at most.
const STEP: (Mm, Mm) = (200.0, 500.0);
/// So many points lie along a room, if the step allows.
const ALONG: f64 = 20.0;
/// The finer net: its step at most, and how far it keeps from the walls of a box round the room.
const FINE: Mm = 250.0;
const NEAR: Mm = 100.0;
/// A lamp is cut into pieces no longer than this part of its height over the table.
const PIECE: f64 = 0.2;

pub(super) fn field(
    p: &Project,
    g: &Geometry,
    r: &Room,
    lights: &[Point],
    fine: bool,
) -> Option<(Field, Option<Net>)> {
    let mut ring = furniture::clear(p, &g.items, &g.items[r.room]);
    if ring.len() < 3 {
        return None;
    }
    turn(&mut ring);
    let posts = posts(p, g, r.room, &ring);
    let high = r.shape.over;
    let own: Vec<&Point> = lights.iter().filter(|x| x.room == r.room).collect();
    let own: Vec<&Point> = own
        .into_iter()
        .filter(|x| !x.id.ends_with(".cove"))
        .collect();
    let long = bimowl_points::way(&ring);
    let mut lamps = Vec::new();
    let mut plain = 0;
    for x in &own {
        let typed = bimowl_points::lamp(p, x);
        let photo = typed.and_then(|t| p.types.photos.get(t.0));
        plain += if photo.is_none() { x.count } else { 0 };
        let shine = photo.map_or(Shine::Even, |f| Shine::File(f));
        let lumens = typed.map_or(USUAL, |t| t.1.lumens) * f64::from(x.count);
        let (shape, size) = typed.map_or((LAMPS[0].0, LAMPS[0].1), |t| (t.1.shape, t.1.size));
        // one under the ceiling hangs no higher than it, one below the table lights the floor alone
        let z = (x.z - TABLE).min(high - 1.0);
        if z < 1.0 || typed.is_some_and(|t| t.0 == COVE) {
            continue;
        }
        // in front of its wall
        let n = x.out.unwrap_or(Point2::new(0.0, 0.0));
        let off = if x.out.is_some() { 60.0 } else { 0.0 };
        let mid = Point2::new(x.at.x + n.x * off, x.at.y + n.y * off);
        let way = x.out.map_or(long, |w| Point2::new(-w.y, w.x));
        let places = pieces(shape, size, z);
        let opens = photo.map_or([0.0; 2], |f| f.opening.seen());
        let one = f64::from(x.count) / places.len() as f64;
        for (a, b) in &places {
            lamps.push(Lamp {
                at: [
                    mid.x + way.x * a - way.y * b,
                    mid.y + way.y * a + way.x * b,
                    z,
                ],
                way,
                lumens: lumens / places.len() as f64,
                shine: shine.clone(),
                opens: opens.map(|a| a * one),
            });
        }
    }
    let (points, step) = net(&ring, &posts, STEP.1);
    let mut room = Closed::new(&ring, high, r.shape.back, &posts);
    room.light(&lamps, r.up);
    let lux = |q: Point2| {
        let on = Spot {
            at: [q.x, q.y, 0.0],
            looks: [0.0, 0.0, 1.0],
        };
        (room.straight(&on, &lamps) + room.thrown(&on)) * KEPT
    };
    // only of lamps that all say how large they are
    let known = plain == 0 && lamps.iter().all(|l| l.opens[0] > 0.0);
    let glare = known.then(|| glare::worst(&room, &lamps, &ring)).flatten();
    let field = Field {
        room: r.room,
        points: points.into_iter().map(|q| (q, lux(q))).collect(),
        step,
        plain,
        lamps: r.lights,
        glare,
    };
    let net = fine.then(|| finer(&ring, &posts, FINE, lux));
    Some((field, net))
}

/// Makes an outline go counter-clockwise, as [`Closed`] wants it.
pub fn turn(ring: &mut [Point2]) {
    let n = ring.len();
    let sides = (0..n).map(|i| (ring[i], ring[(i + 1) % n]));
    if sides.map(|(a, b)| a.x * b.y - b.x * a.y).sum::<f64>() < 0.0 {
        ring.reverse();
    }
}

/// Even rows of points over a room, no farther apart than `most`, with what `lux` says there.
pub fn finer(ring: &[Point2], posts: &[Vec<Point2>], most: Mm, lux: impl Fn(Point2) -> f64) -> Net {
    let rows = |(a, b): (Mm, Mm)| {
        let long = (b - a - 2.0 * NEAR).max(1.0);
        let n = (long / most).ceil().max(1.0);
        (a + NEAR, long / n, n as usize + 1)
    };
    let (x, y) = (rows(range(ring, |q| q.x)), rows(range(ring, |q| q.y)));
    let mut net = Net {
        corner: Point2::new(x.0, y.0),
        step: (x.1, y.1),
        across: x.2,
        lux: Vec::new(),
    };
    for k in 0..x.2 * y.2 {
        let q = net.at(k % x.2, k / x.2);
        let free = inside(q, ring) && !posts.iter().any(|r| inside(q, r));
        net.lux.push(free.then(|| lux(q)));
    }
    net
}

fn range(ring: &[Point2], f: fn(&Point2) -> f64) -> (Mm, Mm) {
    let all = ring.iter().map(f);
    all.fold((f64::INFINITY, f64::NEG_INFINITY), |r, v| {
        (r.0.min(v), r.1.max(v))
    })
}

/// The pieces of a lamp, small against its height over the table: along it and across.
fn pieces(shape: &str, size: Mm, z: Mm) -> Vec<(Mm, Mm)> {
    let n = (size / (PIECE * z)).ceil().clamp(1.0, 24.0);
    let place = |k: usize| size * ((k as f64 + 0.5) / n - 0.5);
    let all = 0..n as usize;
    match shape {
        "line" => all.map(|k| (place(k), 0.0)).collect(),
        "panel" | "ring" => {
            let both = all.clone().flat_map(|i| all.clone().map(move |j| (i, j)));
            let both = both.map(|(i, j)| (place(i), place(j)));
            let round = |q: &(Mm, Mm)| shape == "panel" || q.0.hypotenuse(q.1) <= size / 2.0;
            let some: Vec<(Mm, Mm)> = both.filter(round).collect();
            if some.is_empty() {
                vec![(0.0, 0.0)]
            } else {
                some
            }
        }
        _ => vec![(0.0, 0.0)],
    }
}

/// Columns that stand in the room, away from its walls or not.
pub fn posts(p: &Project, g: &Geometry, room: usize, ring: &[Point2]) -> Vec<Vec<Point2>> {
    let on = p.numbered_on(&p.elements[room].level);
    let columns = on.filter(|(_, e)| e.kind() == Kind::Column);
    let solids = columns.filter_map(|(i, _)| g.items[i].solids.first());
    let rings = solids.map(|s| match &s.profile {
        Profile::Polygon { outer, .. } => outer.clone(),
        Profile::Circle { center, radius } => {
            let at = |k: u32| {
                let (s, c) = (f64::from(k) * std::f64::consts::TAU / 16.0).sine_cosine();
                Point2::new(center.x + radius * c, center.y + radius * s)
            };
            (0..16).map(at).collect()
        }
    });
    // one of which some corner stands in the room
    rings
        .filter(|r| r.iter().any(|q| inside(*q, ring)))
        .collect()
}

/// Points in even steps, away from walls and columns; nearer to them where the room is too narrow.
pub(super) fn net(ring: &[Point2], posts: &[Vec<Point2>], most: Mm) -> (Vec<Point2>, Mm) {
    let (xs, ys) = (range(ring, |q| q.x), range(ring, |q| q.y));
    let long = (xs.1 - xs.0).max(ys.1 - ys.0);
    let step = (long / ALONG).clamp(STEP.0, most).round();
    let edges = |r: &[Point2], q: Point2| {
        let near = (0..r.len()).map(|i| off(q, r[i], r[(i + 1) % r.len()]));
        near.fold(f64::INFINITY, f64::min)
    };
    // even to both sides of the middle
    let line = |(a, b): (Mm, Mm)| -> Vec<Mm> {
        let n = ((b - a) / 2.0 / step).floor() as i64;
        (-n..=n).map(|k| (a + b) / 2.0 + k as f64 * step).collect()
    };
    for margin in [MARGIN, 250.0, 100.0, 0.0] {
        let all = line(xs)
            .into_iter()
            .flat_map(|x| line(ys).into_iter().map(move |y| Point2::new(x, y)));
        let free = |q: &Point2| {
            inside(*q, ring)
                && edges(ring, *q) >= margin - 1e-6
                && !posts
                    .iter()
                    .any(|r| inside(*q, r) || edges(r, *q) < margin.min(100.0))
        };
        let all: Vec<Point2> = all.filter(free).collect();
        if !all.is_empty() {
            return (all, step);
        }
    }
    (Vec::new(), step)
}

/// How far `q` is from the way from `a` to `b`.
fn off(q: Point2, a: Point2, b: Point2) -> Mm {
    let (ux, uy) = (b.x - a.x, b.y - a.y);
    let long = (ux * ux + uy * uy).max(1e-9);
    let t = (((q.x - a.x) * ux + (q.y - a.y) * uy) / long).clamp(0.0, 1.0);
    (q.x - a.x - ux * t).hypotenuse(q.y - a.y - uy * t)
}
