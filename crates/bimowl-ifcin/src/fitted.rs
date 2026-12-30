// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Points for water, waste, power, light and data of our own export: what the pieces and rooms do
//! not ask for by themselves comes back as `points` lines, by the wall it is on and how far from
//! its end; what the lines of the model took away is taken away again.

use crate::import::Notes;
use crate::solid::Solids;
use crate::step::{Entity, StepFile, Value};
use bimowl_core::model::{
    COVE, ElementData, LAMPS, LIGHT, Lamp, Look, Mm, POINTS, Point2, PointItem, Points, Project,
    Rows,
};
use bimowl_geom::furniture::{clear, frames, wall};
use bimowl_geom::{Geometry, Profile};
use bimowl_points::{Point, points};
use std::collections::{BTreeMap, HashMap};

/// How far apart two places are the same.
const SAME: Mm = 5.0;
/// From its wall to the middle of a box.
const HALF: Mm = 20.0;

/// A box of the file: its entity, level, name after the level, and where its middle is.
pub(crate) struct Fitted {
    entity: u64,
    level: String,
    name: String,
    sort: &'static str,
    count: u32,
    at: Point2,
    z: (Mm, Mm),
    lamp: Option<String>,
}

/// One of ours, by its tag.
pub(crate) fn read(
    geo: &mut Solids,
    e: &Entity,
    said_too: &HashMap<&str, &Value>,
    lamps: &mut BTreeMap<String, Lamp>,
) -> Option<Fitted> {
    let (level, name) = e.arg(7).as_str()?.split_once("/point/")?;
    let said = e.arg(4).as_str()?;
    let word = said.rsplit_once(" x").map_or(said, |x| x.0);
    let word = match word {
        "hot water" => "hot",
        "drain" => "waste",
        w => w,
    };
    let sort = POINTS.into_iter().find(|s| *s == word)?;
    let all = geo.body(e).ok()?.solids;
    let mut at = Point2::default();
    for s in &all {
        let Profile::Polygon { outer, .. } = &s.profile else {
            return None;
        };
        let share = 1.0 / (outer.len() * all.len()) as f64;
        for q in outer {
            at = Point2::new(at.x + q.x * share, at.y + q.y * share);
        }
    }
    let first = all.first()?;
    let number = |w: &str| said_too.get(w).and_then(|v| v.as_f64());
    let mut lamp = said_too.get("Lamp").and_then(|v| v.as_str());
    if let (Some(w), Some(lumens), Some(watts)) = (lamp, number("LuminousFlux"), number("Power")) {
        let word = |w: &str| said_too.get(w).and_then(|v| v.as_str());
        let shape = LAMPS.into_iter().find(|x| Some(x.0) == word("Shape"));
        let (shape, usual) = shape.unwrap_or(LAMPS[0]);
        let lamp = Lamp {
            lumens,
            watts,
            shape,
            size: number("Size").unwrap_or(usual),
        };
        lamps.insert(w.to_string(), lamp);
    } else {
        lamp = None;
    }
    // these two are for every light that names none
    let lamp = lamp.filter(|w| ![LIGHT, COVE].contains(w));
    Some(Fitted {
        entity: e.id,
        level: level.to_string(),
        name: name.to_string(),
        sort,
        count: all.len() as u32,
        at,
        z: (first.z0, first.z1),
        lamp: lamp.map(str::to_string),
    })
}

fn far(a: Point2, b: Point2) -> Mm {
    (a.x - b.x).abs().max((a.y - b.y).abs())
}

/// Whether a point of the model is in the place of a box; its height counts if `high`.
fn same(x: &Point, b: &Fitted, floor: Mm, high: bool) -> bool {
    let n = x.out.unwrap_or_default();
    let mid = Point2::new(x.at.x + n.x * HALF, x.at.y + n.y * HALF);
    let z = match x.out {
        Some(_) => (b.z.0 + b.z.1) / 2.0,
        None if x.z < 1.0 => b.z.0,
        None => b.z.1,
    };
    let z = (z - floor - x.z).abs() < SAME;
    (x.sort, x.count) == (b.sort, b.count) && far(mid, b.at) < SAME && (z || !high)
}

/// The words that put a box where it is.
fn placed(p: &Project, g: &Geometry, room: usize, b: &Fitted, floor: Mm) -> Option<PointItem> {
    let start = p.elements[room].name.len() + 1;
    let name = b.name.get(start..)?;
    // `socket.2` is the second of one name
    let name = match name.rsplit_once('.') {
        Some((a, n)) if n.parse::<u32>().is_ok() => a,
        _ => name,
    };
    let name = (name != b.sort).then(|| name.to_string());
    let sort = b.sort;
    let high = b.z.1 - floor;
    let ring = clear(p, &g.items, &g.items[room]);
    for side in Look::ALL {
        let Some((mid, u, l)) = wall(&ring, side) else {
            continue;
        };
        let v = Point2::new(b.at.x - mid.x, b.at.y - mid.y);
        let (along, off) = (v.x * u.x + v.y * u.y, v.y * u.x - v.x * u.y);
        if (off - HALF).abs() > SAME || along.abs() > l / 2.0 {
            continue;
        }
        let ends = Look::ALL.into_iter().map(|e| {
            let d = e.dir();
            (e, d.x * u.x + d.y * u.y)
        });
        let ends = ends.filter(|e| e.1.abs() > 0.5);
        // from the end that is nearer
        let ends = ends.map(|(e, way)| (e, l / 2.0 - along * way.signum()));
        let from = ends.min_by(|a, b| a.1.total_cmp(&b.1));
        return Some(PointItem::On {
            sort,
            count: b.count,
            side,
            from: from.map(|(e, d)| (e, (d * 100.0).round() / 100.0)),
            height: Some(((b.z.0 + b.z.1) / 2.0 - floor).round()),
            name,
            lamp: b.lamp.clone(),
        });
    }
    if high < 1000.0 {
        return None;
    }
    let mut stand = frames(p, &g.items).into_iter().filter_map(|(k, f)| {
        let ElementData::Piece(x) = &p.elements[k].data else {
            return None;
        };
        let here = p.elements[k].level == b.level && x.room == p.elements[room].name;
        let f = f.ok()?;
        here.then_some((k, f))
    });
    let over = stand.find(|(_, f)| far(f.at(0.0, f.depth / 2.0), b.at) < SAME);
    Some(PointItem::Ceiling {
        sort,
        lamp: b.lamp.clone(),
        over: over.map(|x| p.elements[x.0].name[start..].to_string()),
        name,
    })
}

fn line(rooms: Vec<usize>, items: Vec<PointItem>) -> Points {
    Points {
        rooms,
        items,
        at: (String::new(), 0, 0),
    }
}

/// Lamps of one type that hang in rows, where rows of just so many lead to all of them.
fn in_rows(
    p: &mut Project,
    g: &Geometry,
    own: &[Point],
    rooms: &mut [Room],
    set: &dyn Fn(&mut Project, &[Room]),
) {
    for r in rooms.iter_mut() {
        let mut others = Vec::new();
        let mut kinds: Vec<(Option<String>, Option<String>, Vec<&Fitted>)> = Vec::new();
        let hang = |b: &&&Fitted| b.sort == "light" && b.count == 1 && b.z.1 - r.floor > 1000.0;
        // the lamp of a pendant is there with it
        let there = |b: &&&Fitted| {
            let mut of = own.iter().filter(|x| x.room == r.at && x.of.is_some());
            of.any(|x| same(x, b, r.floor, true))
        };
        for b in r.boxes.iter().filter(hang).filter(|b| !there(b)) {
            // on no wall and over no piece; rows go round the others
            let name = match placed(p, g, r.at, b, r.floor) {
                Some(PointItem::Ceiling {
                    over: None, name, ..
                }) => name,
                Some(x @ PointItem::Ceiling { .. }) => {
                    others.push(x);
                    continue;
                }
                _ => continue,
            };
            match kinds.iter_mut().find(|x| x.0 == b.lamp && x.1 == name) {
                Some(x) => x.2.push(b),
                None => kinds.push((b.lamp.clone(), name, vec![b])),
            }
        }
        kinds.retain(|x| x.1.as_deref() != Some("cove"));
        for (_, _, all) in kinds.iter().filter(|x| x.2.len() == 1) {
            others.extend(placed(p, g, r.at, all[0], r.floor));
        }
        kinds.retain(|x| x.2.len() > 1);
        if kinds.is_empty() {
            continue;
        }
        let (at, floor) = (r.at, r.floor);
        let mut found = others;
        for (lamp, name, all) in kinds {
            let many = Rows::Count(all.len() as u32);
            let item = PointItem::Rows { lamp, many, name };
            let mut one = p.points.clone();
            one.truncate(1);
            let all_of = [&found[..], std::slice::from_ref(&item)].concat();
            one.push(line(vec![at], all_of));
            let before = std::mem::replace(&mut p.points, one);
            let now = points(p, g).points;
            p.points = before;
            let here = |b: &&Fitted| {
                let mut of = now.iter().filter(|x| x.room == at);
                of.any(|x| same(x, b, floor, true) && x.lamp == b.lamp)
            };
            if all.iter().all(here) {
                found.push(item);
            }
        }
        r.items.extend(found);
    }
    set(p, rooms);
}

/// A room with its boxes and the line that is found for it.
struct Room<'a> {
    at: usize,
    floor: Mm,
    boxes: Vec<&'a Fitted>,
    items: Vec<PointItem>,
}

/// Writes the lines that lead to the boxes. Without boxes the file is of a model without lines.
pub(crate) fn lines(
    f: &StepFile,
    p: &mut Project,
    g: &Geometry,
    all: &[Fitted],
    notes: &mut Notes,
) {
    if all.is_empty() {
        return;
    }
    // one for no room: there are lines, whatever they say
    p.points.push(line(Vec::new(), Vec::new()));
    let own = points(p, g).points;
    let mut rooms: Vec<Room> = Vec::new();
    for (at, e) in p.elements.iter().enumerate() {
        let (ElementData::Space(s), Some(floor)) =
            (&e.data, g.items[at].solids.first().map(|s| s.z0))
        else {
            continue;
        };
        let is = |b: &&Fitted| {
            let rest = b.name.strip_prefix(e.name.as_str());
            b.level == e.level && rest.is_some_and(|r| r.starts_with('.'))
        };
        let mut room = Room {
            at,
            floor,
            boxes: all.iter().filter(is).collect(),
            items: Vec::new(),
        };
        // what is not where the room and its pieces have it: at another height, or taken away
        for x in own.iter().filter(|x| x.room == at) {
            let there = room.boxes.iter().find(|b| same(x, b, floor, true));
            if there.is_some_and(|b| b.lamp == x.lamp) {
                continue;
            }
            let moved = room.boxes.iter().find(|b| same(x, b, floor, false));
            // the light of a piece with a lamp of its own
            let lamp = moved.and_then(|b| b.lamp.clone());
            let stays = x.out.is_none() || there.is_some();
            if let (Some(k), Some(_), true) = (x.of, &lamp, stays) {
                room.items.push(PointItem::Change {
                    sort: x.sort,
                    of: p.elements[k].name[e.name.len() + 1..].to_string(),
                    height: None,
                    lamp,
                });
                continue;
            }
            // a light at the ceiling tells how far that hangs
            if let (Some(b), None, true) = (moved, x.out, x.z > 1.0) {
                let drop = floor + x.z - b.z.1;
                if drop > 0.0 {
                    let own = p.types.rooms.get_mut(&e.id().to_string());
                    let f = match own {
                        Some(f) => f,
                        None => p.types.finishes.entry(s.usage.clone()).or_default(),
                    };
                    f.drop = (drop * 100.0).round() / 100.0;
                }
                continue;
            }
            let of =
                x.of.map(|k| p.elements[k].name[e.name.len() + 1..].to_string());
            let item = match (of, moved) {
                (Some(of), Some(b)) => PointItem::Change {
                    sort: x.sort,
                    of,
                    height: Some(((b.z.0 + b.z.1) / 2.0 - floor).round()),
                    lamp,
                },
                (of, _) => PointItem::No { sort: x.sort, of },
            };
            if !room.items.contains(&item) {
                room.items.push(item);
            }
        }
        rooms.push(room);
    }
    let set = |p: &mut Project, rooms: &[Room]| {
        p.points.truncate(1);
        let some = rooms.iter().filter(|r| !r.items.is_empty());
        let some = some.map(|r| line(vec![r.at], r.items.clone()));
        p.points.extend(some);
    };
    in_rows(p, g, &own, &mut rooms, &set);
    // a line that names a sort takes the place of the room's own: look again after each round
    let mut lost: Vec<u64> = Vec::new();
    for _ in 0..4 {
        set(p, &rooms);
        let now = points(p, g).points;
        lost.clear();
        let mut more = false;
        for r in &mut rooms {
            let here: Vec<&Point> = now.iter().filter(|x| x.room == r.at).collect();
            for b in &r.boxes {
                let there = |x: &&Point| same(x, b, r.floor, true) && x.lamp == b.lamp;
                if here.iter().any(there) {
                    continue;
                }
                lost.push(b.entity);
                let x = placed(p, g, r.at, b, r.floor);
                if let Some(x) = x.filter(|x| !r.items.contains(x)) {
                    r.items.push(x);
                    more = true;
                }
            }
        }
        if !more {
            break;
        }
    }
    for e in lost.iter().filter_map(|id| f.get(*id)) {
        let why = "ignored: `points` has no words for its place";
        notes.add("W0602", &e.name, why, e);
    }
}
