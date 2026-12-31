// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! How bright the lamps of a room make it at the height of a table, on the mean ([`bimowl_points::bright`]);
//! how much each surface gives back follows from its colour. No glare, no daylight, no furniture, no single
//! place, and no design (D-009): what a room needs is not said here.

mod list;
pub use list::{Entry, list};

use bimowl_core::diag::Diagnostic;
use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, LIGHT, Mm, Point2, PointItem, Project, Rows};
use bimowl_geom::layers::{Slabs, border};
use bimowl_geom::{Geometry, furniture};

pub use bimowl_points::bright::{BACK, KEPT, Shape, TABLE, USUAL, gives_back, straight, used};

/// A room with lamps at its ceiling or walls.
#[derive(Debug, Clone, PartialEq)]
pub struct Room {
    /// Its place in `Project::elements`.
    pub room: usize,
    pub lights: u32,
    /// So many of them name no type of lamp and count [`USUAL`].
    pub plain: u32,
    /// Metres of light in a border.
    pub line: f64,
    /// What comes from the lights, and from the border up to the ceiling; that only where `type lamp cove`
    /// says how much.
    pub lumens: f64,
    pub up: f64,
    /// What all of them take, in W, where every one says so.
    pub watts: Option<f64>,
    pub shape: Shape,
    /// Lux on the mean of many places, where every lamp has a file that says where its light goes
    /// (`bimowl_lux::rooms`); it counts before what the lumens alone say.
    pub seen: Option<f64>,
}

impl Room {
    /// Lux on the table, on the mean, after some years.
    pub fn lux(&self) -> f64 {
        self.seen.unwrap_or_else(|| self.even())
    }

    /// The same by the lumens alone, as if the lamps shone to all sides below them.
    fn even(&self) -> f64 {
        self.shape.lux(self.lumens, self.up)
    }

    /// Lumens that its lights lack to make it so bright.
    pub fn lacks(&self, lux: f64) -> f64 {
        self.shape.takes(lux - self.lux()).max(0.0)
    }
}

/// Every room with a light, in the order of the model.
pub fn rooms(p: &Project, g: &Geometry) -> Vec<Room> {
    let slabs = Slabs::new(p, &g.items);
    let all = bimowl_points::points(p, g).points;
    let mut out: Vec<Room> = Vec::new();
    for x in all.iter().filter(|x| x.sort == "light") {
        if let Some(r) = out.last_mut().filter(|r| r.room == x.room) {
            count(p, g, r, x);
            continue;
        }
        let e = &p.elements[x.room];
        if !matches!(e.data, ElementData::Space(_)) {
            continue;
        }
        let ring = furniture::clear(p, &g.items, &g.items[x.room]);
        let drop = p.worn(e).map_or(0.0, |f| f.drop);
        let high = slabs.headroom(&e.level, &g.items[x.room]) - drop;
        let Some(shape) = Shape::of(p, e, &ring, high) else {
            continue;
        };
        let mut r = Room {
            room: x.room,
            lights: 0,
            plain: 0,
            line: 0.0,
            lumens: 0.0,
            up: 0.0,
            watts: Some(0.0),
            shape,
            seen: None,
        };
        count(p, g, &mut r, x);
        out.push(r);
    }
    out
}

fn count(p: &Project, g: &Geometry, r: &mut Room, x: &bimowl_points::Point) {
    let lamp = bimowl_points::lamp(p, x).map(|l| l.1);
    let n = match x.id.ends_with(".cove") {
        true => {
            let edge = g.items[x.room].parts.first().and_then(border);
            let trough = edge.as_ref().and_then(|e| Some((e, &e.trough.as_ref()?.0)));
            let far = |a: &Point2, b: &Point2| (b.x - a.x).hypotenuse(b.y - a.y);
            let all = trough.map(|(e, back)| e.pieces(back));
            let all: Mm = all.iter().flatten().map(|(a, b)| far(a, b)).sum();
            r.line += all / 1000.0;
            r.up += lamp.map_or(0.0, |l| l.lumens * all / 1000.0);
            all / 1000.0
        }
        false => {
            r.lights += x.count;
            r.plain += if lamp.is_none() { x.count } else { 0 };
            r.lumens += lamp.map_or(USUAL, |l| l.lumens) * f64::from(x.count);
            f64::from(x.count)
        }
    };
    let watts = r.watts.zip(lamp);
    r.watts = watts.map(|(w, l)| w + l.watts * n);
}

/// A room that rows of lamps `for … lux` make far brighter than that.
#[derive(Debug, Clone, PartialEq)]
pub struct Strong {
    /// Its place in the list of rooms.
    pub at: usize,
    pub asked: f64,
    /// The type of lamp of the rows; `None`: that of all lights.
    pub lamp: Option<String>,
    /// Lumens of one lamp that would do, as many as there are now.
    pub enough: f64,
}

/// So much brighter than asked is far too bright: half as much again.
const FAR: f64 = 1.5;

/// The rooms of `lit` whose rows of lamps are too strong for what they were asked for.
pub fn strong(p: &Project, g: &Geometry, lit: &[Room]) -> Vec<Strong> {
    let mut out: Vec<Strong> = Vec::new();
    let points = bimowl_points::points(p, g).points;
    for x in p
        .points
        .iter()
        .flat_map(|l| l.items.iter().map(move |x| (l, x)))
    {
        let (
            line,
            PointItem::Rows {
                many: Rows::Lux(asked),
                lamp,
                ..
            },
        ) = x
        else {
            continue;
        };
        for (at, r) in lit.iter().enumerate() {
            let own = points
                .iter()
                .filter(|q| q.room == r.room && q.sort == "light");
            let own = own.filter(|q| q.of.is_none() && q.lamp == *lamp);
            let own = own.filter(|q| q.out.is_none() && !q.id.ends_with(".cove"));
            let n: u32 = own.map(|q| q.count).sum();
            if !line.rooms.contains(&r.room) || n == 0 || r.even() <= FAR * asked {
                continue;
            }
            let one = match p.types.lamps.get(lamp.as_deref().unwrap_or(LIGHT)) {
                Some(l) => l.lumens,
                None => USUAL,
            };
            // without the other lamps it is not so bright any more
            let rest = r.even() - r.shape.lux(one * f64::from(n), 0.0);
            let enough = r.shape.takes(asked - rest).max(0.0) / f64::from(n);
            out.push(Strong {
                at,
                asked: *asked,
                lamp: lamp.clone(),
                enough: (enough / 50.0).ceil() * 50.0,
            });
        }
    }
    out
}

/// W0605: the lamps of the building, of a use or of a room take more than `rule light watts max`.
fn watts(p: &Project, lit: &[Room], origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let usage = |r: &Room| match &p.elements[r.room].data {
        ElementData::Space(s) => s.usage.as_str(),
        _ => "",
    };
    let mut out = Vec::new();
    for rule in p.rules.iter().filter(|r| r.kind == Kind::Lamp) {
        let Some(max) = rule.max else { continue };
        let each = rule.measure == "watts/m2";
        // a use with a line of its own keeps to that, room by room
        let own = |u: &str| {
            let mut all = p.rules.iter();
            all.any(|o| {
                o.kind == Kind::Lamp && o.measure == rule.measure && o.types.iter().any(|t| t == u)
            })
        };
        let of = |r: &&Room| match rule.types.is_empty() {
            true => !each || !own(usage(r)),
            false => rule.types.iter().any(|t| t == usage(r)),
        };
        let here: Vec<&Room> = lit.iter().filter(of).collect();
        let word = rule.types.first().map_or("", String::as_str);
        let by = p.by(&format!("lamp {}", rule.measure), word);
        let mut say = |r: &Room, msg: String, hint: &str| {
            if let Some((file, line, col)) = origins.get(r.room) {
                out.push(Diagnostic::warning(file, *line, *col, "W0605", msg).with_hint(hint));
            }
        };
        let silent: Vec<&&Room> = here.iter().filter(|r| r.watts.is_none()).collect();
        if let Some(r) = silent.first() {
            let id = p.elements[r.room].id();
            let more = match silent.len() {
                1 => String::new(),
                2 => " (and 1 room more)".into(),
                n => format!(" (and {} rooms more)", n - 1),
            };
            let msg = format!(
                "no type says what lamps in {id}{more} take, and at most {max} W are allowed{by}"
            );
            say(
                r,
                msg,
                "every light without a type of its own: `type lamp light lumens 1200 watts 10`; the line in a border: `type lamp cove`",
            );
        }
        let takes = |r: &Room| r.watts.unwrap_or(0.0);
        let hint = "lamps that give more lumens for a watt, or fewer: `bimowl light --lamps` lists them, `bimowl light` tells how bright each room is";
        if each {
            let much = |r: &Room| takes(r) / r.shape.area;
            let over: Vec<&&Room> = here.iter().filter(|r| much(r) > max + 0.05).collect();
            let worst = over
                .iter()
                .copied()
                .reduce(|a, b| if much(b) > much(a) { b } else { a });
            if let Some(r) = worst {
                let more = match over.len() {
                    1 => String::new(),
                    2 => " (and 1 room more)".into(),
                    n => format!(" (and {} rooms more)", n - 1),
                };
                let id = p.elements[r.room].id();
                say(
                    r,
                    format!(
                        "lamps in {id} take {:.1} W per m2 (max {max}{by}){more}",
                        much(r)
                    ),
                    hint,
                );
            }
            continue;
        }
        let all: f64 = here.iter().map(|r| takes(r)).sum();
        let most = here
            .iter()
            .copied()
            .reduce(|a, b| if takes(b) > takes(a) { b } else { a });
        if let Some(r) = most.filter(|_| all > max + 0.5) {
            let id = p.elements[r.room].id();
            let whose = match rule.types.is_empty() {
                true => "all lamps".to_string(),
                false => format!("lamps in rooms for {}", rule.types.join(", ")),
            };
            say(
                r,
                format!(
                    "{whose} take {all:.0} W (max {max}{by}), {:.0} of them in {id}",
                    takes(r)
                ),
                hint,
            );
        }
    }
    out
}

/// What a line of points calls a room: its name, with its level where others have it too.
pub fn word(p: &Project, room: usize) -> String {
    let e = &p.elements[room];
    match p.rooms_called(&e.name).len() {
        1 => e.name.clone(),
        _ => format!("{}/{}", e.level, e.name),
    }
}

/// W0604: `rule room light min` is not met by the lights of a room; once for each use, the darkest.
/// W0605: more watts than `rule light watts max`.
/// `lit`: the rooms with what is known of them, asked only if there is a rule.
pub fn warnings(
    p: &Project,
    lit: impl FnOnce() -> Vec<Room>,
    origins: &[(String, u32, u32)],
) -> Vec<Diagnostic> {
    let bright = |r: &bimowl_core::model::Rule| r.kind == Kind::Space && r.measure == "light";
    if !p.rules.iter().any(|r| bright(r) || r.kind == Kind::Lamp) {
        return Vec::new();
    }
    let lit = lit();
    let much = watts(p, &lit, origins);
    let mut worst: Vec<(&str, usize, f64, f64, f64, usize)> = Vec::new();
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Space(s) = &e.data else {
            continue;
        };
        let Some(least) = p.least("light", &s.usage).filter(|_| !s.massing) else {
            continue;
        };
        let room = lit.iter().find(|r| r.room == i);
        // half a lux is no less
        let has = room.map_or(0.0, Room::lux);
        if has > least - 0.5 {
            continue;
        }
        let lacks = room.map_or(0.0, |r| r.lacks(least));
        match worst.iter_mut().find(|w| w.0 == s.usage) {
            Some(w) => {
                w.5 += 1;
                if has < w.2 {
                    (w.1, w.2, w.4) = (i, has, lacks);
                }
            }
            None => worst.push((&s.usage, i, has, least, lacks, 1)),
        }
    }
    let one = |(of, i, has, least, lacks, n): (&str, usize, f64, f64, f64, usize)| {
        let (file, line, col) = origins.get(i)?;
        let more = match n {
            1 => String::new(),
            n => format!(" (and {} more of {of})", n - 1),
        };
        let by = p.by("room light", of);
        let id = p.elements[i].id();
        let msg = format!("lamps make {id} {has:.0} lx bright (min {least}{by}){more}");
        // the word of a line of points for it
        let word = word(p, i);
        let hint = match (lacks > 0.0, p.types.photos.is_empty()) {
            (true, true) => format!(
                "{lacks:.0} lm more: `points {word}: light for {least} lux` hangs rows, a brighter lamp is `type lamp SPOT lumens 800 watts 9`; `bimowl light` tells of all rooms"
            ),
            (true, false) => format!(
                "{lacks:.0} lm more; `bimowl light <model> --choose <folder> --room {word} --lux {least}` tries the lamps of a folder, `bimowl light` tells of all rooms"
            ),
            _ => format!("it has no light: `points {word}: light centre`"),
        };
        Some(Diagnostic::warning(file, *line, *col, "W0604", msg).with_hint(&hint))
    };
    let dark = worst.into_iter().filter_map(one);
    dark.chain(much).collect()
}

#[cfg(test)]
mod tests;
