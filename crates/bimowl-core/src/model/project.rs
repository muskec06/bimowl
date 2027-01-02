// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The project: levels, grid, types and elements, plus the queries later steps need.

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use super::Anchor;
use super::{
    AxisDir, Beam, Element, ElementData, ElementId, Grid, Kind, Lift, Mm, Point2, RoomFinish, Shot,
    Site, Space, Tour, Track, Types, WallPath,
};
use crate::math::Exact;

#[derive(Debug, Clone, PartialEq)]
pub struct Level {
    pub name: String,
    /// Top of the structural floor above project zero.
    pub elevation: Mm,
    /// The part of the building it belongs to when floors stand half a storey apart
    /// (`part east`); `None`: the main part.
    pub part: Option<String>,
    /// The roof of a house over the stair (`stairhead`): a level to draw on, and none of the building.
    pub stairhead: bool,
}

/// The level over number `i`, sorted from the lowest: the next of the same part, else of the main one.
pub(crate) fn next(levels: &[&Level], i: usize) -> Option<usize> {
    let part = &levels.get(i)?.part;
    let of = |part: &Option<String>| (i + 1..levels.len()).find(|&k| levels[k].part == *part);
    of(part).or_else(|| of(&None))
}

/// Compass direction in plan: north is +y, east is +x.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Look {
    North,
    South,
    East,
    West,
}

impl Look {
    pub const ALL: [Look; 4] = [Look::North, Look::South, Look::East, Look::West];

    pub fn name(self) -> &'static str {
        match self {
            Look::North => "north",
            Look::South => "south",
            Look::East => "east",
            Look::West => "west",
        }
    }

    pub fn parse(s: &str) -> Option<Look> {
        Look::ALL.into_iter().find(|l| l.name() == s)
    }

    /// Unit vector in plan.
    pub fn opposite(self) -> Look {
        match self {
            Look::North => Look::South,
            Look::South => Look::North,
            Look::East => Look::West,
            Look::West => Look::East,
        }
    }

    pub fn dir(self) -> Point2 {
        match self {
            Look::North => Point2::new(0.0, 1.0),
            Look::South => Point2::new(0.0, -1.0),
            Look::East => Point2::new(1.0, 0.0),
            Look::West => Point2::new(-1.0, 0.0),
        }
    }
}

/// A vertical cut along a grid axis, between two axes of the other set, seen towards `look`.
#[derive(Debug, Clone, PartialEq)]
pub struct SectionCut {
    pub name: String,
    pub axis: String,
    pub from: String,
    pub to: String,
    pub look: Look,
    /// Distance of the cut from the axis, in the axis' positive direction (+x or +y).
    pub offset: Mm,
    /// Plan start and end of the cut line (from `from` to `to`).
    pub line: (Point2, Point2),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Project {
    pub name: String,
    /// `language tr`: one of [`LANGUAGES`]; empty is the first.
    pub language: String,
    /// `label living "Lounge"`: uses of rooms and what plans call them.
    pub labels: Vec<(String, String)>,
    /// Sorted by elevation.
    pub levels: Vec<Level>,
    pub grid: Grid,
    pub types: Types,
    /// In definition order, which is deterministic for a given input.
    pub elements: Vec<Element>,
    /// Declared section cuts, in source order.
    pub sections: Vec<SectionCut>,
    pub site: Site,
    pub shots: Vec<Shot>,
    pub tours: Vec<Tour>,
    /// `load` lines, in source order.
    pub loads: Vec<Load>,
    /// `rule` lines, in source order.
    pub rules: Vec<Rule>,
    /// `home` lines, in source order.
    pub homes: Vec<HomeLine>,
    /// `unit` lines: what one can own beside homes, and what goes with it.
    pub units: Vec<UnitLine>,
    /// `shares 1000 by gross`: parts of the land, and by what they are shared out.
    pub shares: Option<(u32, ShareBy)>,
    /// Whose drawings these are.
    pub office: Option<Office>,
    /// `title`: words of the title block of drawings, in the order of [`TITLE_WORDS`].
    pub title: Vec<(&'static str, String)>,
    /// `board` lines, in source order.
    pub boards: Vec<Board>,
    /// `sheets rooms` lines: words for the rooms whose walls belong to the set, see
    /// [`Project::rooms_called`].
    pub sheets: Vec<String>,
    /// `points` lines, in source order.
    pub points: Vec<super::Points>,
    /// `people` lines: how many are in the rooms of a use.
    pub people: Vec<People>,
    /// `demand` lines: what rooms take of a medium.
    pub demand: Vec<Demand>,
    pub by: Vec<Origin>,
    pub heat: Vec<HeatRule>,
    /// `rule … fire` lines, in source order.
    pub fires: Vec<PartRule<super::Fire>>,
    /// `rule … sound` lines, in source order.
    pub sounds: Vec<PartRule<super::Quiet>>,
    /// What does not count for the floor ratio (`rule ratio not …`); empty: nobody says.
    pub ratio: Vec<Uncounted>,
    /// `rule cars` and `rule trees` lines, in source order.
    pub quotas: Vec<Quota>,
    /// `rule room sound` and `rule room steps` lines; of steps the first of `between` is above.
    pub calms: Vec<PartRule<super::Calm>>,
    /// `rule compartment` lines, in source order.
    pub compartments: Vec<CompartmentRule>,
    /// `rule exit` lines, in source order.
    pub exits: Vec<ExitRule>,
    /// `shaft` lines, in source order.
    pub shafts: Vec<Shaft>,
    pub services: Services,
    /// The other state of a building that is worked on.
    pub works: Option<Box<Works>>,
    #[doc(hidden)]
    pub by_level: ByLevel,
}

/// Where the elements of a level are, so that looking for one does not go through all of a
/// tower. Found when first asked for, and again when the number of elements has changed.
#[derive(Default)]
pub struct ByLevel(RwLock<Option<(usize, Numbers)>>);

type Numbers = HashMap<String, Arc<[usize]>>;

impl ByLevel {
    fn on(&self, elements: &[Element], level: &str) -> Option<Arc<[usize]>> {
        if let Some((n, by)) = &*self.0.read().ok()?
            && *n == elements.len()
        {
            return by.get(level).cloned();
        }
        let mut by: HashMap<&str, Vec<usize>> = HashMap::new();
        for (i, e) in elements.iter().enumerate() {
            by.entry(&e.level).or_default().push(i);
        }
        let by = by.into_iter().map(|(l, v)| (l.to_string(), v.into()));
        let by: Numbers = by.collect();
        let found = by.get(level).cloned();
        *self.0.write().ok()? = Some((elements.len(), by));
        found
    }
}

impl Clone for ByLevel {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl PartialEq for ByLevel {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl std::fmt::Debug for ByLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ByLevel")
    }
}

/// The building before the `works` line of its model, or with what is done to it.
#[derive(Debug, Clone, PartialEq)]
pub enum Works {
    Before(Project),
    /// This one has its own `Before`.
    After(Project),
}

/// Languages the names on coloured plans can be in (assets/rooms.txt).
pub const LANGUAGES: [&str; 3] = ["en", "tr", "de"];

/// What rooms need from shafts, and the limits the project sets itself (none is bimowl's, D-094).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Services {
    /// `needs` lines: a use and its media.
    pub needs: Vec<(String, Vec<String>)>,
    /// `rule room shaft max` lines: media (empty: all) and the distance.
    pub reach: Vec<(Vec<String>, Mm)>,
    /// `rule room height min` lines: uses (empty: all) and the clear height.
    pub height: Vec<(Vec<String>, Mm)>,
    /// `rule room passage min` lines: uses (empty: all) and the free width to walk.
    pub passage: Vec<(Vec<String>, Mm)>,
    /// `rule circuit lights max` and `sockets`: uses (empty: all) and how many hang on one circuit.
    pub lights: Vec<(Vec<String>, f64)>,
    pub sockets: Vec<(Vec<String>, f64)>,
    /// `rule circuit lights min` and `count min`: which, from how many m² of a home on, how many.
    pub circuits: Vec<(&'static str, f64, f64)>,
    /// `rule circuit cable max`: from the board to the farthest point of a circuit.
    pub cable: Option<Mm>,
    /// Uses a wet room must not lie over.
    pub dry: Vec<String>,
    /// `rule quiet` lines: uses that want quiet, and what is loud for them; `None`: as usual, empty: not
    /// asked.
    pub quiet: Option<Vec<[Vec<String>; 2]>>,
}

impl Services {
    /// Media a use needs.
    pub fn of(&self, usage: &str) -> &[String] {
        let line = self.needs.iter().find(|n| n.0 == usage);
        line.map_or(&[], |n| &n.1)
    }

    /// A `demand` for a medium is a need for it.
    pub(crate) fn take(&mut self, usage: &str, medium: &str) {
        match self.needs.iter_mut().find(|n| n.0 == usage) {
            Some(n) if n.1.iter().any(|m| m == medium) => {}
            Some(n) => n.1.push(medium.to_string()),
            None => self.needs.push((usage.into(), vec![medium.into()])),
        }
    }

    /// Needs water or a drain.
    pub fn wet(&self, usage: &str) -> bool {
        self.of(usage).iter().any(|m| m == "water" || m == "drain")
    }

    /// How far a shaft with a medium may be; a line that names it goes before one for all.
    pub fn reach(&self, medium: &str) -> Option<Mm> {
        limit(&self.reach, medium)
    }

    /// Lights that hang on a circuit with a room of this use, as [`Services::reach`].
    pub fn lights(&self, usage: &str) -> Option<usize> {
        limit(&self.lights, usage).map(|n| n as usize)
    }

    /// Circuits (`lights`, or `count` for all of lights and sockets) that a home of so many m² has at
    /// least: the line with the largest `from` it is over.
    pub fn circuits(&self, of: &str, area: f64) -> Option<usize> {
        let over = |r: &&(&str, f64, f64)| r.0 == of && (r.1 == 0.0 || area > r.1);
        let all = self.circuits.iter().filter(over);
        let line = all.max_by(|a, b| a.1.total_cmp(&b.1));
        line.map(|r| r.2 as usize)
    }

    /// Places of sockets on a circuit with a room of this use, as [`Services::reach`].
    pub fn sockets(&self, usage: &str) -> Option<usize> {
        limit(&self.sockets, usage).map(|n| n as usize)
    }

    /// The clear height a room of this use must have, as [`Services::reach`].
    pub fn height(&self, usage: &str) -> Option<Mm> {
        limit(&self.height, usage)
    }
}

impl Services {
    /// The width to walk in a room of this use, as [`Services::reach`].
    pub fn passage(&self, usage: &str) -> Option<Mm> {
        limit(&self.passage, usage)
    }
}

fn limit(lines: &[(Vec<String>, Mm)], word: &str) -> Option<Mm> {
    let named = lines.iter().find(|r| r.0.iter().any(|m| m == word));
    let line = named.or_else(|| lines.iter().find(|r| r.0.is_empty()));
    line.map(|r| r.1)
}

/// What a `title` line can say.
pub const TITLE_WORDS: [&str; 5] = ["project", "client", "by", "date", "issue"];

/// `office "…" logo "mark.svg"`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Office {
    pub name: String,
    /// An SVG file beside the model.
    pub logo: Option<String>,
}

/// `board sales modern A1: shot street, plan L00, figures`: one sheet that shows the project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    pub name: String,
    /// What stands over it instead of the name of the building.
    pub title: Option<String>,
    /// A dark band and a picture to the edges, or paper with wide margins.
    pub modern: bool,
    /// `A3` or `A1`, landscape.
    pub paper: String,
    pub shows: Vec<OnBoard>,
}

/// One thing a board shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OnBoard {
    Shot(String),
    Plan(String),
    Home(String),
    Section(String),
    View(Look),
    Figures,
}

/// A shaft through several storeys. The slabs above its foot have an opening for it.
#[derive(Debug, Clone, PartialEq)]
pub struct Shaft {
    pub name: String,
    /// From its foot, which stands on that floor, to the last slab it opens; two or more.
    pub levels: Vec<String>,
    /// A rectangle along the axes.
    pub boundary: Vec<Anchor>,
    /// What it is for (air, water, power, …); empty for lifts and stair wells.
    pub media: Vec<String>,
}

impl Shaft {
    pub fn outline(&self, p: &Project) -> Vec<Point2> {
        let at = self.boundary.iter();
        at.filter_map(|a| p.grid.resolve(a)).collect()
    }

    /// How far outside the side from `a` to `b` of a shaft with that middle the line of a wall
    /// stands that closes it: beside all of it, with no more than a hand between them.
    pub fn closed(ends: (Point2, Point2), mid: Point2, wall: &Track, thick: Mm) -> Option<Mm> {
        const HAND: Mm = 150.0;
        const SLIP: Mm = 20.0;
        let (a, b) = ends;
        let ((u0, v0), (u1, v1)) = (wall.local(a), wall.local(b));
        let past = |u: Mm| u > -SLIP && u < wall.length() + SLIP;
        if wall.arc.is_some() || (v0 - v1).abs() > SLIP || !past(u0) || !past(u1) {
            return None;
        }
        // outwards is away from the middle
        let out = match wall.local(mid).1 > v0 {
            true => v0,
            false => -v0,
        };
        (out > -thick / 2.0 - SLIP && out - thick / 2.0 <= HAND).then_some(out)
    }
}

/// Where a wall path starts and ends; `None` if an axis is unknown.
pub(crate) fn wall_ends(grid: &Grid, path: &WallPath) -> Option<(Point2, Point2)> {
    match path {
        WallPath::Between { start, end } | WallPath::Arc { start, end, .. } => {
            Some((grid.resolve(start)?, grid.resolve(end)?))
        }
        WallPath::Along {
            axis,
            from,
            to,
            offset,
        } => {
            let (dir, a) = grid.axis(axis)?;
            let cross = |n: &str| {
                let (d, c) = grid.axis(n)?;
                (d != dir).then_some(c.position)
            };
            let (f, t) = (cross(from)?, cross(to)?);
            let p = a.position + offset;
            // axes of different angles do not cross
            grid.point(&match dir {
                AxisDir::X => super::GridRef::new(axis, from),
                AxisDir::Y => super::GridRef::new(from, axis),
            })?;
            let (a, b) = match dir {
                AxisDir::X => (Point2::new(p, f), Point2::new(p, t)),
                AxisDir::Y => (Point2::new(f, p), Point2::new(t, p)),
            };
            let part = grid.part(axis);
            let place = |q| part.map_or(q, |t| t.place(q));
            Some((place(a), place(b)))
        }
    }
}

/// `demand office air 36 per person`
#[derive(Debug, Clone, PartialEq)]
pub struct Demand {
    pub uses: Vec<String>,
    pub medium: String,
    pub each: f64,
    pub per: Per,
}

/// What a medium is measured in; `None` for what is counted, such as sockets, which needs no
/// shaft.
pub fn unit(medium: &str) -> Option<&'static str> {
    Some(match medium {
        "air" | "gas" => "m3/h",
        "water" | "drain" | "heating" | "cooling" => "l/s",
        "power" => "W",
        _ => return None,
    })
}

/// What a demand counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Per {
    Person,
    Area,
    Room,
    /// Pieces of furniture of this shape, such as `toilet`.
    Piece(String),
}

impl std::fmt::Display for Per {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            Per::Person => "person",
            Per::Area => "m2",
            Per::Room => "room",
            Per::Piece(s) => s,
        })
    }
}

impl Project {
    /// The rooms a word stands for, by their numbers: `L00/kitchen` or the name of one, else the last part
    /// of names (`bath` of `flat-1.bath`), else a use.
    pub fn rooms_called(&self, word: &str) -> Vec<usize> {
        let (level, word) = match word.split_once('/') {
            Some((l, w)) => (Some(l), w),
            None => (None, word),
        };
        let rooms = || {
            let all = self.elements.iter().enumerate();
            let all = all.filter(move |(_, e)| level.is_none_or(|l| l == e.level));
            all.filter_map(|(i, e)| match &e.data {
                ElementData::Space(s) if !s.massing => Some((i, e, s)),
                _ => None,
            })
        };
        let last = |n: &str| n.rsplit('.').next() == Some(word);
        let some = |of: &dyn Fn(&Element, &Space) -> bool| -> Vec<usize> {
            (rooms().filter(|r| of(r.1, r.2)).map(|r| r.0)).collect()
        };
        let named = some(&|e, _| e.name == word);
        if !named.is_empty() {
            return named;
        }
        some(&|e, s| last(&e.name) || s.usage == word)
    }

    /// What a room wears: its own finish, or that of its use. `None` for masses and all else.
    pub fn worn(&self, room: &Element) -> Option<&RoomFinish> {
        let ElementData::Space(s) = &room.data else {
            return None;
        };
        if s.massing {
            return None;
        }
        let own = match self.types.rooms.is_empty() {
            true => None,
            false => self.types.rooms.get(&room.id().to_string()),
        };
        own.or_else(|| self.types.finishes.get(&s.usage))
    }

    /// Whether any room wears something.
    pub fn finished(&self) -> bool {
        !self.types.finishes.is_empty() || !self.types.rooms.is_empty()
    }

    /// The pieces of a room.
    pub fn pieces_in(&self, room: usize) -> impl Iterator<Item = usize> {
        let room = &self.elements[room];
        let on = self.numbered_on(&room.level);
        on.filter_map(move |(k, e)| match &e.data {
            ElementData::Piece(x) if x.room == room.name => Some(k),
            _ => None,
        })
    }

    /// Those that a word means there: `basin`, or `chair` for `chair.1` and `chair.2`.
    pub fn pieces_called(&self, room: usize, word: &str) -> Vec<usize> {
        let start = self.elements[room].name.len() + 1;
        let is = |k: &usize| {
            let n = &self.elements[*k].name[start..];
            let rest = n.strip_prefix(word);
            rest.is_some_and(|r| r.is_empty() || r.starts_with('.'))
        };
        self.pieces_in(room).filter(is).collect()
    }

    /// Words [`Self::rooms_called`] knows, for a hint: the uses, or a few names.
    pub fn room_words(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for e in &self.elements {
            if let ElementData::Space(s) = &e.data
                && !s.massing
                && !out.contains(&s.usage.as_str())
            {
                out.push(&s.usage);
            }
        }
        out.sort_unstable();
        out
    }

    /// Persons in a room of this use and area by the `people` lines; `None`: no line says.
    pub fn persons(&self, usage: &str, area_m2: f64) -> Option<f64> {
        let says = |x: &&People| x.uses.iter().any(|u| u == usage);
        let line = self.people.iter().find(says)?;
        Some(match line.by_area {
            true => area_m2 / line.each,
            false => line.each,
        })
    }

    /// The level one walks in on: the lowest from 0 up, or not more than 1200 under it.
    pub fn ground(&self) -> Option<&Level> {
        over(&self.levels).min_by(|a, b| a.elevation.total_cmp(&b.elevation))
    }

    /// The levels of the building: all but the roof of a house over its stair.
    pub fn own_levels(&self) -> impl DoubleEndedIterator<Item = &Level> {
        self.levels.iter().filter(|l| !l.stairhead)
    }

    /// Levels with rooms from the ground floor up.
    pub fn storeys(&self) -> usize {
        storeys(&self.levels, &self.elements)
    }

    /// The shaft of a lift.
    pub fn shaft(&self, x: &Lift) -> Option<&Shaft> {
        self.shafts.iter().find(|s| s.name == x.shaft)
    }

    /// The levels a lift stops at: those of its shaft with a door to it, lowest first.
    pub fn stops(&self, name: &str, x: &Lift) -> Vec<&str> {
        let levels = self.shaft(x).map_or(&[][..], |s| &s.levels);
        let door = |l: &str| {
            let mut on = self.elements_on(l);
            on.any(|e| e.name == name && matches!(e.data, ElementData::Door(_)))
        };
        levels
            .iter()
            .filter(|l| door(l))
            .map(String::as_str)
            .collect()
    }
}

fn over(levels: &[Level]) -> impl Iterator<Item = &Level> {
    levels.iter().filter(|l| l.elevation >= -1200.0)
}

/// As [`Project::storeys`], before there is a project.
pub(crate) fn storeys(levels: &[Level], elements: &[Element]) -> usize {
    let room = |l: &&Level| {
        let mut on = elements.iter().filter(|e| e.level == l.name);
        on.any(|e| e.kind() == Kind::Space)
    };
    let on: Vec<&Level> = over(levels).filter(room).collect();
    // half storeys do not add up: the part with the most
    let of = |part: &Option<String>| on.iter().filter(|l| l.part == *part).count();
    on.iter().map(|l| of(&l.part)).max().unwrap_or(0)
}

/// From the ground to the eaves: to the level above the highest with rooms, or 3 m over it.
pub(crate) fn height(levels: &[Level], elements: &[Element]) -> Mm {
    let room = |l: &&Level| {
        let mut on = elements.iter().filter(|e| e.level == l.name);
        on.any(|e| e.kind() == Kind::Space)
    };
    let top = (over(levels).filter(room))
        .map(|l| {
            let above = levels.iter().filter(|x| x.part == l.part);
            let above = above.map(|x| x.elevation).filter(|e| *e > l.elevation);
            let next = above.fold(Mm::MAX, Mm::min);
            if next < Mm::MAX {
                next
            } else {
                l.elevation + 3000.0
            }
        })
        .fold(0.0, Mm::max);
    let ground = over(levels).map(|l| l.elevation).fold(Mm::MAX, Mm::min);
    top - if ground < Mm::MAX { ground } else { 0.0 }
}

/// What a `rule` can limit, by the kind of member.
pub fn rule_measures(kind: Kind) -> &'static [&'static str] {
    match kind {
        Kind::Beam => &["span/depth", "bending"],
        Kind::Slab => &["span/thickness", "punching"],
        Kind::Wall => &["height/thickness", "stress"],
        Kind::Ramp => &["slope", "headroom", "width", "break", "landing", "rise"],
        Kind::Parking => &["aisle", "width", "depth", "turn", "count", "lift"],
        Kind::Stair => &[
            "width", "riser", "tread", "step", "landing", "flight", "rise", "headroom",
        ],
        Kind::Door => &["width", "height", "beside"],
        Kind::Railing => &["height"],
        Kind::Space => &[
            "area",
            "width",
            "way",
            "headroom",
            "temperature",
            "air",
            "window",
            "extract",
            "light",
            "even",
            "glare",
            "daylight",
            "sun",
            "step",
            "turn",
        ],
        Kind::Piece => &["front", "litres"],
        Kind::Lift => &[
            "width", "area", "door", "landing", "count", "interval", "peak", "turn",
        ],
        Kind::Footing => &["pressure", "slope"],
        Kind::Drain => &["rain"],
        // of the building or a use together, and of each room
        Kind::Lamp => &["watts", "watts/m2"],
        Kind::Duct | Kind::Pipe => &["speed"],
        _ => &["stress", "push", "height/thickness"],
    }
}

/// The steps of a stair.
#[derive(Debug, Clone, PartialEq)]
pub struct Climb {
    pub risers: usize,
    pub riser: Mm,
    pub tread: Mm,
    /// The walking line, over the landing if there is one.
    pub walk: Vec<Point2>,
}

impl Climb {
    /// Risers one takes without a landing in between, at most.
    pub fn flight(&self) -> usize {
        match self.walk.len() > 2 {
            true => {
                super::Stair::first(self.risers).max(self.risers - super::Stair::first(self.risers))
            }
            false => self.risers,
        }
    }

    pub fn length(&self) -> Mm {
        let legs = self.walk.windows(2);
        legs.map(|w| (w[1].x - w[0].x).hypotenuse(w[1].y - w[0].y))
            .sum()
    }
}

/// The group of a use in assets/rooms.txt: `day`, `night`, `wet`, `move`, `out`, `home`, …
pub fn room_group(usage: &str) -> Option<&'static str> {
    const ROOMS: &str = include_str!("../../../../assets/rooms.txt");
    ROOMS.lines().filter(|l| !l.starts_with('#')).find_map(|l| {
        let mut w = l.split('|').map(str::trim);
        (w.next()? == usage).then(|| w.next())?
    })
}

/// `home flat-1, flat-3 type A joins L04..L05`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HomeLine {
    /// Words before the last dot of the names of rooms; empty: every home.
    pub names: Vec<String>,
    pub kind: Option<String>,
    /// Levels whose rooms of the same name are one home.
    pub joins: Vec<String>,
}

/// `unit flat-1 on L01 with store-1`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct UnitLine {
    /// Names of rooms or homes.
    pub names: Vec<String>,
    /// Empty: on every level.
    pub levels: Vec<String>,
    /// Rooms elsewhere in the building that go with it.
    pub with: Vec<String>,
}

/// What the parts of the land go by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShareBy {
    Gross,
    Net,
    Equal,
}

impl ShareBy {
    pub const ALL: [ShareBy; 3] = [ShareBy::Gross, ShareBy::Net, ShareBy::Equal];

    pub fn word(self) -> &'static str {
        match self {
            ShareBy::Gross => "gross",
            ShareBy::Net => "net",
            ShareBy::Equal => "equal",
        }
    }
}

impl HomeLine {
    /// Whether it speaks of the home `name`: `flat` also of `flat.2`.
    pub fn names(&self, name: &str) -> bool {
        let one = |n: &String| {
            name == n
                || name
                    .strip_prefix(n.as_str())
                    .is_some_and(|r| r.starts_with('.'))
        };
        self.names.is_empty() || self.names.iter().any(one)
    }
}

/// Persons in the rooms of these uses.
#[derive(Debug, Clone, PartialEq)]
pub struct People {
    pub uses: Vec<String>,
    /// m² for each, or persons in each room.
    pub each: f64,
    pub by_area: bool,
}

/// How much of something: m², or a share in per cent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Most {
    Area(f64),
    /// Of the net area of the home; of a line for all, of what counts.
    Share(f64),
}

/// `rule ratio not balcony max 20 percent of home`: what is built and does not count for the floor ratio.
#[derive(Debug, Clone, PartialEq)]
pub struct Uncounted {
    /// [`Uncounted::PARTS`] and uses of rooms; empty: all that lines without `apart` leave out together.
    pub what: Vec<String>,
    /// Only on levels that lie in the ground on all sides.
    pub below: bool,
    /// Not part of what the line for all holds.
    pub apart: bool,
    pub most: Option<Most>,
    pub by: Option<String>,
}

impl Uncounted {
    /// Parts of a building that are no rooms.
    pub const PARTS: [&'static str; 5] = ["stairs", "ramp", "lift", "shaft", "balcony"];

    /// As a limit is called in `Project::by`.
    pub(crate) fn measure(below: bool, apart: bool) -> String {
        let more = |b: bool, w: &'static str| if b { w } else { "" };
        format!(
            "ratio{}{}",
            more(below, " below ground"),
            more(apart, " apart")
        )
    }
}

/// `rule cars 1 for 3 homes up to 80 m2`, `rule trees 1 for 30 m2`: so many for each so much.
#[derive(Debug, Clone, PartialEq)]
pub struct Quota {
    pub count: f64,
    pub each: f64,
    pub of: QuotaOf,
    pub by: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum QuotaOf {
    /// Cars for homes, those of at most so many m² gross that no line with less takes.
    Homes(Option<f64>),
    /// Cars for gross m² of rooms of these uses.
    Uses(Vec<String>),
    /// Trees for m² of the plot beside the building.
    Garden,
}

impl QuotaOf {
    /// As a limit is called in `Project::by`.
    pub(crate) fn measure(&self) -> String {
        match self {
            QuotaOf::Homes(None) => "cars for homes".into(),
            QuotaOf::Homes(Some(m)) => format!("cars for homes up to {m}"),
            QuotaOf::Uses(_) => "cars".into(),
            QuotaOf::Garden => "trees".into(),
        }
    }
}

/// Where a limit comes from: measure, what it is `for`, and the words after `by`.
pub type Origin = (String, Vec<String>, String);

/// Pre-sizing limits that replace bimowl's own for a kind of member.
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub kind: Kind,
    /// One of [`rule_measures`]: span by depth or thickness; N/mm² for `stress` (load by
    /// section) and `bending` (moment by width x depth²).
    pub measure: &'static str,
    /// More than this is slim.
    pub max: Option<f64>,
    /// Less than this in every member of a type is thick.
    pub min: Option<f64>,
    /// Types it is for; empty: all of the kind.
    pub types: Vec<String>,
    /// `for one`: a home needs one such room, the others may be smaller.
    pub one: bool,
    /// Month and day of `rule room sun`; `None`: [`MARCH`].
    pub on: Option<(u32, u32)>,
}

/// The day the sun is looked at without a word: day and night are as long.
pub const MARCH: (u32, u32) = (3, 21);

/// Under a slope a room counts from here (mm) unless a `rule room headroom` says otherwise; below a
/// stair PAİY 4(1)ğ takes off what is lower than this.
pub const HEADROOM: Mm = 1800.0;

impl Project {
    /// The least a `rule room <measure> min` asks of rooms of this use.
    pub fn least(&self, measure: &str, usage: &str) -> Option<f64> {
        self.bound(measure, usage).and_then(|r| r.min)
    }

    /// The most a room of this use may have.
    pub fn most(&self, measure: &str, usage: &str) -> Option<f64> {
        self.bound(measure, usage).and_then(|r| r.max)
    }

    fn bound(&self, measure: &str, usage: &str) -> Option<&Rule> {
        let lines = || {
            let all = self.rules.iter();
            all.filter(|r| r.kind == Kind::Space && r.measure == measure)
        };
        let named = lines().find(|r| r.types.iter().any(|t| t == usage));
        named.or_else(|| lines().find(|r| r.types.is_empty()))
    }

    /// How high (mm) a room of this use has to be where its area counts; matters under a slope.
    pub fn headroom(&self, usage: &str) -> Mm {
        self.least("headroom", usage).unwrap_or(HEADROOM)
    }
}

/// Rules a shaft for air says in its set of the IFC, by the word there: what kind and measure they are of.
pub const AIR_RULES: [(&str, Kind, &str); 3] = [
    ("Extract", Kind::Space, "extract"),
    ("Window", Kind::Space, "window"),
    ("Speed", Kind::Duct, "speed"),
];

/// What a `rule heat` line can be for, and the kind of its types.
pub const HEAT_PARTS: [(&str, Kind); 5] = [
    ("wall", Kind::Wall),
    ("roof", Kind::Slab),
    ("floor", Kind::Slab),
    ("window", Kind::Window),
    ("door", Kind::Door),
];

/// How much a part of the envelope may let through: U in W/m²K.
#[derive(Debug, Clone, PartialEq)]
pub struct HeatRule {
    /// One of [`HEAT_PARTS`].
    pub part: &'static str,
    pub max: f64,
    /// Empty: all.
    pub types: Vec<String>,
}

/// Kinds a type of which can say `fire`.
pub const FIRE_KINDS: [Kind; 6] = [
    Kind::Wall,
    Kind::Slab,
    Kind::Column,
    Kind::Beam,
    Kind::Door,
    Kind::Window,
];

/// Kinds a type of which can say `sound`.
pub const SOUND_KINDS: [Kind; 4] = [Kind::Wall, Kind::Slab, Kind::Door, Kind::Window];

/// `rule wall fire min EI 60 between home, lobby and others`, `rule wall sound min Rw 52 …`.
#[derive(Debug, Clone, PartialEq)]
pub struct PartRule<T> {
    pub kind: Kind,
    pub least: T,
    /// Empty: all.
    pub types: Vec<String>,
    /// Uses of rooms, `home`, `others` (any room that is not of the same home) or `outside`.
    pub between: Option<[Vec<String>; 2]>,
}

/// `rule compartment area max 2000 for office`, `rule compartment fire min EI 60`.
#[derive(Debug, Clone, PartialEq)]
pub struct CompartmentRule {
    /// `area` in m², `levels`, or `fire` for what its borders must hold.
    pub of: &'static str,
    pub max: f64,
    pub least: Option<super::Fire>,
    /// Compartments with a room of one of these; empty: all.
    pub uses: Vec<String>,
}

/// `rule exit stair max 60 for office`, `rule exit count min 2 from 50 people`.
#[derive(Debug, Clone, PartialEq)]
pub struct ExitRule {
    /// `stair` and `door`: persons for each 500 mm of width; `count`: how many there are; `apart`: the
    /// share of the diagonal two of them are apart; `dead`: mm of a corridor with one way only; `swing`:
    /// persons a door may open against; `protected`: stairs that are.
    pub of: &'static str,
    pub value: f64,
    /// For levels with so many persons.
    pub from: f64,
    /// Levels with a room of one of these; empty: all.
    pub uses: Vec<String>,
}

impl ExitRule {
    /// What `by` calls it.
    pub fn measure(&self) -> String {
        match self.from > 0.0 {
            true => format!("exit {} from {}", self.of, self.from),
            false => format!("exit {}", self.of),
        }
    }
}

impl Project {
    /// Whether it is a door no one walks through, as of a riser ([`super::DoorType::hatch`]).
    pub fn hatch(&self, e: &Element) -> bool {
        matches!(&e.data, ElementData::Door(d)
            if self.types.door.get(&d.door_type).is_some_and(super::DoorType::hatch))
    }
}

impl<T: super::Ask> PartRule<T> {
    /// What `by` calls it.
    pub fn measure(&self) -> String {
        match &self.between {
            Some([a, b]) => {
                format!(
                    "{} {} between {} and {}",
                    self.kind,
                    self.least.word(),
                    a.join(", "),
                    b.join(", ")
                )
            }
            None => format!("{} {}", self.kind, self.least.word()),
        }
    }
}

impl Project {
    /// Where the limit of a measure (`room height`) for a word comes from, to end a hint with.
    pub fn by(&self, measure: &str, word: &str) -> String {
        let lines = || self.by.iter().filter(|b| b.0 == measure);
        let named = lines().find(|b| b.1.iter().any(|w| w == word));
        let line = named.or_else(|| lines().find(|b| b.1.is_empty()));
        line.map_or(String::new(), |b| format!(" ({})", b.2))
    }
}

/// What a use of the floor weighs, as the user says: kN/m², without any factor.
#[derive(Debug, Clone, PartialEq)]
pub struct Load {
    /// Usage of the spaces it is for; `None`: every floor without a line of its own.
    pub usage: Option<String>,
    /// `None`: all levels.
    pub levels: Option<Vec<String>>,
    pub live: f64,
    /// Finishes, screed, ceilings: what the model does not have as elements.
    pub dead: f64,
}

/// How far a design has come. Only a model with `massing` lines is ever short of `Detail`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// No elements yet.
    Empty,
    /// Uses stacked on levels, nothing else.
    Massing,
    /// Structure or cores stand in the massing.
    Frame,
    /// Some levels are laid out, others are still massing.
    Floors,
    /// Every level is laid out.
    Detail,
}

impl Stage {
    pub fn name(self) -> &'static str {
        match self {
            Stage::Empty => "empty",
            Stage::Massing => "massing",
            Stage::Frame => "frame",
            Stage::Floors => "typical floor",
            Stage::Detail => "detail",
        }
    }

    /// What to do next, for the line `check` prints.
    pub fn next(self) -> &'static str {
        match self {
            Stage::Empty => "`massing <use> within <region> levels L00..L05`, or templates",
            Stage::Massing => "columns, slabs, cores and stairs in templates",
            Stage::Frame => "lay out one typical floor: spaces or `rooms in`, walls, doors",
            Stage::Floors => {
                "spaces on the open levels, or take a level without any (a roof) off its `massing` line"
            }
            Stage::Detail => "",
        }
    }
}

impl Project {
    pub fn stage(&self) -> Stage {
        let (mut mass, mut spaces, mut other) = (false, false, false);
        for e in &self.elements {
            match &e.data {
                ElementData::Space(s) if s.massing => mass = true,
                ElementData::Space(_) => spaces = true,
                _ => other = true,
            }
        }
        match (mass, spaces, other) {
            (false, false, false) => Stage::Empty,
            (false, ..) => Stage::Detail,
            (true, true, _) => Stage::Floors,
            (true, false, true) => Stage::Frame,
            (true, false, false) => Stage::Massing,
        }
    }

    /// Levels that are not laid out yet: still massing, or empty while others are massing.
    pub fn open_levels(&self) -> Vec<&str> {
        if self.stage() == Stage::Detail {
            return Vec::new();
        }
        let open = |l: &&Level| {
            let mut on = self.elements_on(&l.name).peekable();
            on.peek().is_none() || on.any(|e| matches!(&e.data, ElementData::Space(s) if s.massing))
        };
        let names = self.levels.iter().filter(open);
        names.map(|l| l.name.as_str()).collect()
    }

    /// `L01, L03..L05` from level names in model order (runs of neighbours are merged).
    pub fn level_ranges(&self, levels: &[&str]) -> String {
        let idx: Vec<usize> = levels
            .iter()
            .filter_map(|l| self.levels.iter().position(|x| x.name == *l))
            .collect();
        let mut out: Vec<String> = Vec::new();
        let mut i = 0;
        while i < idx.len() {
            let mut j = i;
            while j + 1 < idx.len() && idx[j + 1] == idx[j] + 1 {
                j += 1;
            }
            let (a, b) = (&self.levels[idx[i]].name, &self.levels[idx[j]].name);
            out.push(if i == j {
                a.clone()
            } else {
                format!("{a}..{b}")
            });
            i = j + 1;
        }
        out.join(", ")
    }

    pub fn level(&self, name: &str) -> Option<&Level> {
        self.levels.iter().find(|l| l.name == name)
    }

    /// The level directly above, if any.
    pub fn level_above(&self, name: &str) -> Option<&Level> {
        let i = self.levels.iter().position(|l| l.name == name)?;
        let all: Vec<&Level> = self.levels.iter().collect();
        self.levels.get(next(&all, i)?)
    }

    /// Distance to the next level; `None` for the top level or an unknown name.
    pub fn storey_height(&self, name: &str) -> Option<Mm> {
        Some(self.level_above(name)?.elevation - self.level(name)?.elevation)
    }

    pub fn element(&self, id: &ElementId) -> Option<&Element> {
        self.elements.iter().find(|e| e.id() == *id)
    }

    pub fn elements_on<'a>(&'a self, level: &'a str) -> impl Iterator<Item = &'a Element> + 'a {
        self.numbered_on(level).map(|(_, e)| e)
    }

    /// The elements of a level with their numbers, in the order of the model.
    pub fn numbered_on<'a>(
        &'a self,
        level: &str,
    ) -> impl Iterator<Item = (usize, &'a Element)> + use<'a> {
        let on = self.by_level.on(&self.elements, level).unwrap_or_default();
        (0..on.len()).map(move |k| (on[k], &self.elements[on[k]]))
    }

    pub fn elements_of(&self, kind: Kind) -> impl Iterator<Item = &Element> + '_ {
        self.elements.iter().filter(move |e| e.kind() == kind)
    }

    /// Number of elements of each kind, in [`Kind::ALL`] order, kinds with none left out.
    pub fn count_by_kind(&self) -> Vec<(Kind, usize)> {
        Kind::ALL
            .into_iter()
            .map(|k| (k, self.elements_of(k).count()))
            .filter(|&(_, n)| n > 0)
            .collect()
    }

    /// The line a wall path follows; `None` as for [`Self::wall_endpoints`].
    pub fn wall_track(&self, path: &WallPath) -> Option<Track> {
        let (a, b) = self.wall_endpoints(path)?;
        Some(match path {
            WallPath::Arc { rise, .. } => Track::bow(a, b, *rise),
            _ => Track::line(a, b),
        })
    }

    /// The line of a beam; `None` if an axis is unknown.
    pub fn beam_track(&self, b: &Beam) -> Option<Track> {
        let (s, e) = (self.grid.resolve(&b.start)?, self.grid.resolve(&b.end)?);
        Some(Track::bow(s, e, b.rise))
    }

    /// How a stair on `level` climbs, or `None` if an axis or a level is unknown.
    pub fn climb(&self, level: &str, s: &super::Stair) -> Option<Climb> {
        let rise = self.level(&s.to_level)?.elevation - self.level(level)?.elevation;
        let (a, b) = (self.grid.resolve(&s.start)?, self.grid.resolve(&s.end)?);
        let risers = super::Stair::risers(rise, s.riser);
        let far = (b.x - a.x).hypotenuse(b.y - a.y);
        let (treads, walk) = match &s.back {
            None => (risers, vec![a, b]),
            Some(x) => {
                let u = Point2::new((b.x - a.x) / far.max(1e-9), (b.y - a.y) / far.max(1e-9));
                let at = |q: Point2, ahead: Mm, right: Mm| {
                    let y = q.y + u.y * ahead - u.x * right;
                    Point2::new(q.x + u.x * ahead + u.y * right, y)
                };
                let half = x.landing / 2.0;
                let turn = [at(b, half, 0.0), at(b, half, x.beside)];
                let walk = vec![a, turn[0], turn[1], at(a, 0.0, x.beside)];
                (super::Stair::first(risers).max(2) - 1, walk)
            }
        };
        Some(Climb {
            risers,
            riser: rise / risers as Mm,
            tread: far / treads as Mm,
            walk,
        })
    }

    /// The centre line of a ramp, or `None` if an axis is unknown.
    pub fn ramp_track(&self, r: &super::Ramp) -> Option<Track> {
        let (s, e) = (self.grid.resolve(&r.start)?, self.grid.resolve(&r.end)?);
        Some(Track::bow(s, e, r.rise))
    }

    /// Plan start and end of a wall path, or `None` if an axis is unknown or an `Along` path
    /// names axes of the wrong set.
    pub fn wall_endpoints(&self, path: &WallPath) -> Option<(Point2, Point2)> {
        wall_ends(&self.grid, path)
    }
}

#[cfg(test)]
mod by_level {
    use super::*;

    fn put(p: &mut Project, level: &str, name: &str) {
        let data = ElementData::Space(crate::model::Space {
            usage: "office".into(),
            boundary: Vec::new(),
            massing: false,
        });
        p.elements.push(Element {
            level: level.into(),
            name: name.into(),
            data,
            arcs: Vec::new(),
        });
    }

    #[test]
    fn elements_that_come_and_go_are_seen() {
        let mut p = Project::default();
        for (l, n) in [("L00", "a"), ("L01", "b"), ("L00", "c")] {
            put(&mut p, l, n);
        }
        let on = |p: &Project, l: &str| -> Vec<(usize, String)> {
            p.numbered_on(l).map(|(i, e)| (i, e.name.clone())).collect()
        };
        assert_eq!(on(&p, "L00"), [(0, "a".to_string()), (2, "c".to_string())]);
        assert_eq!(on(&p, "RF"), []);
        put(&mut p, "RF", "d");
        assert_eq!(on(&p, "RF"), [(3, "d".to_string())]);
        p.elements.truncate(1);
        assert_eq!(on(&p, "L00"), [(0, "a".to_string())]);
        assert_eq!(on(&p.clone(), "L01"), []);
    }
}
