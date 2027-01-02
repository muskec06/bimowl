// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The sales plan: one home cut out of its floor, its rooms numbered from the entrance, with a
//! list of names and areas beside it; and what a floor plan needs to tell homes apart.

use crate::colour::{Mark, Sheet, called, round, square, word};
use crate::outline;
use crate::svg::f;
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project};
use bimowl_geom::poly::inside;
use bimowl_geom::{Geometry, Profile};
use bimowl_homes::{Home, Size};
use std::collections::BTreeSet;
use std::fmt::Write as _;

/// A wall is not thicker than this.
const THICK: Mm = 700.0;

/// What a home is on one of its levels.
pub(crate) struct Cut<'a> {
    pub home: &'a Home,
    pub size: &'a Size,
    /// Polygons that together are the home with the walls round it, counter-clockwise.
    pub rings: Vec<Vec<Point2>>,
    /// Elements that are drawn, as places in `Project::elements`.
    pub keep: BTreeSet<usize>,
    /// Its rooms on all levels as they are numbered, from the entrance on.
    pub order: Vec<usize>,
    /// Shafts at its walls.
    pub shafts: Vec<Vec<Point2>>,
    /// Middle of the door one comes in by, and the way in.
    pub entrance: Option<(Point2, Point2)>,
    /// How far the leaf of that door swings out.
    pub out: Mm,
}

impl Cut<'_> {
    pub fn number(&self, room: usize) -> Option<usize> {
        self.order.iter().position(|r| *r == room).map(|k| k + 1)
    }
}

fn middle(r: &[Point2]) -> Point2 {
    let n = r.len().max(1) as f64;
    let (x, y) = r.iter().fold((0.0, 0.0), |s, q| (s.0 + q.x, s.1 + q.y));
    Point2::new(x / n, y / n)
}

fn far(a: Point2, b: Point2) -> Mm {
    (a.x - b.x).hypotenuse(a.y - b.y)
}

fn go(q: Point2, d: Point2, l: Mm) -> Point2 {
    Point2::new(q.x + d.x * l, q.y + d.y * l)
}

fn ring_of(g: &Geometry, i: usize) -> Option<Vec<Point2>> {
    let s = g.items[i].solids.first()?;
    outline(&s.profile).map(<[Point2]>::to_vec)
}

/// Outlines of everything built on a level that a room can end at.
fn built(p: &Project, g: &Geometry, level: &str) -> Vec<Vec<Point2>> {
    let of = p.elements.iter().enumerate();
    let of = of.filter(|(_, e)| e.level == level && matches!(e.kind(), Kind::Wall | Kind::Column));
    of.flat_map(|(i, _)| &g.items[i].solids)
        .filter_map(|s| match &s.profile {
            Profile::Polygon { outer, .. } => Some(outer.clone()),
            Profile::Circle { .. } => None,
        })
        .collect()
}

/// A room with the walls round it: its outline, and one piece for each side.
fn walled(ring: &[Point2], walls: &[Vec<Point2>]) -> Vec<Vec<Point2>> {
    let mut ring = ring.to_vec();
    if crate::area(&ring) < 0.0 {
        ring.reverse();
    }
    let n = ring.len();
    let sides: Vec<(Point2, Point2, Point2, Mm)> = (0..n)
        .filter_map(|k| {
            let (a, b) = (ring[k], ring[(k + 1) % n]);
            let l = far(a, b);
            if l < 1.0 {
                return None;
            }
            let u = Point2::new((b.x - a.x) / l, (b.y - a.y) / l);
            let out = Point2::new(u.y, -u.x);
            // a wall that leaves from here is long that way: the thinnest place counts
            let mut thin = THICK;
            for i in 1..10 {
                let from = go(a, u, l * f64::from(i) / 10.0);
                let near = |r: &&Vec<Point2>| {
                    let x = r
                        .iter()
                        .fold((Mm::MAX, Mm::MIN), |s, q| (s.0.min(q.x), s.1.max(q.x)));
                    let y = r
                        .iter()
                        .fold((Mm::MAX, Mm::MIN), |s, q| (s.0.min(q.y), s.1.max(q.y)));
                    from.x > x.0 - THICK
                        && from.x < x.1 + THICK
                        && from.y > y.0 - THICK
                        && from.y < y.1 + THICK
                };
                let near: Vec<_> = walls.iter().filter(near).collect();
                let mut t = 4.0;
                // the joints between pieces of a wall are a hair wide
                while t < thin
                    && near
                        .iter()
                        .any(|r| inside(go(from, out, t), r) || inside(go(from, out, t + 2.0), r))
                {
                    t += 4.0;
                }
                if t > 40.0 {
                    thin = thin.min(t);
                }
            }
            Some((a, b, out, if thin < THICK { thin } else { 60.0 }))
        })
        .collect();
    let mut all = Vec::new();
    let m = sides.len();
    // where the outer lines of two sides meet
    let corner = |i: usize, j: usize, at: Point2, own: usize| {
        let ((_, _, n1, t1), (_, _, n2, t2)) = (sides[i], sides[j]);
        let det = n1.x * n2.y - n1.y * n2.x;
        let plain = go(at, sides[own].2, sides[own].3);
        if det.abs() < 0.2 {
            return plain;
        }
        let v = Point2::new((t1 * n2.y - t2 * n1.y) / det, (n1.x * t2 - n2.x * t1) / det);
        match v.x.hypotenuse(v.y) < 3.0 * t1.max(t2) {
            true => go(at, v, 1.0),
            false => plain,
        }
    };
    for (k, (a, b, _, _)) in sides.iter().enumerate() {
        let start = corner((k + m - 1) % m, k, *a, k);
        let end = corner(k, (k + 1) % m, *b, k);
        let piece = vec![*a, start, end, *b];
        if crate::area(&piece) > 0.0 {
            all.push(piece);
        }
    }
    all.push(ring);
    all
}

/// The two sides of a door, 300 mm before it and behind it, and its middle.
pub(crate) fn sides(g: &Geometry, door: usize) -> Option<(Point2, [Point2; 2], Mm)> {
    let r = ring_of(g, door)?;
    // in a round wall a side is several chords
    let on = (r.len() / 2).saturating_sub(1).max(1);
    let edge = |k: usize| (r[k], r[(k + on) % r.len()]);
    let l = |k: usize| far(edge(k).0, edge(k).1);
    let k = (0..r.len()).max_by(|a, b| l(*a).total_cmp(&l(*b)))?;
    let (a, b) = edge(k);
    let out = Point2::new((b.y - a.y) / l(k), (a.x - b.x) / l(k));
    let c = middle(&r);
    let half = r
        .iter()
        .map(|q| ((q.x - c.x) * out.x + (q.y - c.y) * out.y).abs());
    let d = half.fold(0.0, Mm::max) + 300.0;
    Some((c, [go(c, out, d), go(c, out, -d)], l(k)))
}

/// The shafts for pipes and ducts of a level.
pub(crate) fn shafts(p: &Project, level: &str) -> Vec<Vec<Point2>> {
    let all = p.shafts.iter().filter(|s| !s.media.is_empty());
    let here = all.filter(|s| s.levels.iter().any(|l| l == level));
    here.map(|s| s.outline(p)).filter(|r| r.len() > 2).collect()
}

/// The home on one of its levels.
pub(crate) fn cut<'a>(
    p: &Project,
    g: &Geometry,
    (home, size): (&'a Home, &'a Size),
    level: &str,
) -> Cut<'a> {
    let own: Vec<usize> = home.rooms.iter().chain(&home.open).copied().collect();
    let here = |i: &usize| p.elements[*i].level == level;
    let walls = built(p, g, level);
    let rooms: Vec<Vec<Point2>> = own
        .iter()
        .filter(|i| here(i))
        .filter_map(|i| ring_of(g, *i))
        .collect();
    let mut rings: Vec<Vec<Point2>> = rooms.iter().flat_map(|r| walled(r, &walls)).collect();
    let touches = |rings: &[Vec<Point2>], r: &[Point2]| {
        let n = r.len();
        (0..n).any(|k| {
            let (a, b) = (r[k], r[(k + 1) % n]);
            (1..10).any(|i| {
                let t = f64::from(i) / 10.0;
                let q = Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
                let c = middle(r);
                let l = far(q, c).max(1.0);
                let q = go(q, Point2::new((q.x - c.x) / l, (q.y - c.y) / l), 20.0);
                rings.iter().any(|x| inside(q, x))
            })
        })
    };
    // balconies that are only slabs
    let slabs = p.elements.iter().enumerate();
    let slabs =
        slabs.filter(|(i, e)| e.kind() == Kind::Slab && here(i) && e.name.starts_with("balcony"));
    let slabs: Vec<Vec<Point2>> = slabs.filter_map(|(i, _)| ring_of(g, i)).collect();
    for mut r in slabs {
        if touches(&rings, &r) {
            if crate::area(&r) < 0.0 {
                r.reverse();
            }
            rings.push(r);
        }
    }
    let mut shafts = Vec::new();
    for r in self::shafts(p, level) {
        if touches(&rings, &r) {
            shafts.push(r);
        }
    }
    let more: Vec<_> = shafts.iter().flat_map(|r| walled(r, &walls)).collect();
    rings.extend(more);

    // rooms may meet in the middle of a wall, just where its doors and windows are
    let covers = |q: Point2| {
        let near = [(4.0, 1.0), (-4.0, -1.0), (1.0, -4.0), (-1.0, 4.0)];
        near.iter().any(|(x, y)| {
            rings
                .iter()
                .any(|r| inside(Point2::new(q.x + x, q.y + y), r))
        })
    };
    let names: Vec<&str> = own
        .iter()
        .filter(|i| here(i))
        .map(|i| p.elements[*i].name.as_str())
        .collect();
    let keep = |(i, e): (usize, &bimowl_core::model::Element)| {
        let stays = e.level == level
            && match &e.data {
                ElementData::Space(_) => own.contains(&i),
                ElementData::Piece(x) => names.contains(&x.room.as_str()),
                ElementData::Door(_) | ElementData::Window(_) | ElementData::Stair(_) => {
                    ring_of(g, i).is_some_and(|r| covers(middle(&r)))
                }
                _ => true,
            };
        stays.then_some(i)
    };
    let keep: BTreeSet<usize> = p.elements.iter().enumerate().filter_map(keep).collect();
    let (order, entrance) = walk(p, g, home);
    let entrance = entrance.filter(|x| here(&x.0));
    let swing = |(i, (_, into)): &(usize, (Point2, Point2))| {
        let ElementData::Door(d) = &p.elements[*i].data else {
            return 0.0;
        };
        let leaves = bimowl_geom::doors::leaves(&p.types, d, &g.items[*i]);
        let out = leaves
            .iter()
            .filter(|l| l.open.x * into.x + l.open.y * into.y < 0.0);
        out.map(|l| l.width).fold(0.0, Mm::max)
    };
    let out = entrance.as_ref().map_or(0.0, swing);
    let entrance = entrance.map(|x| x.1);
    Cut {
        home,
        size,
        rings,
        keep,
        order,
        shafts,
        entrance,
        out,
    }
}

type Entrance = Option<(usize, (Point2, Point2))>;

/// The rooms of a home as one walks through it, and its entrance.
fn walk(p: &Project, g: &Geometry, home: &Home) -> (Vec<usize>, Entrance) {
    let own: Vec<usize> = home.rooms.iter().chain(&home.open).copied().collect();
    let rings: Vec<Vec<Point2>> = own
        .iter()
        .map(|i| ring_of(g, *i).unwrap_or_default())
        .collect();
    let mut order: Vec<usize> = Vec::new();
    let mut entrance: Entrance = None;
    for level in &home.levels {
        let here: Vec<usize> = (0..own.len())
            .filter(|k| p.elements[own[*k]].level == *level)
            .collect();
        let at = |q: Point2| {
            here.iter()
                .copied()
                .find(|k| rings[*k].len() > 2 && inside(q, &rings[*k]))
        };
        let spaces = p.elements.iter().enumerate();
        let spaces = spaces.filter(|(_, e)| e.level == *level && e.kind() == Kind::Space);
        let spaces: Vec<Vec<Point2>> = spaces.filter_map(|(i, _)| ring_of(g, i)).collect();
        let slabs = p.elements.iter().enumerate();
        let slabs = slabs.filter(|(_, e)| e.level == *level && e.kind() == Kind::Slab);
        let slabs: Vec<Vec<Point2>> = slabs.filter_map(|(i, _)| ring_of(g, i)).collect();
        let mut ways: Vec<(usize, usize, Point2)> = Vec::new();
        let mut doors: Vec<(i64, usize, usize, Point2, Point2)> = Vec::new();
        for (i, e) in p.elements.iter().enumerate() {
            if e.level != *level || e.kind() != Kind::Door || p.hatch(e) {
                continue;
            }
            let Some((c, [a, b], wide)) = sides(g, i) else {
                continue;
            };
            match (at(a), at(b)) {
                (Some(x), Some(y)) if x != y => ways.push((x, y, c)),
                (Some(x), None) | (None, Some(x)) => {
                    let (inner, outer) = if at(a).is_some() { (a, b) } else { (b, a) };
                    let l = far(inner, outer);
                    let into = Point2::new((inner.x - outer.x) / l, (inner.y - outer.y) / l);
                    // named so, from a hall of the building, into a hall, wide
                    let named = e.name.contains("entr") || e.name.contains("main");
                    let hall = spaces.iter().any(|r| inside(outer, r));
                    let usage = match &p.elements[own[x]].data {
                        ElementData::Space(s) => word(&s.usage, "").map_or("", |w| w.0),
                        _ => "",
                    };
                    // nobody comes in over a balcony: a slab that ends at the door
                    let balcony = slabs.iter().any(|r| inside(outer, r) && !inside(inner, r));
                    let score = -i64::from(balcony && !named && !hall) * 16
                        + i64::from(named) * 8
                        + i64::from(hall) * 4
                        + i64::from(usage == "move") * 2;
                    let glass = matches!(usage, "wet" | "night" | "cook");
                    doors.push((
                        score * 10_000 - i64::from(glass) * 9000 + wide as i64,
                        i,
                        x,
                        c,
                        into,
                    ));
                }
                _ => {}
            }
        }
        let mut from = here
            .first()
            .map_or(Point2::new(0.0, 0.0), |k| middle(&rings[*k]));
        let mut next: Vec<usize> = Vec::new();
        if entrance.is_none()
            && let Some(d) = doors
                .iter()
                .max_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)))
        {
            entrance = Some((d.1, (d.3, d.4)));
            from = d.3;
            next.push(d.2);
        }
        // upstairs one comes from the stair
        let stair = p.elements.iter().enumerate().filter(|(_, e)| {
            e.kind() == Kind::Stair && e.level != *level && home.levels.contains(&e.level)
        });
        let mut stair = stair.filter_map(|(i, _)| {
            let c = middle(&ring_of(g, i)?);
            Some((c, at(c)?))
        });
        if next.is_empty()
            && let Some((c, k)) = stair.next_back()
        {
            from = c;
            next.push(k);
        }
        let mut done: Vec<usize> = Vec::new();
        loop {
            if next.is_empty() {
                let left = here.iter().copied().filter(|k| !done.contains(k));
                let d = |k: &usize| far(middle(&rings[*k]), from);
                match left.min_by(|a, b| d(a).total_cmp(&d(b))) {
                    Some(k) => next.push(k),
                    None => break,
                }
            }
            let k = next.remove(0);
            if done.contains(&k) {
                continue;
            }
            done.push(k);
            let mut on: Vec<(Mm, usize)> = ways
                .iter()
                .filter(|w| w.0 == k || w.1 == k)
                .map(|w| (far(w.2, from), if w.0 == k { w.1 } else { w.0 }))
                .collect();
            on.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            next.extend(on.into_iter().map(|x| x.1));
        }
        order.extend(done.into_iter().map(|k| own[k]));
    }
    (order, entrance)
}

/// The arrow at the door, on the paper.
pub(crate) fn arrow(o: &mut Sheet, (at, into): (Point2, Point2), out: Mm) {
    let (x, y) = o.xy(&at);
    let (u, v) = (into.x, -into.y);
    let back = (250.0 + out) / o.n + 1.0;
    let q = |a: f64, b: f64| (x - u * (back + a) - v * b, y - v * (back + a) + u * b);
    // a head and a stem, so that a slanted one still points
    let ring = vec![
        q(0.0, 0.0),
        q(3.4, 2.4),
        q(3.4, 0.8),
        q(6.6, 0.8),
        q(6.6, -0.8),
        q(3.4, -0.8),
        q(3.4, -2.4),
    ];
    let red = o.pal.sheet("arrow");
    o.area(ring, red, None);
}

/// A number in a disc.
pub(crate) fn chip(o: &mut Sheet, at: (f64, f64), r: f64, number: usize) {
    let ring = round((at.0 - r, at.1 - r, 2.0 * r, 2.0 * r), r);
    let (fill, text) = (o.pal.sheet("wall"), o.pal.sheet("paper"));
    o.area(ring, fill, None);
    let t = Mark::Text {
        text: number.to_string(),
        at,
        side: 0.5,
        height: r * 1.15,
        bold: true,
        turn: 0.0,
        colour: text.to_string(),
    };
    // the style of the sheet colours every other text
    let styled = format!("<text style=\"fill:#{text}\" ");
    o.s += &t.svg().replacen("<text ", &styled, 1);
}

/// `Type A · 2+1`.
pub(crate) fn kind(p: &Project, h: &Home) -> String {
    let word = word("@type", &p.language).map_or("Type", |w| w.1);
    let of = h.kind.as_ref().map(|k| format!("{word} {k}"));
    let mix = h.mix.map(|_| h.plan());
    let all: Vec<String> = of.into_iter().chain(mix).collect();
    all.join(" · ")
}

/// `flat-1` as one says it: `Home 1`, or the name as it stands.
pub(crate) fn name(p: &Project, h: &Home) -> String {
    let home = word("@home", &p.language).map_or("Home", |w| w.1);
    let (a, b) = h.name.rsplit_once(['-', '.']).unwrap_or(("", &h.name));
    if h.name == bimowl_homes::HOUSE {
        return home.to_string();
    }
    let digits = b
        .chars()
        .all(|c| c.is_ascii_digit() || c.is_ascii_uppercase());
    match digits && matches!(a, "flat" | "home" | "apartment" | "unit" | "" | "daire") {
        true => format!("{home} {b}"),
        false => h.name.clone(),
    }
}

/// The walls of a floor, and its rooms with their places in the model.
pub(crate) type FloorPlan<'a> = (&'a [Vec<Point2>], &'a [(usize, Vec<Point2>)]);

/// What a home stands for on a page of a catalogue.
pub(crate) struct Series {
    /// `Type A`.
    pub title: String,
    /// `10 homes`.
    pub head: String,
    /// A line for each home of the type: its name, its levels.
    pub notes: Vec<String>,
    /// Rooms of the others.
    pub also: Vec<usize>,
    /// Price, and hours of sun on each of `offer::PRINTED`.
    pub price: Option<String>,
    pub sun: Option<[String; 2]>,
    pub page: usize,
}

/// The column beside the plan: what it is, its size, its rooms and where it lies on the floor.
pub(crate) fn beside(
    o: &mut Sheet,
    p: &Project,
    (x, end, bottom): (f64, f64, f64),
    c: &Cut,
    level: &str,
    (whole, rooms): FloorPlan,
    series: Option<&Series>,
) {
    let say = |w: &'static str| word(w, &p.language).map_or(w, |x| x.1);
    let line = o.pal.sheet("line");
    let fit = |t: &str, h: f64, room: f64| h.min(room / (t.chars().count().max(1) as f64 * 0.62));
    let wide = end - x;
    let mut y = crate::colour::EDGE + 3.0;
    o.text((x, y), fit(&p.name, 3.4, wide), (0.0, false), &p.name);
    y += 8.5;
    let t = series.map_or_else(|| name(p, c.home), |s| s.title.clone());
    o.text((x, y), fit(&t, 7.5, wide), (0.0, true), &t);
    y += 7.5;
    let lv = format!("{} {level}", say("@level"));
    let (t, lv) = match series {
        // the type is the title already
        Some(_) => (
            c.home.mix.map_or(String::new(), |_| c.home.plan()),
            format!("{} · {lv}", name(p, c.home)),
        ),
        None => (kind(p, c.home), lv),
    };
    let t = if t.is_empty() {
        lv
    } else {
        format!("{t} · {lv}")
    };
    o.text((x, y), fit(&t, 3.8, wide), (0.0, false), &t);
    y += 7.0;
    let rule = |o: &mut Sheet, y: f64| {
        o.mark(Mark::Line {
            points: vec![(x, y), (end, y)],
            colour: line.to_string(),
            width: 0.15,
        });
    };
    rule(o, y);
    y += 5.0;
    for (at, word, v) in [
        (x, "@net", c.size.net),
        (x + wide / 2.0, "@gross", c.size.gross),
    ] {
        o.text((at, y), 2.6, (0.0, false), say(word));
        let v = square(p, v * 1e6);
        o.text(
            (at, y + 5.6),
            fit(&v, 5.0, wide / 2.0 - 2.0),
            (0.0, true),
            &v,
        );
    }
    y += 11.0;
    rule(o, y);
    let cell = |o: &mut Sheet, (at, y): (f64, f64), room: f64, (t, v): (&str, &str)| {
        o.text((at, y), 2.6, (0.0, false), t);
        o.text((at, y + 5.6), fit(v, 5.0, room), (0.0, true), v);
    };
    if let Some(v) = series.and_then(|s| s.price.as_ref()) {
        cell(o, (x, y + 5.0), wide, (say("@price"), v));
        y += 16.0;
        rule(o, y);
    }
    if let Some(sun) = series.and_then(|s| s.sun.as_ref()) {
        o.text((x, y + 5.0), 2.6, (0.0, true), say("@sun"));
        for (k, (day, v)) in crate::offer::PRINTED.iter().zip(sun).enumerate() {
            let at = x + wide / 2.0 * k as f64;
            cell(o, (at, y + 9.5), wide / 2.0 - 2.0, (day, v));
        }
        y += 20.0;
        rule(o, y);
    }
    y += 2.0;
    let key = 46.0;
    let notes = series.map_or(0.0, |s| s.notes.len() as f64 * 4.4 + 13.0);
    let free = bottom - key - 14.0 - y - notes;
    let row = (6.6_f64).min(free / (c.order.len() as f64 + 0.5));
    let h = (row * 0.48).min(3.1);
    for (k, i) in c.order.iter().enumerate() {
        y += row;
        let e = &p.elements[*i];
        let ElementData::Space(s) = &e.data else {
            continue;
        };
        // a balcony has no net area; it is as large as it is
        let at = c.home.rooms.iter().position(|r| r == i);
        let a = at.and_then(|at| c.size.rooms.get(at)).copied();
        let own = rooms.iter().find(|r| r.0 == *i);
        let a = a
            .or_else(|| own.map(|r| crate::area(&r.1).abs() / 1e6))
            .unwrap_or(0.0);
        chip(o, (x + row * 0.36, y - row * 0.1), row * 0.36, k + 1);
        let mut t = called(p, &s.usage);
        // on which floor, where there are two
        if c.home.levels.len() > 1 {
            let _ = write!(t, " ({})", e.level);
        }
        let room = wide - row - 2.0 - 7.5 * h * 0.62;
        o.text((x + row, y - row * 0.1), fit(&t, h, room), (0.0, false), &t);
        o.text((end, y - row * 0.1), h, (1.0, false), &square(p, a * 1e6));
    }
    // a balcony that is only a slab has no number
    if c.home.open.is_empty() && c.size.open > 0.05 {
        y += row;
        let t = called(p, "balcony");
        o.text((x + row, y - row * 0.1), h, (0.0, false), &t);
        let a = square(p, c.size.open * 1e6);
        o.text((end, y - row * 0.1), h, (1.0, false), &a);
    }
    if let Some(s) = series {
        y += 6.0;
        rule(o, y);
        y += 5.0;
        o.text((x, y), 3.1, (0.0, true), &s.head);
        for t in &s.notes {
            y += 4.4;
            o.text((x, y), fit(t, 2.8, wide), (0.0, false), t);
        }
    }
    let also = series.map_or(&[][..], |s| &s.also);
    let place = (x, bottom - key + 4.0, wide, key - 14.0);
    plan_of_floor(o, place, c, whole, rooms, also);
}

/// The floor in small with the home in colour.
fn plan_of_floor(
    o: &mut Sheet,
    (x, y, w, h): (f64, f64, f64, f64),
    c: &Cut,
    walls: &[Vec<Point2>],
    rooms: &[(usize, Vec<Point2>)],
    also: &[usize],
) {
    let all = || walls.iter().chain(rooms.iter().map(|r| &r.1)).flatten();
    let (mut lo, mut hi) = (Point2::new(Mm::MAX, Mm::MAX), Point2::new(Mm::MIN, Mm::MIN));
    for q in all() {
        lo = Point2::new(lo.x.min(q.x), lo.y.min(q.y));
        hi = Point2::new(hi.x.max(q.x), hi.y.max(q.y));
    }
    if lo.x >= hi.x || lo.y >= hi.y {
        return;
    }
    let k = (w / (hi.x - lo.x)).min(h / (hi.y - lo.y));
    let at = |q: &Point2| (x + (q.x - lo.x) * k, y + h - (q.y - lo.y) * k);
    let path = |r: &[Point2]| {
        let mut d = String::new();
        for (i, q) in r.iter().enumerate() {
            let (x, y) = at(q);
            let _ = write!(d, "{}{},{}", if i == 0 { "M" } else { "L" }, f(x), f(y));
        }
        d + "Z"
    };
    let own = |i: &usize| c.home.rooms.contains(i) || c.home.open.contains(i);
    let (floor, mark, wall) = (
        o.pal.sheet("floor"),
        o.pal.sheet("arrow"),
        o.pal.sheet("line"),
    );
    // the home, and paler those that are like it
    let part = |i: &usize| match (own(i), also.contains(i)) {
        (true, _) => 2,
        (_, true) => 1,
        _ => 0,
    };
    for (k, paint) in [(0, floor), (1, mark), (2, mark)] {
        let some = rooms.iter().filter(|r| part(&r.0) == k);
        let d: String = some.map(|r| path(&r.1)).collect();
        if k == 1 && d.is_empty() {
            continue;
        }
        let pale = if k == 1 { " fill-opacity=\".35\"" } else { "" };
        let _ = writeln!(o.s, "<path fill=\"#{paint}\"{pale} d=\"{d}\"/>");
    }
    let d: String = walls.iter().map(|r| path(r)).collect();
    let _ = writeln!(o.s, "<path fill=\"#{wall}\" d=\"{d}\"/>");
}
