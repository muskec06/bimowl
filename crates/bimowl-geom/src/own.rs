// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Cameras for a model that names none: the building from the side of its entrance, from above, and its
//! largest furnished rooms.

use crate::Geometry;
use crate::shots::{
    behind_hedges, behind_neighbours, behind_rows, behind_trees, blocked, bounds, camera, corners,
    spoilt,
};
use bimowl_core::math::Exact;
use bimowl_core::model::{
    Compass, ElementData, Lens, Look, Mm, Mood, Patch, Point2, Project, Shot, Stand, SunTime,
};
use std::collections::BTreeSet;

/// So many rooms are shown.
const ROOMS: usize = 3;
/// A room with fewer things in it is not furnished.
const THINGS: usize = 3;
/// Rooms one does not show.
const PLAIN: [&str; 9] = [
    "bath", "wc", "store", "utility", "stair", "corridor", "parking", "plant", "laundry",
];

/// A camera as most lines name it.
fn lens(eye: Mm) -> Lens {
    Lens {
        eye,
        focal: None,
        sun: None,
        mood: Mood::default(),
        size: (1920, 1080),
    }
}

/// The side its way in is on: a door to the street, else the widest one to the outside, on the lowest
/// level that has one.
fn front(p: &Project) -> Look {
    let low = |level: &str| p.levels.iter().position(|l| l.name == level);
    let doors = p.elements.iter().filter_map(|e| {
        let ElementData::Door(d) = &e.data else {
            return None;
        };
        let (_, side) = p.leads_out(e)?;
        let wide = p.types.door.get(&d.door_type).map_or(0.0, |t| t.width);
        let street = p.site.streets.iter().any(|s| s.side == side);
        Some((low(&e.level)?, !street, -wide, side))
    });
    let first = doors.min_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)).then(a.2.total_cmp(&b.2)));
    first.map_or(Look::South, |d| d.3)
}

/// The sun of a summer day on the sides one sees from there, where the model says its place.
fn light(p: &Project, from: Compass) -> Option<SunTime> {
    p.site.place?;
    let hour = match from.steps().0 {
        x if x < 0.0 => 17,
        x if x > 0.0 => 10,
        _ => 14,
    };
    Some(SunTime {
        month: 6,
        day: 21,
        hour,
        minute: 0,
    })
}

fn around(name: &str, from: Compass, mut lens: Lens) -> Shot {
    let distance = None;
    lens.focal = Some(28.0);
    Shot {
        name: name.into(),
        stand: Stand::Around { from, distance },
        lens,
    }
}

/// The ways to look at a side: straight, and from its corners, where one sees another side too.
fn corners_by(side: Point2) -> impl Iterator<Item = Compass> {
    let all = Compass::NAMES.into_iter().filter_map(Compass::parse);
    all.filter(move |c| {
        let (x, y) = c.steps();
        x * side.x + y * side.y > 0.0
    })
}

/// Heights of an eye: on foot, then over hedges and trees.
const EYES: [Mm; 4] = [1700.0, 4000.0, 6000.0, 9000.0];

/// A camera before a side, as low as hedges and trees let one see it. Of the corners by the side, or straight
/// where those show much less, the one with least before it, then the one in the sun.
fn stood(p: &Project, g: &Geometry, name: &str, side: Point2) -> Option<Shot> {
    let all = corners_by(side).flat_map(|from| {
        let sun = light(p, from);
        EYES.map(|eye| around(name, from, Lens { sun, ..lens(eye) }))
    });
    all.min_by_key(|s| {
        let c = camera(p, g, s);
        let hidden = c.map_or(1.0, |c| {
            let house = behind_trees(p, g, &c).max(behind_rows(p, g, &c));
            house
                .max(behind_hedges(p, g, &c) / 2.0)
                .max(behind_neighbours(p, g, &c))
        });
        let (x, y) = match s.stand {
            Stand::Around { from, .. } => from.steps(),
            _ => (0.0, 0.0),
        };
        // a tenth hidden is a garden; a step up has to show a tenth more
        let much = ((hidden * 10.0).round() as i64 - 1).max(0);
        let up = EYES.iter().position(|e| *e == s.lens.eye).unwrap_or(0) as i64;
        (
            2 * much + up + 4 * i64::from(x * y == 0.0),
            up,
            y > 0.0,
            x > 0.0,
        )
    })
}

/// So near a door to the outside one has just come in (mm).
const COMING: Mm = 3500.0;

/// The level of the room a camera is in.
fn level(shot: &Shot) -> &str {
    match &shot.stand {
        Stand::Room { space, .. } => space.split('/').next().unwrap_or_default(),
        _ => "",
    }
}

/// How well a picture of a room shows it: what stands in it is seen, and nothing fills a side of it.
fn worth(p: &Project, g: &Geometry, shot: &Shot, things: &[(Point2, f64)], floor: Mm) -> f64 {
    let Some(c) = camera(p, g, shot) else {
        return f64::MIN;
    };
    if blocked(g, shot, &c).is_some() {
        return f64::MIN;
    }
    // a sofa tells more of a room than a chair
    let seen = things
        .iter()
        .filter(|(q, _)| c.sees([q.x, q.y, floor + 500.0]));
    let sum: f64 = things.iter().map(|t| t.1).sum();
    let share = seen.map(|t| t.1).sum::<f64>() / sum.max(1.0);
    // as one comes in from outside
    let doors = p.elements.iter().filter(|e| e.level == level(shot));
    let doors = doors.filter_map(|e| p.leads_out(e).map(|x| x.0));
    let far = |q: Point2| (q.x - c.eye[0]).hypotenuse(q.y - c.eye[1]);
    let near = doors.map(far).fold(f64::MAX, f64::min) < COMING;
    share - 3.0 * spoilt(g, &c).0 + if near { 0.25 } else { 0.0 }
}

/// The cameras of a model without a `shot` line. Names are words one may write in a line of one's own.
pub fn own(p: &Project, g: &Geometry) -> Vec<Shot> {
    let Some((lo, hi)) = bounds(p, g) else {
        return Vec::new();
    };
    let mut all: Vec<Shot> = Vec::new();
    let side = front(p).dir();
    if let Some(shot) = stood(p, g, "street", side) {
        let Stand::Around { from, .. } = shot.stand else {
            return all;
        };
        let wide = (hi[0] - lo[0]).max(hi[1] - lo[1]);
        let eye = ((hi[2] - lo[2] + 0.5 * wide) / 1000.0).ceil() * 1000.0;
        let sun = shot.lens.sun;
        all.push(shot);
        all.push(around("above", from, Lens { sun, ..lens(eye) }));
    }
    // a pool or a terrace on another side
    let garden = |x: &&Patch| !x.path && x.side.dir() != side;
    let garden = p.site.patches.iter().filter(garden);
    if let Some(x) = garden.max_by_key(|x| x.rim.is_some())
        && let Some(shot) = stood(p, g, "garden", x.side.dir())
        && all.first().is_none_or(|s| s.stand != shot.stand)
    {
        all.push(shot);
    }
    all.extend(rooms(p, g));
    all
}

/// Pictures of the largest furnished rooms, one of each use first.
fn rooms(p: &Project, g: &Geometry) -> Vec<Shot> {
    struct Room<'a> {
        id: String,
        usage: &'a str,
        name: &'a str,
        area: f64,
        floor: Mm,
        things: Vec<(Point2, f64)>,
    }
    let mut all: Vec<Room> = Vec::new();
    for e in &p.elements {
        let ElementData::Space(s) = &e.data else {
            continue;
        };
        let last = e.name.rsplit('.').next().unwrap_or(&e.name);
        let usage = match s.usage.as_str() {
            "" => last,
            u => u,
        };
        if PLAIN.contains(&usage) {
            continue;
        }
        let mine = |x: &&bimowl_core::model::Element| {
            x.level == e.level && matches!(&x.data, ElementData::Piece(q) if q.room == e.name)
        };
        let middle = |x: &bimowl_core::model::Element| {
            let id = x.id();
            let it = g.items.iter().find(|i| i.id == id)?;
            let q: Vec<Point2> = it.solids.iter().flat_map(corners).collect();
            let mid = |of: fn(&Point2) -> Mm| {
                let (a, b) =
                    (q.iter().map(of)).fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)));
                (f64::midpoint(a, b), b - a)
            };
            let ((x, wide), (y, deep)) = (mid(|q| q.x), mid(|q| q.y));
            (!q.is_empty()).then_some((Point2::new(x, y), wide * deep))
        };
        let things: Vec<(Point2, f64)> =
            p.elements.iter().filter(mine).filter_map(middle).collect();
        let id = e.id();
        let room = g.items.iter().find(|i| i.id == id);
        let Some(body) = room.and_then(|i| i.solids.first()) else {
            continue;
        };
        if things.len() < THINGS {
            continue;
        }
        all.push(Room {
            id: id.to_string(),
            usage,
            name: last,
            area: body.profile.area(),
            floor: body.z0,
            things,
        });
    }
    all.sort_by(|a, b| b.area.total_cmp(&a.area));
    // the same use once, as long as there are others
    let mut uses = BTreeSet::new();
    let (first, more): (Vec<Room>, Vec<Room>) = all.into_iter().partition(|r| uses.insert(r.usage));
    let mut names = BTreeSet::from(["street", "above", "garden"].map(String::from));
    let mut out = Vec::new();
    for r in first.into_iter().chain(more).take(ROOMS) {
        let looks = Compass::NAMES.into_iter().filter_map(Compass::parse);
        let of = |look: Compass| Shot {
            name: r.name.to_string(),
            stand: Stand::Room {
                space: r.id.clone(),
                look,
            },
            lens: lens(1200.0),
        };
        let all = looks.map(|l| {
            let s = of(l);
            (worth(p, g, &s, &r.things, r.floor), s)
        });
        // the first of equals
        let best = all.reduce(|a, b| if b.0 > a.0 + 0.01 { b } else { a });
        let Some((much, mut shot)) = best else {
            continue;
        };
        if much < 0.3 {
            continue;
        }
        let mut n = 1;
        while !names.insert(shot.name.clone()) {
            n += 1;
            shot.name = format!("{}-{n}", r.name);
        }
        out.push(shot);
    }
    out
}
