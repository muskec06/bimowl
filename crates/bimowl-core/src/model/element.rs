// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Building elements. Each belongs to one level, has a name unique within its level and kind,
//! and refers to its type and host by name.

use super::{Anchor, ElementId, Mm};
use std::fmt;

/// Element kind; its name is the middle part of an element ID (`L03/column/C-2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    Wall,
    Slab,
    Column,
    Beam,
    Opening,
    Door,
    Window,
    Space,
    Stair,
    Railing,
    Ramp,
    Parking,
    Duct,
    Pipe,
    Tray,
    /// Furniture and sanitary ware.
    Piece,
    /// The car of a lift, at the foot of its shaft.
    Lift,
    /// What spreads a load on the soil: a pad, a strip or a raft.
    Footing,
    /// Gutters and downpipes: where the water of a roof goes.
    Drain,
    /// Found, never written: what leads from a board to sockets and lights.
    Cable,
    /// Found, never written: a light with a type of lamp.
    Lamp,
}

impl Kind {
    pub const ALL: [Kind; 21] = [
        Kind::Wall,
        Kind::Slab,
        Kind::Column,
        Kind::Beam,
        Kind::Opening,
        Kind::Door,
        Kind::Window,
        Kind::Space,
        Kind::Stair,
        Kind::Railing,
        Kind::Ramp,
        Kind::Parking,
        Kind::Duct,
        Kind::Pipe,
        Kind::Tray,
        Kind::Piece,
        Kind::Lift,
        Kind::Footing,
        Kind::Drain,
        Kind::Cable,
        Kind::Lamp,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Wall => "wall",
            Kind::Slab => "slab",
            Kind::Column => "column",
            Kind::Beam => "beam",
            Kind::Opening => "opening",
            Kind::Door => "door",
            Kind::Window => "window",
            Kind::Space => "space",
            Kind::Stair => "stair",
            Kind::Railing => "railing",
            Kind::Ramp => "ramp",
            Kind::Parking => "parking",
            Kind::Duct => "duct",
            Kind::Pipe => "pipe",
            Kind::Tray => "tray",
            Kind::Piece => "piece",
            Kind::Lift => "lift",
            Kind::Footing => "footing",
            Kind::Drain => "drain",
            Kind::Cable => "cable",
            Kind::Lamp => "lamp",
        }
    }

    /// A duct, pipe or cable tray.
    pub fn is_run(self) -> bool {
        matches!(self, Kind::Duct | Kind::Pipe | Kind::Tray)
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.as_str() == s)
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Where a wall runs, in grid terms.
#[derive(Debug, Clone, PartialEq)]
pub enum WallPath {
    /// Along a named axis between two crossing axes (`wall W20 along 1 from A to F`).
    /// `offset` moves the wall perpendicular to the axis (+x for x axes, +y for y axes).
    Along {
        axis: String,
        from: String,
        to: String,
        offset: Mm,
    },
    /// Straight from one anchor to another (core walls, partitions off the grid).
    Between { start: Anchor, end: Anchor },
    /// From one anchor to another on an arc; its middle is `rise` to the right of the straight
    /// way, to the left if negative.
    Arc {
        start: Anchor,
        end: Anchor,
        rise: Mm,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Wall {
    pub wall_type: String,
    pub path: WallPath,
    /// `None`: up to the next level.
    pub height: Option<Mm>,
    /// Up to the roof slab that falls over it, instead of a height.
    pub under: bool,
    /// How far its head is to the right of its line, seen along its way; below 0 to the left.
    pub lean: Mm,
    /// The slab of the dormer it is the front or a cheek of: it stands on the roof below that.
    pub dormer: Option<String>,
}

/// How a roof slab falls. It sits on its level: that is where its underside is at the lowest
/// side of its outline.
#[derive(Debug, Clone, PartialEq)]
pub struct Pitch {
    /// Fall by 100 along the plan.
    pub percent: f64,
    /// Sides it falls to: one for a single pitch, two for a gable, four for a hipped roof.
    pub to: Vec<super::Look>,
    /// How far it goes on past its outline, all round.
    pub eaves: Mm,
    /// It is round instead: `percent` is 0 and `to` empty.
    pub curve: Option<Curve>,
}

/// A roof that is round above its outline.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Curve {
    /// A barrel so high at its crown, which runs along x or along y.
    Vault { rise: Mm, along_x: bool },
    /// Round to all sides, over the middle of the outline.
    Dome { rise: Mm },
}

impl Curve {
    pub fn rise(self) -> Mm {
        match self {
            Curve::Vault { rise, .. } | Curve::Dome { rise } => rise,
        }
    }
}

impl std::fmt::Display for Curve {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Curve::Dome { rise } => write!(f, "dome {rise}"),
            Curve::Vault { rise, along_x } => {
                write!(f, "vault {rise} along {}", if *along_x { "x" } else { "y" })
            }
        }
    }
}

/// Floor slab; its top is at the level elevation. Voids are [`Opening`]s hosted on the slab.
#[derive(Debug, Clone, PartialEq)]
pub struct Slab {
    pub slab_type: String,
    /// Closed polygon, at least three anchors, in order.
    pub boundary: Vec<Anchor>,
    /// Outside the facade: not a floor of the building.
    pub balcony: bool,
    pub pitch: Option<Pitch>,
    /// The roof of a dormer.
    pub dormer: Option<super::dormer::Dormer>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    pub column_type: String,
    pub at: Anchor,
    /// Plan rotation in degrees, counter-clockwise.
    pub rotation: f64,
    /// `None`: up to the next level.
    pub height: Option<Mm>,
    /// How far the head is beside the foot, east and north; zero: upright.
    pub lean: super::Point2,
}

/// Beam between two anchors. Its level is the level it carries; its top sits at the level
/// elevation plus `top_offset` (normally 0 or negative).
#[derive(Debug, Clone, PartialEq)]
pub struct Beam {
    pub beam_type: String,
    pub start: Anchor,
    pub end: Anchor,
    pub top_offset: Mm,
    /// How far its middle is to the right of the straight way, on an arc; 0: straight.
    pub rise: Mm,
}

/// What an opening cuts.
#[derive(Debug, Clone, PartialEq)]
pub enum OpeningHost {
    /// Rectangular hole in a wall of the same level; `at` is measured along the wall from its
    /// start to the near edge of the hole.
    Wall {
        wall: String,
        at: Mm,
        width: Mm,
        height: Mm,
        sill: Mm,
    },
    /// Void in a slab of the same level (shafts, stair wells, atria).
    Slab { slab: String, boundary: Vec<Anchor> },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Opening {
    pub host: OpeningHost,
}

/// Door in a wall of the same level; `at` is measured along the wall from its start to the
/// near jamb.
#[derive(Debug, Clone, PartialEq)]
pub struct Door {
    pub door_type: String,
    pub wall: String,
    pub at: Mm,
    /// A point beside it, on the side its leaf opens to, if the model names it.
    pub into: Option<super::Point2>,
    /// The jamb its leaf hangs on, on the line of the wall, if the model names it.
    pub hinge: Option<super::Point2>,
}

/// Where a skylight lies: in the plane of a slab of its level, its middle over a point.
#[derive(Debug, Clone, PartialEq)]
pub struct Lies {
    pub slab: String,
    pub at: Anchor,
}

/// Window in a wall of the same level; `at` as for [`Door`]. A skylight has no wall.
#[derive(Debug, Clone, PartialEq)]
pub struct Window {
    pub window_type: String,
    pub wall: String,
    pub at: Mm,
    /// `None`: the type's sill.
    pub sill: Option<Mm>,
    /// Start and end of a ribbon that goes round the corner there and holds its post: whether the
    /// other wall is to the left.
    pub corner: [Option<bool>; 2],
    pub lies: Option<Lies>,
}

/// A room or zone bounded by a polygon of anchors.
#[derive(Debug, Clone, PartialEq)]
pub struct Space {
    pub usage: String,
    pub boundary: Vec<Anchor>,
    /// From a `massing` line: a whole use on a level nobody has laid out yet.
    pub massing: bool,
}

/// A stair from this level up to `to_level`; `start`→`end` is the walking line of its first
/// flight, the only one without `back`.
#[derive(Debug, Clone, PartialEq)]
pub struct Stair {
    /// Empty: nothing is said of what it is made of.
    pub stair_type: String,
    pub start: Anchor,
    pub end: Anchor,
    pub width: Mm,
    pub to_level: String,
    pub back: Option<Back>,
    /// Steps are no higher than this.
    pub riser: Mm,
}

/// The second flight of a stair, as wide as the first one: from the landing back beside it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Back {
    /// How far its walking line is to the right of the first one; below 0 to the left.
    pub beside: Mm,
    /// Depth of the landing; it goes across both flights.
    pub landing: Mm,
}

impl Stair {
    /// Steps are no higher than this unless the model says so.
    pub const MAX_RISER: Mm = 175.0;

    /// How many steps of at most `riser` it takes.
    pub fn risers(rise: Mm, riser: Mm) -> usize {
        (rise / riser - 1e-9).ceil().max(1.0) as usize
    }

    /// Risers of the flight up to the landing: half of them, the odd one too.
    pub fn first(risers: usize) -> usize {
        risers.div_ceil(2)
    }
}

/// One slope for cars or people from this level up to `to_level`; `start`→`end` is its centre
/// line, straight or an arc, on the finished floor at both ends.
#[derive(Debug, Clone, PartialEq)]
pub struct Ramp {
    pub start: Anchor,
    pub end: Anchor,
    /// How far the middle of an arc is to the right of the straight way; 0 for a straight ramp.
    pub rise: Mm,
    pub width: Mm,
    /// Of the leaning slab, measured upright.
    pub thickness: Mm,
    /// So long it climbs only half as steep at both ends, for the belly of a car; 0: nowhere.
    pub ease: Mm,
    /// One for people, not for cars.
    pub people: Option<Legs>,
    pub to_level: String,
}

impl Ramp {
    pub fn grade(&self, length: Mm, up: Mm) -> Grade {
        Grade {
            length,
            up,
            ease: self.ease,
            legs: self.people,
        }
    }
}

/// The landings of a ramp for people: it climbs in so many legs, with a level stretch between two.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Legs {
    pub n: usize,
    pub rest: Mm,
}

impl Legs {
    /// What the landings take.
    pub fn flat(self) -> Mm {
        self.n.saturating_sub(1) as Mm * self.rest
    }
}

/// How a ramp of this length climbs `up`: with an ease at both ends, or in legs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grade {
    pub length: Mm,
    pub up: Mm,
    pub ease: Mm,
    pub legs: Option<Legs>,
}

impl Grade {
    /// What its landings take.
    pub fn flat(&self) -> Mm {
        self.legs.map_or(0.0, Legs::flat)
    }

    /// Rise per millimetre where it is steepest.
    pub fn steep(&self) -> f64 {
        self.up / (self.length - self.ease - self.flat()).max(1e-9)
    }

    /// How high it is after `u`.
    pub fn height(&self, u: Mm) -> Mm {
        let (steep, ease) = (self.steep(), self.ease);
        if let Some(l) = self.legs.filter(|l| l.n > 1) {
            let leg = (self.length - l.flat()) / l.n as Mm;
            let done = (u / (leg + l.rest)).floor().clamp(0.0, l.n as Mm - 1.0);
            return (done * leg + (u - done * (leg + l.rest)).min(leg)) * steep;
        }
        if u < ease {
            steep / 2.0 * u
        } else if u > self.length - ease {
            self.up - steep / 2.0 * (self.length - u)
        } else {
            steep * (u - ease / 2.0)
        }
    }

    /// Where its slope changes on the way.
    pub fn breaks(&self) -> Vec<Mm> {
        if let Some(l) = self.legs {
            let leg = (self.length - l.flat()) / l.n.max(1) as Mm;
            let at = |i: usize| i as Mm * (leg + l.rest);
            return (1..l.n).flat_map(|i| [at(i) - l.rest, at(i)]).collect();
        }
        match self.ease > 0.0 {
            true => vec![self.ease, self.length - self.ease],
            false => Vec::new(),
        }
    }
}

/// A row of parking bays side by side along a line, open to an aisle on one side. How many
/// there are follows from what stands in the way.
#[derive(Debug, Clone, PartialEq)]
pub struct Parking {
    /// The back of the bays.
    pub path: WallPath,
    /// Where the aisle is, seen from the bays.
    pub aisle: super::Look,
    pub aisle_width: Mm,
    /// Width and depth of a bay.
    pub bay: (Mm, Mm),
}

/// Guard rail standing on the floor of its level; its height comes from the type.
#[derive(Debug, Clone, PartialEq)]
pub struct Railing {
    pub railing_type: String,
    pub path: WallPath,
    /// What it stands on, over its level, at both ends of its path; `None`: the floor.
    pub foot: Option<[Mm; 2]>,
}

/// What a run keeps close to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hang {
    /// Its top under the lowest slab over its way.
    UnderSlab,
    /// Its top under the lowest beam or slab over its way.
    UnderBeams,
    /// Its foot over the highest ceiling of the rooms it passes.
    AboveCeiling,
}

/// A duct, pipe or cable tray: one level piece of a system, on the level whose rooms it serves.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    /// Duct, pipe or tray.
    pub kind: Kind,
    pub run_type: String,
    /// Centre lines of its straight pieces, each from the end of another.
    pub pieces: Vec<WallPath>,
    /// The shaft it comes from, if it is placed by rooms.
    pub shaft: Option<String>,
    pub hang: Hang,
    /// Between the run and what it keeps close to.
    pub gap: Mm,
}

/// Where a piece stands in its room; other pieces go by the name of the element.
#[derive(Debug, Clone, PartialEq)]
pub enum Place {
    /// Its back to the wall on that side, in the middle or this far from an end.
    On {
        side: super::Look,
        from: Option<(super::Look, Mm)>,
    },
    /// The same, as long as the wall.
    Along { side: super::Look },
    /// In the middle of the room, its front to that side.
    Centre { look: super::Look },
    /// In front of another piece; a seat looks at it.
    Before { of: String },
    /// Next to another piece: on that side, or one of a pair to its left (0) and right (1).
    Beside {
        of: String,
        side: Option<super::Look>,
        nth: u32,
    },
    /// One of `count` round a table.
    Around { of: String, nth: u32, count: u32 },
    /// One of `count` on the other side of a desk, facing who sits at it.
    Across { of: String, nth: u32, count: u32 },
    /// One of `count` spread evenly over the floor in islands of `by`, back to back in two rows.
    Spread {
        nth: u32,
        count: u32,
        by: u32,
        /// The front of every first; `None`: the way that leaves the widest ways between them.
        look: Option<super::Look>,
    },
    /// Over the middle of another piece, such as a lamp over a table.
    Over { of: String },
    /// Under a window of its level: at the wall, below the middle of the sill.
    Under { window: String },
    /// Where a file from elsewhere has it; no line of a model says so.
    Free(Spot),
}

/// The floor a piece from a file takes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    /// Middle of its back.
    pub back: super::Point2,
    /// The way it looks.
    pub front: super::Point2,
    pub width: Mm,
    /// The short arm of one that turns a corner is at its left hand.
    pub left: bool,
    /// How far over the floor it begins, more than is usual for it.
    pub up: Mm,
}

impl Place {
    /// The piece it goes by.
    pub fn of(&self) -> Option<&str> {
        match self {
            Place::Before { of }
            | Place::Beside { of, .. }
            | Place::Around { of, .. }
            | Place::Across { of, .. }
            | Place::Over { of } => Some(of),
            _ => None,
        }
    }
}

/// A piece of furniture or sanitary ware on the floor of a room.
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub piece_type: String,
    /// Name of the space on its level.
    pub room: String,
    pub place: Place,
    /// To the wall or the piece it goes by; else what is usual.
    pub gap: Option<Mm>,
}

/// A lift: one car in a shaft. It stands on the lowest level it serves; the doors to it are doors
/// of their own on every level, with its name.
#[derive(Debug, Clone, PartialEq)]
pub struct Lift {
    pub lift_type: String,
    pub shaft: String,
    /// The car in plan from inside; the edge from the first point to the second is its door side.
    pub car: Vec<Anchor>,
    /// Levels of the shaft it passes without a door, as the model says.
    pub passes: Vec<String>,
}

/// Where a footing lies.
#[derive(Debug, Clone, PartialEq)]
pub enum Base {
    /// Under a column, turned as that is, in degrees.
    Pad { at: Anchor, rotation: f64 },
    /// Along the line of a wall.
    Strip(WallPath),
    /// A plate of its own outline.
    Raft(Vec<Anchor>),
}

/// A foundation. It belongs to the level of what stands on it; its top is that level, or the
/// underside of the slab there.
#[derive(Debug, Clone, PartialEq)]
pub struct Footing {
    pub footing_type: String,
    pub base: Base,
    /// The column or wall of its level that it is under.
    pub under: Option<(Kind, String)>,
    /// How far the underside is below the level; `None`: right under the floor. What stands on it
    /// goes down to it.
    pub deep: Option<Mm>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ElementData {
    Wall(Wall),
    Slab(Slab),
    Column(Column),
    Beam(Beam),
    Opening(Opening),
    Door(Door),
    Window(Window),
    Space(Space),
    Stair(Stair),
    Railing(Railing),
    Ramp(Ramp),
    Parking(Parking),
    Run(Run),
    Piece(Piece),
    Lift(Lift),
    Footing(Footing),
    Drain(super::Drain),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Element {
    pub level: String,
    /// Unique within level and kind; must not contain `/`.
    pub name: String,
    pub data: ElementData,
    /// Edges of its boundary that are arcs; `from` counts its points.
    pub arcs: Vec<super::ArcEdge>,
}

impl Element {
    pub fn kind(&self) -> Kind {
        match &self.data {
            ElementData::Wall(_) => Kind::Wall,
            ElementData::Slab(_) => Kind::Slab,
            ElementData::Column(_) => Kind::Column,
            ElementData::Beam(_) => Kind::Beam,
            ElementData::Opening(_) => Kind::Opening,
            ElementData::Door(_) => Kind::Door,
            ElementData::Window(_) => Kind::Window,
            ElementData::Space(_) => Kind::Space,
            ElementData::Stair(_) => Kind::Stair,
            ElementData::Railing(_) => Kind::Railing,
            ElementData::Ramp(_) => Kind::Ramp,
            ElementData::Parking(_) => Kind::Parking,
            ElementData::Run(r) => r.kind,
            ElementData::Piece(_) => Kind::Piece,
            ElementData::Lift(_) => Kind::Lift,
            ElementData::Footing(_) => Kind::Footing,
            ElementData::Drain(_) => Kind::Drain,
        }
    }

    /// Stable ID from the element's path (D-011).
    pub fn id(&self) -> ElementId {
        ElementId::new(&self.level, self.kind(), &self.name)
    }

    /// Name of the element's type, for kinds that have one.
    pub fn type_name(&self) -> Option<&str> {
        match &self.data {
            ElementData::Wall(w) => Some(&w.wall_type),
            ElementData::Slab(s) => Some(&s.slab_type),
            ElementData::Column(c) => Some(&c.column_type),
            ElementData::Beam(b) => Some(&b.beam_type),
            ElementData::Door(d) => Some(&d.door_type),
            ElementData::Window(w) => Some(&w.window_type),
            ElementData::Railing(r) => Some(&r.railing_type),
            ElementData::Run(r) => Some(&r.run_type),
            ElementData::Piece(x) => Some(&x.piece_type),
            ElementData::Lift(x) => Some(&x.lift_type),
            ElementData::Footing(x) => Some(&x.footing_type),
            ElementData::Drain(x) => Some(&x.drain_type),
            ElementData::Opening(_)
            | ElementData::Space(_)
            | ElementData::Ramp(_)
            | ElementData::Parking(_) => None,
            ElementData::Stair(x) => Some(x.stair_type.as_str()).filter(|t| !t.is_empty()),
        }
    }
}
