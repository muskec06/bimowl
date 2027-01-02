// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! bimowl-layout: a first furniture layout for a room, as `furnish` lines its author then changes.
//!
//! A set is a few groups of pieces, such as a sofa with its table. Every group has a list of
//! places, best first; the search keeps the first combination that the checks of bimowl-lint
//! pass (W0541 to W0544). Nothing is squeezed in: a group becomes smaller or is left out, and
//! that is said. No chance and no clock are involved, so the same room gets the same layout.

mod search;
mod sets;

use bimowl_core::lang::ast::PieceItem;
use bimowl_core::model::{ElementData, Mm, PieceType, Project};
use bimowl_geom::Geometry;
use bimowl_lint::Trial;

/// The sets, by the word `--as` takes.
pub const SETS: [&str; 19] = [
    "living",
    "dining",
    "kitchen",
    "bedroom",
    "child",
    "study",
    "bath",
    "wc",
    "office",
    "private",
    "meeting",
    "waiting",
    "reception",
    "cafe",
    "hall",
    "landing",
    "utility",
    "store",
    "dressing",
];

/// Pieces that belong together, one `furnish` line.
pub type Line = Vec<PieceItem>;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Layout {
    pub lines: Vec<Line>,
    /// Types the pieces need that the model does not have.
    pub types: Vec<(String, PieceType)>,
    /// What there is no room for, in words.
    pub left: Vec<String>,
}

impl Layout {
    /// `furnish living: sofa on west, …`, one text for every line.
    pub fn text(&self, room: &str) -> Vec<String> {
        let line = |l: &Line| {
            let all: Vec<String> = l.iter().map(PieceItem::to_string).collect();
            format!("furnish {room}: {}", all.join(", "))
        };
        self.lines.iter().map(line).collect()
    }

    /// The `type piece` lines.
    pub fn declarations(&self) -> Vec<String> {
        let line = |(n, t): &(String, PieceType)| {
            let (w, d, h) = (t.width, t.depth, t.height);
            format!("type piece {n} shape {} size {w}x{d} height {h}", t.shape)
        };
        self.types.iter().map(line).collect()
    }

    /// How many pieces there are of each kind, in the order they came.
    pub fn summary(&self) -> String {
        let mut all: Vec<(&str, u32)> = Vec::new();
        let pieces = PieceItem::all("", self.lines.iter().flatten());
        for (_, x) in &pieces {
            match all.iter_mut().find(|a| a.0 == x.piece_type) {
                Some(a) => a.1 += 1,
                None => all.push((&x.piece_type, 1)),
            }
        }
        let one = |(name, n): (&str, u32)| match n {
            1 => name.to_string(),
            _ => format!("{name} x{n}"),
        };
        let all: Vec<String> = all.into_iter().map(one).collect();
        all.join(", ")
    }
}

/// An office called so is for one.
const OWN: [&str; 7] = [
    "private", "director", "manager", "boss", "partner", "chief", "ceo",
];

/// The set a room gets by itself, by its usage.
pub fn set_of(p: &Project, room: usize) -> Option<&'static str> {
    let e = &p.elements[room];
    let ElementData::Space(space) = &e.data else {
        return None;
    };
    // who comes in is received on the ground floor only
    let ground = |l: &bimowl_core::model::Level| (-1500.0..2000.0).contains(&l.elevation);
    let ground = p.level(&e.level).is_some_and(ground);
    // a bedroom whose name says whose it is: `house.child-1`
    let name = e.name.rsplit('.').next().unwrap_or_default();
    let who = name.trim_end_matches(|c: char| c == '-' || c.is_ascii_digit());
    Some(match space.usage.as_str() {
        "bedroom" | "bed" if ["child", "children", "kid", "kids", "nursery"].contains(&who) => {
            "child"
        }
        "bedroom" | "bed" => "bedroom",
        "child" | "children" | "nursery" => "child",
        "bath" | "bathroom" | "shower" => "bath",
        "wc" | "toilet" => "wc",
        "study" => "study",
        "office" if OWN.contains(&who) => "private",
        "canteen" | "restaurant" | "bistro" | "break-room" | "breakroom" => "cafe",
        "lobby" if ground => "reception",
        "lobby" => "waiting",
        // where a home begins; a hall further in is a landing, and that of a school none of both
        "entrance" | "foyer" | "vestibule" | "hall" | "landing" => {
            let home = bimowl_homes::home_of(&e.name, &space.usage)?;
            match !["hall", "landing"].contains(&space.usage.as_str()) || front(p, room, home) {
                true => "hall",
                false => "landing",
            }
        }
        "utility" | "laundry" => "utility",
        "store" | "storage" | "pantry" => "store",
        "dressing" | "closet" => "dressing",
        usage => return known(usage),
    })
}

/// Whether a door of this room leads out of its home.
fn front(p: &Project, room: usize, home: &str) -> bool {
    let inside = |i: usize| match &p.elements[i].data {
        ElementData::Space(s) => bimowl_homes::home_of(&p.elements[i].name, &s.usage) == Some(home),
        _ => false,
    };
    let level = &p.elements[room].level;
    let doors = p.elements.iter().filter(|e| e.level == *level);
    let mut doors = doors.filter_map(|e| p.across(e));
    doors.any(|(_, both)| {
        both.iter().any(|x| x.1 == Some(room)) && both.iter().any(|x| !x.1.is_some_and(inside))
    })
}

/// A set by its name.
pub fn known(word: &str) -> Option<&'static str> {
    SETS.into_iter().find(|s| *s == word)
}

/// Sets that stand for each other.
const TWINS: [(&str, &str); 3] = [("study", "office"), ("bedroom", "child"), ("bath", "wc")];

/// Whether a room of set `own` may have `set` in it too.
fn suits(own: &str, set: &str) -> bool {
    let with: &[&str] = match own {
        "living" | "dining" => &[
            "living", "dining", "kitchen", "study", "office", "child", "waiting",
        ],
        "kitchen" => &["dining", "living", "utility", "store"],
        "bedroom" | "child" => &["bedroom", "child", "study", "dressing", "living"],
        "study" => &["office", "bedroom", "living", "store", "waiting", "meeting"],
        "bath" | "wc" => &["bath", "wc", "utility"],
        "office" | "private" | "meeting" | "waiting" | "reception" | "cafe" => &[
            "office",
            "private",
            "cafe",
            "meeting",
            "waiting",
            "reception",
            "kitchen",
            "dining",
            "store",
            "study",
        ],
        "hall" | "landing" => &[
            "hall", "landing", "waiting", "study", "store", "dressing", "utility",
        ],
        "utility" | "store" | "dressing" => &["utility", "store", "dressing", "hall"],
        _ => return true,
    };
    own == set || with.contains(&set)
}

/// Which of the sets asked for goes into which room, by what the rooms are themselves (`own`): one that is a
/// room's own only there, others where they suit. A room that none is for has its own. The set nobody takes, if one is left.
pub fn share(
    sets: &[&'static str],
    own: &[Option<&'static str>],
) -> Result<Vec<Vec<&'static str>>, &'static str> {
    let named = own.iter().flatten().any(|o| sets.contains(o));
    // what is no room's own goes to the rooms of one use, a table to the living room before the kitchen
    let host = |s: &str| {
        let mut all = SETS
            .iter()
            .filter(|w| sets.contains(w) && own.contains(&Some(**w)));
        // a study is meant for the office of a home, if it has one
        let twin = TWINS.iter().find_map(|(a, b)| match s {
            _ if s == *a => Some(*b),
            _ if s == *b => Some(*a),
            _ => None,
        });
        twin.filter(|t| own.contains(&Some(*t)))
            .or_else(|| all.find(|w| suits(w, s)).copied())
    };
    let takes = |o: &Option<&'static str>, s: &&'static str| match o {
        // somebody who names one thing for a room knows what it is for
        _ if own.len() == 1 && sets.len() == 1 => true,
        Some(o) if named => o == s || !own.contains(&Some(*s)) && host(s) == Some(*o),
        Some(o) => suits(o, s),
        None => !named,
    };
    if let Some(s) = sets.iter().find(|s| !own.iter().any(|o| takes(o, s))) {
        return Err(s);
    }
    let of = |o: &Option<&'static str>| {
        let v: Vec<_> = sets.iter().copied().filter(|s| takes(o, s)).collect();
        if v.is_empty() {
            o.iter().copied().collect()
        } else {
            v
        }
    };
    Ok(own.iter().map(of).collect())
}

/// How many the set is for if nobody says: people, or desks in an office. Rules of thumb of
/// bimowl's own, by the area between the walls in m².
fn usual(set: &str, area: f64) -> u32 {
    let per = |m2: f64, lo: u32, hi: u32| ((area / m2).floor() as u32).clamp(lo, hi);
    match set {
        "living" | "waiting" | "reception" => per(5.0, 2, 5),
        "dining" => per(2.5, 2, 6) / 2 * 2,
        "kitchen" => per(3.0, 0, 6) / 2 * 2,
        "bedroom" => 1 + u32::from(area >= 9.0),
        // in islands they come in pairs
        "office" => match per(6.0, 1, 40) {
            n @ ..6 => n,
            n => n / 2 * 2,
        },
        "meeting" => per(2.5, 2, 12) / 2 * 2,
        "cafe" => per(3.0, 4, 60) / 4 * 4,
        "wc" => per(5.0, 1, 4),
        "store" => per(2.0, 1, 4),
        "dressing" => per(3.0, 1, 3),
        _ => 1,
    }
}

/// Furnishes the room of element `room`, `with` pieces its sets lack (a shower: in place of a bath), `dressed` with curtains, lamps and the like; `None` if it has no floor between walls.
pub fn layout(
    p: &Project,
    g: &Geometry,
    room: usize,
    sets: &[&'static str],
    count: Option<u32>,
    with: &[&str],
    dressed: bool,
) -> Option<(Layout, u32)> {
    let ElementData::Space(_) = &p.elements[room].data else {
        return None;
    };
    g.items[room].solids.first()?;
    let mut r = search::Room::new(p, g, room);
    if r.ring.len() < 3 {
        return None;
    }
    let n = count.unwrap_or_else(|| usual(sets.first().copied().unwrap_or(""), r.area));
    let mut out = Layout::default();
    sets::furnish(&mut r, sets, with, n, &mut out);
    if dressed {
        sets::dress(&mut r, sets, &mut out.lines);
    }
    out.types = r.types_used(&out.lines);
    Some((out, n))
}

/// Every way found to put all of a wet room (`bath`, `wc`) and what is `with` it into the room of element
/// `room`, for somebody to choose from by what the pipes need.
pub fn layouts(p: &Project, g: &Geometry, room: usize, with: &[&str]) -> Vec<Layout> {
    let Some(set @ ("bath" | "wc")) = set_of(p, room) else {
        return Vec::new();
    };
    if g.items[room].solids.is_empty() {
        return Vec::new();
    }
    let mut r = search::Room::new(p, g, room);
    if r.ring.len() < 3 {
        return Vec::new();
    }
    let n = usual(set, r.area);
    r.want_many();
    sets::furnish(&mut r, &[set], with, n, &mut Layout::default());
    let all = r.found().into_iter().map(|lines| Layout {
        types: r.types_used(&lines),
        lines,
        left: Vec::new(),
    });
    all.collect()
}

/// Whether a layout made for one room also does in another, such as the same one a storey up.
pub fn holds(p: &Project, g: &Geometry, room: usize, l: &Layout) -> bool {
    if g.items[room].solids.is_empty() {
        return false;
    }
    let mut t = Trial::heated(p, g, room);
    for (n, x) in &l.types {
        t.declare(n, *x);
    }
    let name = &p.elements[room].name;
    let all = PieceItem::all(name, l.lines.iter().flatten());
    t.put(&all).is_some() && t.sound(true)
}

pub(crate) fn area(ring: &[bimowl_core::model::Point2]) -> Mm {
    let twice: Mm = (0..ring.len())
        .map(|i| (ring[i], ring[(i + 1) % ring.len()]))
        .map(|(a, b)| a.x * b.y - b.x * a.y)
        .sum();
    twice / 2e6
}

#[cfg(test)]
mod tests;
