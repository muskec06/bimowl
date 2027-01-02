// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What the building stands on: the plot, streets, neighbours and the place on earth. Everything
//! is measured from the outer axes or from the edge of the plot, never by coordinates, and none
//! of it is a building element (no takeoff, no cost).

use super::{ElementData, Grid, Kind, Look, Mm, Point2, Project};
use crate::math::Exact;

/// Place on earth in degrees, and where true north is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    /// North is positive.
    pub latitude: f64,
    /// East is positive.
    pub longitude: f64,
    /// True north, in degrees clockwise from plan north (+y).
    pub north: f64,
    /// Hours the clocks are ahead of UTC; `None`: what the longitude suggests.
    pub ahead: Option<f64>,
}

impl Place {
    pub fn zone(&self) -> f64 {
        self.ahead.unwrap_or((self.longitude / 15.0).round())
    }
}

/// Round a building nobody gave a plot, in pictures.
const OWN: Mm = 12_000.0;

/// The plot: the rectangle of the outer axes plus a margin per side.
#[derive(Debug, Clone, PartialEq)]
pub struct Ground {
    /// In the order of [`Look::ALL`].
    pub margins: [Mm; 4],
    /// Top of the ground above project zero; where it falls, along the outer axis on its high side.
    pub elevation: Mm,
    pub falls: Option<Fall>,
    pub look: String,
}

/// Ground that falls evenly from one side of the plot to the other; around the plot it goes on, level
/// above and below.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fall {
    /// From edge to edge of the plot.
    pub by: Mm,
    /// The low side.
    pub to: Look,
}

/// A street along one side of the plot.
#[derive(Debug, Clone, PartialEq)]
pub struct Street {
    pub side: Look,
    pub width: Mm,
    pub look: String,
}

/// A building next door as a plain mass.
#[derive(Debug, Clone, PartialEq)]
pub struct Neighbour {
    pub side: Look,
    /// Distance from the plot, or from the far side of the street there.
    pub gap: Mm,
    /// Along the side and away from it.
    pub size: (Mm, Mm),
    pub height: Mm,
    /// From the west or south end of the plot's side; `None`: in its middle.
    pub at: Option<Mm>,
    pub look: String,
}

/// A row of trees along one side, inside the plot.
#[derive(Debug, Clone, PartialEq)]
pub struct Trees {
    pub side: Look,
    /// Distance between two trees; the row is centred on the side.
    pub every: Mm,
    pub height: Mm,
    /// From the edge of the plot to the trunks.
    pub gap: Mm,
    /// What they are, in the words of the author.
    pub plant: Option<String>,
    /// One tree alone, `gap` off the corner of a terrace or a pool, and not a row.
    pub by: Option<Beacon>,
}

/// The corner of something in the garden: its name, and to which sides the corner looks (1: north or east).
#[derive(Debug, Clone, PartialEq)]
pub struct Beacon {
    pub name: String,
    pub out: (i8, i8),
}

/// What grows in a hedge or a bed.
#[derive(Debug, Clone, PartialEq)]
pub struct Plant {
    pub name: String,
    /// So many a metre of a hedge, or a m2 of a bed.
    pub per: Option<f64>,
}

/// What stands in a row in the garden.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgingKind {
    Hedge,
    Fence,
    /// Earth with plants.
    Bed,
}

impl EdgingKind {
    pub const ALL: [EdgingKind; 3] = [EdgingKind::Hedge, EdgingKind::Fence, EdgingKind::Bed];

    pub fn name(self) -> &'static str {
        match self {
            EdgingKind::Hedge => "hedge",
            EdgingKind::Fence => "fence",
            EdgingKind::Bed => "bed",
        }
    }
}

/// A hedge, a fence or a bed along one side. Paving, pools and ways go through it.
#[derive(Debug, Clone, PartialEq)]
pub struct Edging {
    pub kind: EdgingKind,
    pub side: Look,
    pub height: Mm,
    pub thick: Mm,
    /// Inwards from the edge of the plot, or away from the outer axis of the building.
    pub gap: Mm,
    pub by_house: bool,
    /// From the west or south end of that side, and how far; `None`: all of it.
    pub at: Option<Mm>,
    pub length: Option<Mm>,
    /// Width, and where it begins as `at`; `None`: in the middle.
    pub gates: Vec<(Mm, Option<Mm>)>,
    pub plants: Vec<Plant>,
    pub look: String,
    /// File, line and column of its line.
    pub from: (String, u32, u32),
}

/// What a lamp of the garden lights, and stands by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outdoors {
    Paving,
    Trees,
    Pool,
    Doors,
}

impl Outdoors {
    pub const ALL: [Outdoors; 4] = [
        Outdoors::Paving,
        Outdoors::Trees,
        Outdoors::Pool,
        Outdoors::Doors,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Outdoors::Paving => "paving",
            Outdoors::Trees => "trees",
            Outdoors::Pool => "pool",
            Outdoors::Doors => "doors",
        }
    }

    /// Lumens and watts of the usual one: bimowl's own guess, not a product.
    pub fn usual(self) -> (f64, f64) {
        match self {
            Outdoors::Paving => (500.0, 6.0),
            Outdoors::Trees => (700.0, 8.0),
            Outdoors::Pool => (1500.0, 18.0),
            Outdoors::Doors => (600.0, 7.0),
        }
    }
}

/// `site lights paving north every 3000 lamp POST`
#[derive(Debug, Clone, PartialEq)]
pub struct Lights {
    pub kind: Outdoors,
    /// Only those on that side.
    pub side: Option<Look>,
    /// Along paving and pools.
    pub every: Option<Mm>,
    /// Its `type lamp`.
    pub lamp: Option<String>,
    /// File, line and column of its line.
    pub from: (String, u32, u32),
}

/// A pool or a paved place in the plot.
#[derive(Debug, Clone, PartialEq)]
pub struct Patch {
    pub side: Look,
    /// From the outer axis of the building.
    pub gap: Mm,
    /// Along the side and away from it.
    pub size: (Mm, Mm),
    /// From the west or south end of the building's side; `None`: before its middle.
    pub at: Option<Mm>,
    pub look: String,
    /// Width of the rim of a pool; `None`: paving.
    pub rim: Option<Mm>,
    /// From the water of a pool down to its floor; `None`: only its water is seen.
    pub depth: Option<Mm>,
    /// Height of paving; `None`: that of the ground next to the building.
    pub level: Option<Mm>,
    /// Thickness of the walls round paving where the ground beside it is higher or lower.
    pub wall: Option<Mm>,
    /// Height of the guard on these where one could fall.
    pub guard: Option<Mm>,
    /// Ways from its edge to the ground.
    pub ways: Vec<Way>,
    /// The region it is for rooms and furniture on it.
    pub region: Option<String>,
    /// Laid by `site path to <door>`.
    pub path: bool,
}

/// Paving from the edge of the plot to a door: `site path to entrance`.
#[derive(Debug, Clone, PartialEq)]
pub struct Approach {
    /// Name of the door; of several that of the floor nearest to the ground.
    pub door: String,
    pub width: Mm,
    pub look: String,
    /// A slope for people up to the floor, in place of steps.
    pub ramp: bool,
}

/// How deep the place before a door is that lies higher than the ground.
const PORCH: Mm = 1200.0;
/// As much where one turns with wheels.
const TURNING: Mm = 1500.0;
/// Wider paving is for cars.
const DRIVEN: Mm = 2400.0;
/// A floor at most this far from the ground is one that one enters from it.
const NEAR: Mm = 1600.0;
/// A side of a door and the room there, as a place in `elements`.
pub type Behind = (Look, Option<usize>);

/// So much of a door may be without paving.
const PART: Mm = 200.0;
/// So much lower than the floor is the paving before a door.
const SILL: Mm = 20.0;

/// What a way from paving to the ground is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Descent {
    Steps,
    /// A slope for cars.
    Drive,
    /// A slope for people, with landings.
    Ramp,
}

impl Descent {
    pub const ALL: [Descent; 3] = [Descent::Steps, Descent::Drive, Descent::Ramp];

    pub fn name(self) -> &'static str {
        match self {
            Descent::Steps => "steps",
            Descent::Drive => "drive",
            Descent::Ramp => "ramp",
        }
    }
}

/// Steps or a slope from the edge of paving to the ground outside it, or on to the edge of the plot.
#[derive(Debug, Clone, PartialEq)]
pub struct Way {
    pub side: Look,
    pub kind: Descent,
    /// `None`: 1200 for steps, 3500 for a drive, 1500 for a ramp.
    pub width: Option<Mm>,
    /// From the west or south end of that side of the paving; `None`: in its middle.
    pub at: Option<Mm>,
    /// To the edge of the plot; else as far as the ground is met.
    pub to_street: bool,
}

impl Way {
    pub fn wide(&self) -> Mm {
        self.width.unwrap_or(match self.kind {
            Descent::Steps => 1200.0,
            Descent::Drive => 3500.0,
            Descent::Ramp => 1500.0,
        })
    }

    pub fn word(&self) -> &'static str {
        self.kind.name()
    }
}

/// A flat part of a way: from and to, away from the edge of the paving, and its height at both.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tread {
    pub from: Mm,
    pub to: Mm,
    pub z: (Mm, Mm),
}

/// A way as it is built.
#[derive(Debug, Clone, PartialEq)]
pub struct Path {
    pub kind: Descent,
    /// The corner of the paving's edge it starts from, along the edge and away from it.
    pub corner: Point2,
    pub along: Point2,
    pub out: Point2,
    pub width: Mm,
    /// Through the wall of the paving first, then its treads or the one slope.
    pub sill: Mm,
    pub treads: Vec<Tread>,
    /// Height of the paving, and of the ground where it ends.
    pub top: Mm,
    pub end: Mm,
    /// Steps: how many risers, and the length of a tread; a drive has none.
    pub risers: usize,
    pub going: Mm,
}

impl Path {
    /// How far it reaches from the edge of the paving.
    pub fn reach(&self) -> Mm {
        self.treads.last().map_or(self.sill, |t| t.to)
    }

    /// Whether it climbs to the ground.
    pub fn up(&self) -> bool {
        self.end > self.top
    }

    pub fn riser(&self) -> Mm {
        (self.end - self.top).abs() / self.risers.max(1) as Mm
    }

    /// Of a drive or a ramp where it climbs, in percent.
    pub fn slope(&self) -> f64 {
        let steep = |t: &Tread| (t.z.1 - t.z.0).abs() / (t.to - t.from).max(1.0) * 100.0;
        self.treads.iter().map(steep).fold(0.0, f64::max)
    }

    /// How high one stands so far from the edge.
    pub fn height(&self, v: Mm) -> Mm {
        let on = self.treads.iter().rfind(|t| t.from <= v);
        on.map_or(self.top, |t| {
            let part = (v - t.from) / (t.to - t.from).max(1e-9);
            t.z.0 + (t.z.1 - t.z.0) * part.min(1.0)
        })
    }

    /// `u` along the edge, `v` away from it.
    pub fn point(&self, u: Mm, v: Mm) -> Point2 {
        Point2::new(
            self.corner.x + self.along.x * u + self.out.x * v,
            self.corner.y + self.along.y * u + self.out.y * v,
        )
    }

    /// The outline of a part of it, counter-clockwise.
    pub fn ring(&self, u: (Mm, Mm), v: (Mm, Mm)) -> Vec<Point2> {
        let mut q = [(u.0, v.0), (u.1, v.0), (u.1, v.1), (u.0, v.1)];
        if self.along.x * self.out.y - self.along.y * self.out.x < 0.0 {
            q.reverse();
        }
        q.map(|(u, v)| self.point(u, v)).to_vec()
    }
}

/// What a way keeps to unless a `rule` says otherwise: bimowl's own guesses, not your code.
const RISER: Mm = 170.0;
const GOING: Mm = 300.0;
const LANDING: Mm = 1200.0;
const FLIGHT: usize = 16;
const DRIVE: f64 = 15.0;
/// For people, on foot and on wheels: percent, height climbed without a landing, its length.
pub const WALKED: f64 = 8.0;
pub const LEG: Mm = 500.0;
pub const REST: Mm = 1500.0;
/// The word of `rule ramp slope max 6 for people`.
pub const PEOPLE: &str = "people";
/// The word of `rule parking count min 2 for chairs`.
pub const CHAIRS: &str = "chairs";

/// One can fall from here on (mm): where a guard is asked for at the edge of paving. bimowl's own
/// guess, not your code.
pub const FALL: Mm = 600.0;

/// One side of paving, and the ground just outside it: above 0 it is higher than the paving.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Beside {
    pub side: Look,
    pub least: Mm,
    pub most: Mm,
}

impl Beside {
    /// How high the higher of the two is above the other, at most.
    pub fn drop(&self) -> Mm {
        self.most.max(-self.least)
    }

    /// Too much for a slope of grass at the edge.
    pub fn steps(&self) -> bool {
        self.drop() > 200.0
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Site {
    pub place: Option<Place>,
    /// Zone of the climate, as the rules of the country number them.
    pub climate: Option<u8>,
    /// °C outside on the day heating is sized for.
    pub cold: Option<f64>,
    /// °C outside in the hottest hour of the day cooling is sized for.
    pub hot: Option<f64>,
    /// °C outside on the mean of each month.
    pub months: Option<[f64; 12]>,
    /// kWh of sun that fall on a square metre of level ground in each month.
    pub sun: Option<[f64; 12]>,
    pub ground: Option<Ground>,
    /// How the pit is dug; `None`: nobody says, so nobody counts the earth.
    pub pit: Option<Pit>,
    /// At most one per side.
    pub streets: Vec<Street>,
    pub neighbours: Vec<Neighbour>,
    pub trees: Vec<Trees>,
    pub edgings: Vec<Edging>,
    pub lights: Vec<Lights>,
    pub patches: Vec<Patch>,
}

/// `site pit room 800 slope 60 degrees`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pit {
    /// To work in, round what stands in it.
    pub room: Mm,
    /// Of its sides, in degrees from level; 90 is upright.
    pub slope: f64,
}

impl Project {
    /// South-west and north-east corner of the plot; `None` without ground or grid.
    pub fn plot(&self) -> Option<(Point2, Point2)> {
        self.site.plot(&self.grid)
    }

    /// The same on a plot of grass at height 0 if it has none: a building in a picture stands on something,
    /// and what is under the ground is not seen.
    pub fn on_ground(&self) -> std::borrow::Cow<'_, Project> {
        let mut p = std::borrow::Cow::Borrowed(self);
        if self.site.ground.is_none() && self.axes().is_some() {
            p.to_mut().site.ground = Some(Ground {
                margins: [OWN; 4],
                elevation: 0.0,
                falls: None,
                look: "grass".into(),
            });
        }
        p
    }

    /// The outer axes: south-west and north-east corner.
    pub fn axes(&self) -> Option<(Point2, Point2)> {
        extent(&self.grid)
    }

    /// Top of the ground at `q`; 0 without ground.
    pub fn earth(&self, q: Point2) -> Mm {
        let Some(g) = &self.site.ground else {
            return 0.0;
        };
        // asked for a great many points: most ground is level
        let lie = g.falls.and_then(|_| self.lie().zip(self.plot()));
        let Some(((at, climb), (a, b))) = lie else {
            return g.elevation;
        };
        let q = Point2::new(q.x.clamp(a.x, b.x), q.y.clamp(a.y, b.y));
        g.elevation + climb.x * (q.x - at.x) + climb.y * (q.y - at.y)
    }

    /// Top of the ground at `q`, or of the paving with a `level` there: what one stands on beside
    /// the building.
    pub fn earth_at(&self, q: Point2) -> Mm {
        // the outer axis is inside the wall the paving goes up to
        const EDGE: Mm = 300.0;
        let laid = self.site.patches.iter().find_map(|x| {
            let (a, b) = x.level.and_then(|_| self.patch(x))?;
            let in_x = q.x > a.x - EDGE && q.x < b.x + EDGE;
            (in_x && q.y > a.y - EDGE && q.y < b.y + EDGE).then_some(x.level?)
        });
        laid.unwrap_or_else(|| self.earth(q))
    }

    /// Height of paving, or of the edge of a pool: at the ground where it is nearest to the
    /// building, if it has none of its own.
    pub fn patch_top(&self, x: &Patch) -> Option<Mm> {
        let (c, d) = self.patch(x)?;
        let near = match x.side {
            Look::South => Point2::new(f64::midpoint(c.x, d.x), d.y),
            Look::North => Point2::new(f64::midpoint(c.x, d.x), c.y),
            Look::West => Point2::new(d.x, f64::midpoint(c.y, d.y)),
            Look::East => Point2::new(c.x, f64::midpoint(c.y, d.y)),
        };
        Some(x.level.unwrap_or_else(|| self.earth(near)))
    }

    /// The paving of `site path to <door>`: straight out from the door to the edge of the plot, in line with
    /// it; where the floor lies higher or lower, a place before the door with steps or a ramp comes first.
    /// Else what is wrong, and what helps.
    pub fn approach(&self, x: &Approach) -> Result<Vec<Patch>, (String, String)> {
        let is_door = |e: &&super::Element| matches!(e.data, ElementData::Door(_));
        let called = |e: &&super::Element| e.name == x.door;
        let mut out: Vec<&super::Element> = Vec::new();
        for e in self.elements.iter().filter(is_door) {
            if self.leads_out(e).is_some() {
                out.push(e);
            }
        }
        let high = |e: &super::Element| {
            let floor = self.level(&e.level).map_or(0.0, |l| l.elevation);
            self.leads_out(e)
                .map_or(Mm::MAX, |(at, _)| (floor - self.earth(at)).abs())
        };
        let own = out.iter().filter(|e| called(e));
        let Some(e) = own.min_by(|a, b| high(a).total_cmp(&high(b))) else {
            let msg = match self.elements.iter().filter(is_door).any(|e| called(&e)) {
                true => format!("the door {} does not lead to the garden", x.door),
                false => format!("there is no door \"{}\"", x.door),
            };
            let names: Vec<&str> = out.iter().take(6).map(|e| e.name.as_str()).collect();
            let hint = match names.is_empty() {
                true => "a door in an outer wall that faces north, south, east or west".to_string(),
                false => format!("those to the garden: {}", names.join(", ")),
            };
            return Err((msg, hint));
        };
        let none = || {
            (
                "there is no plot".to_string(),
                "site ground 8000".to_string(),
            )
        };
        let (Some((lo, hi)), Some((a, b))) = (self.plot(), extent(&self.grid)) else {
            return Err(none());
        };
        let Some((at, side)) = self.leads_out(e) else {
            return Err(none());
        };
        // from the door to the edge of the plot, and how far the door stands back behind the outer axis
        let (room, back, along) = match side {
            Look::South => (at.y - lo.y, at.y - a.y, at.x - a.x),
            Look::North => (hi.y - at.y, b.y - at.y, at.x - a.x),
            Look::West => (at.x - lo.x, at.x - a.x, at.y - a.y),
            Look::East => (hi.x - at.x, b.x - at.x, at.y - a.y),
        };
        let laid = |from: Mm, deep: Mm| Patch {
            side,
            gap: from - back,
            size: (x.width, deep),
            at: Some(along - x.width / 2.0),
            look: x.look.clone(),
            rim: None,
            depth: None,
            level: None,
            wall: None,
            guard: None,
            ways: Vec::new(),
            region: None,
            path: true,
        };
        let floor = self.level(&e.level).map_or(0.0, |l| l.elevation);
        let rise = floor - self.earth(at);
        if rise.abs() <= 2.0 * SILL {
            return Ok(vec![laid(0.0, room)]);
        }
        let ramp = x.ramp || self.for_people("slope", true).is_some();
        let deep = if ramp { TURNING } else { PORCH };
        // ground that falls is not level beside a path: steps go on to the street
        let falls = self.site.ground.as_ref().is_some_and(|g| g.falls.is_some());
        let way = Way {
            side,
            kind: if ramp { Descent::Ramp } else { Descent::Steps },
            width: Some(x.width),
            at: None,
            to_street: falls,
        };
        let mut porch = laid(0.0, deep);
        porch.level = Some(floor - SILL);
        porch.ways = vec![way];
        let path = self.path(&porch, &porch.ways[0]).map_err(|why| {
            let hint = "more ground on this side, a floor nearer to the ground, or another door";
            (format!("the path to {}: {why}", x.door), hint.to_string())
        })?;
        let from = deep + path.reach();
        let mut all = vec![porch];
        if !falls && room - from > 50.0 {
            all.push(laid(from, room - from));
        }
        Ok(all)
    }

    /// Paving for people that comes from a street and ends at a wall, where no other leads to a door: its
    /// number, the nearest door on that side and how far beside it stands.
    pub fn astray(&self) -> Option<(usize, String, Mm)> {
        let (a, b) = self.plot()?;
        let is_door = |e: &&super::Element| matches!(e.data, ElementData::Door(_));
        let doors = self.elements.iter().filter(is_door);
        let doors = doors.filter_map(|e| Some((e, self.leads_out(e)?)));
        let doors: Vec<_> = doors
            .filter(|(e, (at, _))| {
                let floor = self.level(&e.level).map_or(0.0, |l| l.elevation);
                (floor - self.earth(*at)).abs() <= NEAR
            })
            .collect();
        let mut first = None;
        for (i, x) in self.site.patches.iter().enumerate() {
            let street = self.site.streets.iter().any(|s| s.side == x.side);
            let walked = street && x.rim.is_none() && x.gap < 500.0 && x.size.0 <= DRIVEN;
            let (true, Some((c, d))) = (walked, self.patch(x)) else {
                continue;
            };
            let (out, on, flat) = match x.side {
                Look::South => (c.y - a.y, (c.x, d.x), true),
                Look::North => (b.y - d.y, (c.x, d.x), true),
                Look::West => (c.x - a.x, (c.y, d.y), false),
                Look::East => (b.x - d.x, (c.y, d.y), false),
            };
            if out > 500.0 {
                continue;
            }
            let here = doors.iter().filter(|(_, (_, l))| *l == x.side);
            let beside = here.map(|(e, (at, _))| {
                let v = if flat { at.x } else { at.y };
                (&e.name, (on.0 - v).max(v - on.1).max(0.0))
            });
            let Some((door, far)) = beside.min_by(|x, y| x.1.total_cmp(&y.1)) else {
                continue;
            };
            if far < 1.0 {
                return None;
            }
            first = first.or(Some((i, door.clone(), far)));
        }
        first
    }

    /// Paving by the house that lies before a part of a door only: its number, the door, how much is without, and
    /// the `at` and the size along the side that go past the whole door.
    pub fn misses(&self) -> Option<(usize, String, Mm, (Mm, Mm))> {
        let (a, _) = extent(&self.grid)?;
        let doors: Vec<_> = (self.elements.iter())
            .filter_map(|e| {
                let ElementData::Door(d) = &e.data else {
                    return None;
                };
                let (at, side) = self.leads_out(e)?;
                let floor = self.level(&e.level).map_or(0.0, |l| l.elevation);
                let near = (floor - self.earth(at)).abs() <= NEAR;
                let half = self.types.door.get(&d.door_type)?.width / 2.0;
                let v = if side.dir().x == 0.0 {
                    at.x - a.x
                } else {
                    at.y - a.y
                };
                near.then(|| (e.name.clone(), side, v - half, v + half))
            })
            .collect();
        for (i, x) in self.site.patches.iter().enumerate() {
            let (true, Some((c, d))) = (x.rim.is_none() && x.gap < 300.0, self.patch(x)) else {
                continue;
            };
            let (lo, hi) = match x.side.dir().x == 0.0 {
                true => (c.x - a.x, d.x - a.x),
                false => (c.y - a.y, d.y - a.y),
            };
            for (name, side, s, e) in &doors {
                let on = hi.min(*e) - lo.max(*s);
                let without = e - s - on;
                if *side == x.side && on > 1.0 && without > PART {
                    let from = lo.min(*s);
                    return Some((i, name.clone(), without, (from, hi.max(*e) - from)));
                }
            }
        }
        None
    }

    /// Where a door to the garden stands on the line of its wall, and the side it leads to.
    pub fn leads_out(&self, e: &super::Element) -> Option<(Point2, Look)> {
        // across the wall: a room behind, none before
        let (at, both) = self.across(e)?;
        let out = match both {
            [(l, None), (_, Some(_))] | [(_, Some(_)), (l, None)] => l,
            _ => return None,
        };
        Some((at, out))
    }

    /// Where a door stands on the line of a straight wall along an axis, and the room on both sides.
    pub fn across(&self, e: &super::Element) -> Option<(Point2, [Behind; 2])> {
        let ElementData::Door(d) = &e.data else {
            return None;
        };
        let wall = self.elements.iter().find_map(|w| match &w.data {
            ElementData::Wall(x) if w.level == e.level && w.name == d.wall => Some(x),
            _ => None,
        })?;
        if matches!(wall.path, super::WallPath::Arc { .. }) {
            return None;
        }
        let (a, b) = self.wall_endpoints(&wall.path)?;
        let long = (b.x - a.x).hypotenuse(b.y - a.y).max(1e-9);
        let u = Point2::new((b.x - a.x) / long, (b.y - a.y) / long);
        let t = d.at + self.types.door.get(&d.door_type)?.width / 2.0;
        let at = Point2::new(a.x + u.x * t, a.y + u.y * t);
        let room = |l: Look| {
            let q = Point2::new(at.x + l.dir().x * 600.0, at.y + l.dir().y * 600.0);
            self.elements.iter().position(|s| {
                let ElementData::Space(x) = &s.data else {
                    return false;
                };
                let ring: Option<Vec<Point2>> = match s.level == e.level {
                    true => x.boundary.iter().map(|q| self.grid.resolve(q)).collect(),
                    false => None,
                };
                ring.is_some_and(|r| inside(q, &r))
            })
        };
        let first = Look::ALL
            .into_iter()
            .find(|l| (l.dir().x * u.x + l.dir().y * u.y).abs() < 0.01)?;
        Some((at, [first, first.opposite()].map(|l| (l, room(l)))))
    }

    /// The sides of paving with ground beside them; the one to a building close by has none.
    pub fn beside(&self, x: &Patch) -> Vec<Beside> {
        let (Some((c, d)), Some(top)) = (self.patch(x), self.patch_top(x)) else {
            return Vec::new();
        };
        let sides = Look::ALL.into_iter().filter(|s| {
            let (out, own) = (s.dir(), x.side.dir());
            x.gap >= 500.0 || out.x != -own.x || out.y != -own.y
        });
        let of = |side: Look| {
            let ends = match side {
                Look::South => [c, Point2::new(d.x, c.y)],
                Look::North => [Point2::new(c.x, d.y), d],
                Look::West => [c, Point2::new(c.x, d.y)],
                Look::East => [Point2::new(d.x, c.y), d],
            };
            let [a, b] = ends.map(|q| self.earth(q) - top);
            Beside {
                side,
                least: a.min(b),
                most: a.max(b),
            }
        };
        sides.map(of).collect()
    }

    /// How a way of `x` runs, or why it cannot.
    pub fn path(&self, x: &Patch, w: &Way) -> Result<Path, String> {
        let none = || "there is no plot".to_string();
        let (c, d) = self.patch(x).ok_or_else(none)?;
        let (top, plot) = (
            self.patch_top(x).ok_or_else(none)?,
            self.plot().ok_or_else(none)?,
        );
        let name = w.side.name();
        if x.gap < 500.0 && w.side.dir() == Point2::new(-x.side.dir().x, -x.side.dir().y) {
            return Err(format!("the building is in the {name} of the paving"));
        }
        let out = w.side.dir();
        let (corner, along, long) = match w.side {
            Look::South => (c, Point2::new(1.0, 0.0), d.x - c.x),
            Look::North => (Point2::new(c.x, d.y), Point2::new(1.0, 0.0), d.x - c.x),
            Look::West => (c, Point2::new(0.0, 1.0), d.y - c.y),
            Look::East => (Point2::new(d.x, c.y), Point2::new(0.0, 1.0), d.y - c.y),
        };
        let width = w.wide();
        let at = w.at.unwrap_or((long - width) / 2.0);
        if at < -1e-6 || at + width > long + 1e-6 {
            return Err(format!(
                "{width} mm at {at} do not fit on a side of {long} mm"
            ));
        }
        let held = self.beside(x).iter().any(|b| b.side == w.side && b.steps());
        let sill = x.wall.filter(|_| held).unwrap_or(0.0);
        let mut path = Path {
            kind: w.kind,
            corner: Point2::new(corner.x + along.x * at, corner.y + along.y * at),
            along,
            out,
            width,
            sill,
            treads: Vec::new(),
            top,
            end: top,
            risers: 0,
            going: 0.0,
        };
        // to the edge of the plot
        let room = match w.side {
            Look::South => c.y - plot.0.y,
            Look::North => plot.1.y - d.y,
            Look::West => c.x - plot.0.x,
            Look::East => plot.1.x - d.x,
        } - sill;
        let ground = |v: Mm| self.earth(path.point(width / 2.0, sill + v));
        let most = |kind: Kind, what: &str, own: f64| self.limit(kind, what, true).unwrap_or(own);
        let least = |what: &str, own: f64| self.limit(Kind::Stair, what, false).unwrap_or(own);
        let high = |z: Mm| format!("{:+.2}", z / 1000.0).replace("-0.00", "+0.00");
        // where it begins and how high the ground is at the edge of the plot: what one can change
        let ends = || {
            let edge = ground(room);
            format!(
                "it begins at {}, the edge of the plot is at {} m",
                high(top),
                high(edge)
            )
        };
        let far = |by: Mm| format!("reaches {:.0} mm beyond the plot; {}", by.ceil(), ends());
        if w.kind == Descent::Ramp {
            let (long, n) = self.walked(room, w.to_street, top, &ground)?;
            if long > room + 1e-6 {
                return Err(far(long - room));
            }
            path.end = ground(long);
            let rest = self.for_people("landing", false).unwrap_or(REST);
            let leg = (long - (n - 1) as Mm * rest) / n as Mm;
            let up = (path.end - top) / n as Mm;
            let mut from = sill;
            for i in 0..n {
                let z = top + up * i as Mm;
                path.treads.push(Tread {
                    from,
                    to: from + leg,
                    z: (z, z + up),
                });
                from += leg;
                if i + 1 < n {
                    path.treads.push(Tread {
                        from,
                        to: from + rest,
                        z: (z + up, z + up),
                    });
                    from += rest;
                }
            }
            return Ok(path);
        }
        if w.kind == Descent::Drive {
            let k = most(Kind::Ramp, "slope", DRIVE) / 100.0;
            let long = if w.to_street {
                let need = (ground(room) - top).abs() / k;
                if need > room + 1e-6 {
                    return Err(format!(
                        "{:.0} mm of height on {room:.0} mm are steeper than {:.0} percent; {}",
                        (ground(room) - top).abs(),
                        k * 100.0,
                        ends()
                    ));
                }
                room
            } else {
                // both are planes: they meet where the slope has made up for what lies between
                let (h, climb) = (ground(0.0) - top, ground(1.0) - ground(0.0));
                let gain = k - climb * h.signum();
                let long = h.abs() / gain.max(1e-9);
                if long > 200_000.0 {
                    return Err("never meets the ground, which falls or climbs as steeply".into());
                }
                long
            };
            if long > room + 1e-6 {
                return Err(far(long - room));
            }
            path.end = ground(long);
            path.treads = vec![Tread {
                from: sill,
                to: sill + long,
                z: (top, path.end),
            }];
            return Ok(path);
        }
        let riser = most(Kind::Stair, "riser", RISER);
        let going = least("tread", GOING);
        let landing = least("landing", LANDING);
        let flight = (most(Kind::Stair, "flight", FLIGHT as f64) as usize).max(2);
        // treads after the first riser, some of them landings
        let rests = |n: usize| (n - 1) / flight;
        let run = |n: usize| (n - 1 - rests(n)) as Mm * going + rests(n) as Mm * landing;
        let (n, going) = if w.to_street {
            let rise = (ground(room) - top).abs();
            let n = ((rise / riser - 1e-9).ceil() as usize).max(1);
            if run(n) > room + 1e-6 {
                return Err(format!(
                    "{rise:.0} mm of height on {room:.0} mm: {n} steps need {:.0}; {}",
                    run(n),
                    ends()
                ));
            }
            let plain = n - 1 - rests(n);
            let own = (room - rests(n) as Mm * landing) / plain.max(1) as Mm;
            (n, own)
        } else {
            let meets = |n: &usize| (ground(run(*n)) - top).abs() <= riser * *n as Mm + 1e-6;
            let Some(n) = (1..200).find(meets) else {
                return Err("never meets the ground, which falls or climbs as steeply".into());
            };
            if run(n) > room + 1e-6 {
                return Err(far(run(n) - room));
            }
            (n, going)
        };
        let long = match w.to_street {
            true => room,
            false => run(n),
        };
        path.end = ground(long);
        path.risers = n;
        path.going = if n > 1 { going } else { 0.0 };
        let step = (path.end - top) / n as Mm;
        let mut from = sill;
        for i in 1..n {
            let deep = if i % flight == 0 { landing } else { going };
            let z = top + step * i as Mm;
            path.treads.push(Tread {
                from,
                to: from + deep,
                z: (z, z),
            });
            from += deep;
        }
        // one riser at the edge, then level to the street
        if n == 1 && long > 0.0 {
            path.treads.push(Tread {
                from: sill,
                to: sill + long,
                z: (path.end, path.end),
            });
        }
        Ok(path)
    }

    /// What a `rule` for all of a kind sets as the most or the least.
    fn limit(&self, kind: Kind, measure: &str, most: bool) -> Option<f64> {
        let mut own = self.rules.iter().filter(|r| r.types.is_empty());
        let own = own.find(|r| r.kind == kind && r.measure == measure)?;
        if most { own.max } else { own.min }
    }

    /// What a `rule ramp … for people` allows; one for all ramps does not speak of these.
    pub fn for_people(&self, measure: &str, most: bool) -> Option<f64> {
        let mut own = (self.rules.iter()).filter(|r| r.types.iter().any(|t| t == PEOPLE));
        let own = own.find(|r| r.kind == Kind::Ramp && r.measure == measure)?;
        if most { own.max } else { own.min }
    }

    /// How long a ramp for people is down or up from `top`, landings included, and in how many legs.
    fn walked(
        &self,
        room: Mm,
        to_street: bool,
        top: Mm,
        ground: &dyn Fn(Mm) -> Mm,
    ) -> Result<(Mm, usize), String> {
        let k = self.for_people("slope", true).unwrap_or(WALKED) / 100.0;
        let leg = self.for_people("rise", true).unwrap_or(LEG);
        let rest = self.for_people("landing", false).unwrap_or(REST);
        if to_street {
            let up = (ground(room) - top).abs();
            let n = ((up / leg - 1e-9).ceil() as usize).max(1);
            let need = up / k + (n - 1) as Mm * rest;
            return match need > room + 1e-6 {
                true => Err(format!(
                    "{up:.0} mm of height at {:.0} percent take {need:.0} mm, there are {room:.0}",
                    k * 100.0
                )),
                false => Ok((room, n)),
            };
        }
        // both are planes: they meet where the slope has made up for what lies between
        let (h, climb) = (ground(0.0) - top, ground(1.0) - ground(0.0));
        let gain = k - climb * h.signum();
        let meets = (1..=40usize).find_map(|n| {
            let flat = (n - 1) as Mm * rest;
            let long = (h.abs() + k * flat) / gain.max(1e-9);
            (k * (long - flat) <= n as Mm * leg + 1e-6).then_some((long, n))
        });
        let none = || "never meets the ground, which falls or climbs as steeply".to_string();
        meets.filter(|m| m.0 <= 200_000.0).ok_or_else(none)
    }

    /// Lowest and highest ground of the plot.
    pub fn earth_ends(&self) -> (Mm, Mm) {
        let all = self.plot().map(|(a, b)| (self.earth(a), self.earth(b)));
        let (x, y) = all.unwrap_or((self.earth(Point2::default()), self.earth(Point2::default())));
        (x.min(y), x.max(y))
    }

    /// Where ground that falls has its given height, and how much it climbs per millimetre to the
    /// east and to the north; `None` for level ground.
    pub fn lie(&self) -> Option<(Point2, Point2)> {
        let f = self.site.ground.as_ref()?.falls?;
        let ((a, b), (c, d)) = (self.plot()?, extent(&self.grid)?);
        let way = f.to.dir();
        let deep = way.x.abs() * (b.x - a.x) + way.y.abs() * (b.y - a.y);
        let k = f.by / deep.max(1.0);
        let at = Point2::new(
            if way.x < 0.0 { d.x } else { c.x },
            if way.y < 0.0 { d.y } else { c.y },
        );
        Some((at, Point2::new(-way.x * k, -way.y * k)))
    }

    /// South-west and north-east corner of a pool, without its rim, or of paving.
    pub fn patch(&self, x: &Patch) -> Option<(Point2, Point2)> {
        x.place(&self.grid)
    }
}

impl Site {
    pub(crate) fn plot(&self, grid: &Grid) -> Option<(Point2, Point2)> {
        let g = self.ground.as_ref()?;
        let (a, b) = extent(grid)?;
        let m = |l: Look| g.margins[l as usize];
        Some((
            Point2::new(a.x - m(Look::West), a.y - m(Look::South)),
            Point2::new(b.x + m(Look::East), b.y + m(Look::North)),
        ))
    }
}

impl Patch {
    pub(crate) fn place(&self, grid: &Grid) -> Option<(Point2, Point2)> {
        let (a, b) = extent(grid)?;
        let (along, deep) = self.size;
        let start = |lo: Mm, hi: Mm| self.at.map_or((lo + hi - along) / 2.0, |at| lo + at);
        let (u, v) = (start(a.x, b.x), start(a.y, b.y));
        let (from, size) = match self.side {
            Look::South => (Point2::new(u, a.y - self.gap - deep), (along, deep)),
            Look::North => (Point2::new(u, b.y + self.gap), (along, deep)),
            Look::West => (Point2::new(a.x - self.gap - deep, v), (deep, along)),
            Look::East => (Point2::new(b.x + self.gap, v), (deep, along)),
        };
        Some((from, Point2::new(from.x + size.0, from.y + size.1)))
    }
}

/// A point in a ring, by the edges a ray to the east crosses.
fn inside(q: Point2, ring: &[Point2]) -> bool {
    let next = ring.iter().cycle().skip(1);
    let cut = ring.iter().zip(next).filter(|(a, b)| {
        (a.y > q.y) != (b.y > q.y) && q.x < a.x + (b.x - a.x) * (q.y - a.y) / (b.y - a.y)
    });
    cut.count() % 2 == 1
}

/// South-west and north-east corner of the grid.
fn extent(grid: &Grid) -> Option<(Point2, Point2)> {
    let ends = |v: &[f64]| {
        let v = v.iter().copied();
        let ends = v.fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(x), b.max(x)));
        (ends.0 <= ends.1).then_some(ends)
    };
    let of = |v: &[super::Axis]| v.iter().map(|a| a.position).collect::<Vec<_>>();
    let (mut x, mut y) = (of(&grid.x), of(&grid.y));
    if x.is_empty() || y.is_empty() {
        return None;
    }
    // parts at an angle by the corners of their axes
    for t in &grid.turned {
        for u in &t.x {
            for v in &t.y {
                let q = t.place(Point2::new(u.position, v.position));
                x.push(q.x);
                y.push(q.y);
            }
        }
    }
    let ((x0, x1), (y0, y1)) = (ends(&x)?, ends(&y)?);
    Some((Point2::new(x0, y0), Point2::new(x1, y1)))
}

#[cfg(test)]
mod approaches {
    use super::*;
    use crate::resolve::{MemLoader, load};

    /// 6 x 5 m with a door in the north, 1 m wide, its middle 3 m from the west; the street is there.
    fn of(floor: f64, lines: &str) -> (Option<Project>, Vec<crate::diag::Diagnostic>) {
        let src = format!(
            "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\nsite street north width 7000\n\
             site ground 8000 at {}\n{lines}\ntype slab S thickness 200 material concrete\n\
             type wall W thickness 200 material masonry\ntype door D size 1000x2200\ntemplate t\n  \
             slab S within A/1 .. B/2\n  wall W along *\n  door D on 2 between A and B at 2500 as entry\n  \
             space living within A/1 .. B/2 as all\n",
            -floor
        );
        let l = MemLoader([("t.bimowl".to_string(), src)].into());
        load("t.bimowl", &l)
    }

    type Laid = (Mm, (Mm, Mm), Option<Mm>, Option<Mm>);

    fn laid(floor: f64, lines: &str) -> Vec<Laid> {
        let (p, d) = of(floor, lines);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        let all = p.site.patches.iter();
        all.map(|x| (x.gap, x.size, x.at, x.level)).collect()
    }

    #[test]
    fn a_path_goes_from_the_street_to_its_door() {
        // level with the ground: one piece
        let flat = laid(20.0, "site path to entry");
        assert_eq!(flat, [(0.0, (1400.0, 8000.0), Some(2300.0), None)]);
        // 150 up: a place before the door, one riser of 130, and the path
        let up = laid(150.0, "site path to entry width 2000");
        let porch = (0.0, (2000.0, 1200.0), Some(2000.0), Some(-20.0));
        assert_eq!(up, [porch, (1200.0, (2000.0, 6800.0), Some(2000.0), None)]);
        // a ramp of its own accord where people on wheels are asked for
        let long = |lines: &str| laid(150.0, lines)[1].0;
        let asked = long("rule ramp slope max 6 for people\nsite path to entry");
        assert!(asked > 3600.0, "{asked}");
        assert!(long("site path to entry ramp") > 2500.0);
    }

    #[test]
    fn a_door_is_named_that_leads_out() {
        let said = |line: &str| {
            of(0.0, line)
                .1
                .iter()
                .map(ToString::to_string)
                .collect::<String>()
        };
        let d = said("site path to front");
        assert!(
            d.contains("no door \"front\"") && d.contains("to the garden: entry"),
            "{d}"
        );
    }

    #[test]
    fn a_path_that_ends_at_a_wall_is_told() {
        let told = |line: &str| {
            let (_, d) = of(0.0, line);
            d.iter()
                .find(|d| d.code == "W0639")
                .map(|d| d.message.clone())
        };
        let d = told("site paving north size 1500x8000 at 4500").unwrap();
        assert!(d.contains("the door entry is 1.5 m beside it"), "{d}");
        assert_eq!(told("site paving north size 1500x8000 at 2000"), None);
        // a terrace, a drive, and a second path beside the right one are no mistake
        assert_eq!(told("site paving north size 1500x3000 at 4500"), None);
        assert_eq!(told("site paving north size 3000x8000 at 4500"), None);
        let two = "site paving north size 1500x8000 at 4500\nsite path to entry";
        assert_eq!(told(two), None);
    }

    #[test]
    fn paving_before_a_part_of_a_door_is_told() {
        let told = |line: &str| {
            let (_, d) = of(0.0, line);
            d.into_iter().find(|d| d.code == "W0640")
        };
        // the door is from 2500 to 3500
        let d = told("site paving north size 3000x2000 at 0").unwrap();
        assert!(d.message.contains("door entry only: 0.5 m"), "{d}");
        assert!(d.to_string().contains("`size 3500x2000 at 0`"), "{d}");
        assert!(told("site paving north size 3500x2000 at 0").is_none());
        assert!(told("site paving north size 3000x2000").is_none());
        assert!(told("site paving north gap 2000 size 3000x2000 at 0").is_none());
    }
}
