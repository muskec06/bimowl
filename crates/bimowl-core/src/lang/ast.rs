// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Syntax tree of a `.bimowl` file. `Display` prints the canonical form of each statement,
//! which the golden tests compare and a later `bimowl fmt` can reuse.

use crate::model::{
    AxisDir, Compass, Curve, Edging, Finish, Ground, Hang, Kind, Layer, Lens, Lights, Look, Mood,
    Neighbour, Patch, Per, Place, RoomFinish, Street, Trees,
};
use std::fmt::{self, Display, Formatter};

/// 1-based source location.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Span {
    pub line: u32,
    pub col: u32,
}

/// A name as written, with its location (axis, level, type, element or template name).
#[derive(Debug, Clone, PartialEq)]
pub struct Name {
    pub text: String,
    pub span: Span,
}

impl Name {
    /// Whether an element of this name is meant: `core` also means `core.1`, and `gua*` all that begin so.
    pub fn means(&self, name: &str) -> bool {
        match self.text.strip_suffix('*') {
            Some(begin) => name.starts_with(begin),
            None => name
                .strip_prefix(&self.text)
                .is_some_and(|r| r.is_empty() || r.starts_with('.')),
        }
    }
}

/// One item of a name list: `A`, `A..F` or `*`.
#[derive(Debug, Clone, PartialEq)]
pub enum NameItem {
    One(Name),
    Range(Name, Name),
    All(Span),
}

/// Points of a named region: corners, side middles and the centre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Corner {
    SW,
    S,
    SE,
    E,
    NE,
    N,
    NW,
    W,
    C,
}

impl Corner {
    /// Round the region from the south-west, anticlockwise like the grid; the centre last.
    pub const ALL: [(Corner, &str); 9] = [
        (Corner::SW, "sw"),
        (Corner::S, "s"),
        (Corner::SE, "se"),
        (Corner::E, "e"),
        (Corner::NE, "ne"),
        (Corner::N, "n"),
        (Corner::NW, "nw"),
        (Corner::W, "w"),
        (Corner::C, "c"),
    ];
}

/// The sides of a flight that have a guard, as one climbs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Guarded {
    Left,
    Right,
    Both,
}

impl Guarded {
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "left" => Some(Guarded::Left),
            "right" => Some(Guarded::Right),
            "both" => Some(Guarded::Both),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Guarded::Left => "left",
            Guarded::Right => "right",
            Guarded::Both => "both",
        }
    }
}

/// A side of a region.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    West,
    East,
    South,
    North,
}

impl Side {
    pub const ALL: [(Side, &str); 4] = [
        (Side::West, "west"),
        (Side::East, "east"),
        (Side::South, "south"),
        (Side::North, "north"),
    ];
}

/// What a region starts from: `within A/1 .. B/2` or `of core`.
#[derive(Debug, Clone, PartialEq)]
pub enum RegionBase {
    Within(Box<(AnchorPat, AnchorPat)>),
    Of(Name),
}

#[derive(Debug, Clone, PartialEq)]
pub enum PointPat {
    /// `x/y`: `A/1`, `*/*`, `B..E/2`
    Grid(NameItem, NameItem),
    /// `core.sw`
    Region(Name, Corner),
}

/// A place on the plan with an optional offset: `A/1`, `*/*`, `C/3+(400,-400)`, `core.sw`.
#[derive(Debug, Clone, PartialEq)]
pub struct AnchorPat {
    pub at: PointPat,
    pub offset: Option<(f64, f64)>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Spacing {
    /// `every 7500 [from 0]`
    Every { step: f64, from: f64 },
    /// `at 0 7500 16000`
    At(Vec<f64>),
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct File {
    pub stmts: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stmt {
    pub span: Span,
    pub kind: StmtKind,
}

/// Where a shot stands, as written.
#[derive(Debug, Clone, PartialEq)]
pub enum StandPat {
    Around {
        from: Compass,
        distance: Option<f64>,
    },
    /// Element id of a space.
    Room { space: Name, look: Compass },
    /// The same, seen from a door on its level.
    Door { space: Name, door: Name },
    Grid {
        at: AnchorPat,
        level: Name,
        look: Compass,
    },
}

/// One line about the site.
#[derive(Debug, Clone, PartialEq)]
pub enum SiteStmt {
    /// `site climate 3`
    Climate(u8),
    /// `site pit room 800 [slope 60 degrees]`
    Pit(crate::model::Pit),
    /// `site cold -12`: °C outside on the day heating is sized for
    Cold(f64),
    /// `site hot 36`: °C outside in the hottest hour of the day cooling is sized for
    Hot(f64),
    /// `site months -1 1 6 …`: °C outside on the mean of each month, from January
    Months([f64; 12]),
    /// `site sun 45 65 …`: kWh on a square metre of level ground in each month
    Sun([f64; 12]),
    Place(Place),
    Ground(Ground),
    Street(Street),
    Neighbour(Neighbour),
    Patch(Patch),
    Trees(Trees),
    Edging(Edging),
    Lights(Lights),
    /// `site path to entrance width 1400`
    Approach(crate::model::Approach),
}

/// The buildings a rule is for: `from 4 storeys`, `from 21500 high`, `without lift`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct When {
    pub storeys: Option<usize>,
    /// mm from the ground to the eaves
    pub high: Option<u32>,
    pub no_lift: bool,
    /// `in climate 2 to 3`
    pub climate: Option<(u8, u8)>,
}

impl When {
    /// ` from 4 storeys` or ` from 21500 high`
    fn from(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match (self.storeys, self.high) {
            (Some(n), _) => write!(f, " from {n} storeys"),
            (_, Some(h)) => write!(f, " from {h} high"),
            _ => Ok(()),
        }
    }
}

/// What a line `type lamp` says; the rest is in its file, or usual.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LampLine {
    /// As it is written, beside the file with this line.
    pub file: Option<String>,
    pub lumens: Option<f64>,
    pub watts: Option<f64>,
    /// One of [`crate::model::LAMPS`].
    pub shape: Option<&'static str>,
    pub size: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StmtKind {
    Building(String),
    /// `language tr`
    Language(String),
    /// `office "…" logo "mark.svg"`: whose drawings these are.
    Office {
        name: String,
        logo: Option<String>,
    },
    /// `title client "…" by "…" date "…"`: words of the title block, each with its text.
    Title(Vec<(&'static str, String)>),
    /// `board sales modern A1: shot street, plan L00, figures`
    Board {
        name: Name,
        title: Option<String>,
        modern: bool,
        paper: String,
        /// `shot`, `plan`, `home`, `section`, `view` or `figures`, and which one.
        shows: Vec<(Name, Option<Name>)>,
    },
    /// `label living "Lounge"`
    /// `sheets rooms kitchen, L00/bath`: rooms whose walls belong to the set.
    Sheets {
        rooms: Vec<Name>,
    },
    /// `points kitchen, L00/bath: socket on east height 1100, no light`
    Points {
        rooms: Vec<Name>,
        items: Vec<(crate::model::PointItem, Span)>,
    },
    Label {
        usage: Name,
        text: String,
    },
    Import(String),
    /// `let bay = 7500`: the value it had when the file was parsed.
    Let {
        name: Name,
        value: f64,
    },
    /// `look brick colour "9a4b3c" rough 0.9 metal 0 opacity 1`
    Look {
        name: Name,
        finish: Finish,
    },
    /// `style japandi: sofa sage`
    Style {
        name: Name,
        /// A word and its look.
        sets: Vec<(Name, Name)>,
    },
    /// `finish bath, kitchen floor tile walls tile ceiling board drop 400`
    Finish {
        /// Uses, or names of rooms.
        uses: Vec<Name>,
        /// `levels L00`: only there.
        levels: Vec<NameItem>,
        finish: RoomFinish,
    },
    /// `home flat-1, flat-3 type A joins L04..L05`: rooms that are one home, by the words before
    /// their last dot.
    Home {
        names: Vec<Name>,
        /// `home * …`: every home.
        all: bool,
        kind: Option<Name>,
        /// Levels whose rooms of the same name are one home.
        joins: Vec<NameItem>,
    },
    /// `unit shop-1, shop-2`, `unit flat-1 on L01 with store-1`: what one can own by itself, and what goes with it.
    Unit {
        names: Vec<Name>,
        levels: Vec<NameItem>,
        with: Vec<Name>,
    },
    /// `shares 1000 by gross`: the land in parts, shared out by a measure of the units
    Shares {
        of: u32,
        by: crate::model::ShareBy,
    },
    /// `people 10 m2 for office`, `people 30 for classroom`: m² for each person, or persons in each room.
    People {
        each: f64,
        by_area: bool,
        uses: Vec<Name>,
    },
    /// `site ground 8000`, `site street south width 12000`, …
    Site(SiteStmt),
    /// `rule beam span/depth max 14 min 5 for B50`
    Rule {
        kind: Kind,
        measure: &'static str,
        max: Option<f64>,
        min: Option<f64>,
        types: Vec<Name>,
        /// `for one bedroom`: a home needs one like that.
        one: bool,
        /// `on 03-21`: month and day.
        on: Option<(u32, u32)>,
        when: When,
    },
    /// `type lamp SPOT lumens 600 watts 7`
    Lamp {
        name: Name,
        lamp: LampLine,
    },
    /// `conducts masonry 0.33`, in W/mK
    Conducts {
        material: Name,
        value: f64,
    },
    /// `vapour foil sd 100`, `vapour wool 1`
    Vapour {
        material: Name,
        value: crate::model::Vapour,
    },
    /// `demand office air 36 per person`
    Demand {
        uses: Vec<Name>,
        medium: Name,
        each: f64,
        per: Per,
    },
    /// `rule heat wall max 0.4 [for EW] [in climate 2 to 3]`, U in W/m²K
    Heat {
        part: &'static str,
        max: f64,
        types: Vec<Name>,
        when: When,
    },
    /// `rule wall fire min EI 60 [for W20] [between home and others] [from 5 storeys]`
    Part {
        kind: Kind,
        least: crate::model::Asked,
        types: Vec<Name>,
        between: Option<[Vec<Name>; 2]>,
        when: When,
    },
    /// `rule compartment area max 2000 [for office] [from 5 storeys]`, `rule compartment fire min EI 60`
    Compartment {
        of: &'static str,
        max: f64,
        least: Option<crate::model::Fire>,
        uses: Vec<Name>,
        when: When,
    },
    /// `rule exit stair max 60 [for office]`, `rule exit count min 2 from 50 people`, `rule exit apart min 0.5`
    Exit {
        of: &'static str,
        value: f64,
        from: f64,
        uses: Vec<Name>,
        when: When,
    },
    /// Any `rule` with `by "…"`: where it comes from.
    By {
        rule: Box<StmtKind>,
        by: String,
    },
    /// `rules tr`
    Rules(Name),
    /// `needs wc, bath water, drain`
    Needs {
        uses: Vec<Name>,
        media: Vec<Name>,
    },
    /// `rule room shaft max 6000 [for drain]`
    RoomShaft {
        max: f64,
        media: Vec<Name>,
    },
    /// `rule room height min 2500 [for corridor]`
    RoomHeight {
        min: f64,
        uses: Vec<Name>,
    },
    /// `rule room passage min 900 [for corridor]`
    RoomPassage {
        min: f64,
        uses: Vec<Name>,
    },
    /// `rule circuit sockets max 7 [for kitchen]`, `rule circuit cable max 16000`
    Circuit {
        /// `lights` or `sockets`; `cable`: mm from the board to the farthest point.
        of: &'static str,
        max: f64,
        uses: Vec<Name>,
    },
    /// `rule circuit lights min 2`, `rule circuit count min 4 [from 50 m2]`: of a home
    Circuits {
        /// `lights`, or `count` for those of lights and sockets together.
        of: &'static str,
        min: f64,
        /// For homes over so many m² net.
        from: f64,
        /// None: it is for homes.
        uses: Vec<Name>,
    },
    /// `rule quiet bedroom, study from lift, riser, plant, wet`; no uses: `rule quiet none`
    Quiet {
        uses: Vec<Name>,
        from: Vec<Name>,
    },
    /// `rule ratio not stairs, shaft [below ground] [apart] [max 20 percent of home | max 70 m2]`, `rule ratio not
    /// all max 30 percent`: `uses` is empty
    Ratio {
        uses: Vec<Name>,
        below: bool,
        apart: bool,
        most: Option<crate::model::Most>,
    },
    /// `rule cars 1 for 3 homes [up to 80 m2]`, `rule cars 1 for 30 m2 of shop`, `rule trees 1 for 30 m2`; `of` holds
    /// the uses only if it is for uses
    Quota {
        count: f64,
        each: f64,
        of: crate::model::QuotaOf,
        uses: Vec<Name>,
    },
    /// `rule wet over not bedroom, living`
    WetOver {
        uses: Vec<Name>,
    },
    /// `load office live 3.0 dead 1.5 on L01..L05`, kN/m²; no usage: `load * …`
    Load {
        usage: Option<Name>,
        live: f64,
        dead: f64,
        levels: Option<Vec<NameItem>>,
    },
    /// `shot street from sw sun 06-21 17:00`
    Shot {
        name: Name,
        stand: StandPat,
        lens: Lens,
    },
    /// `path tour through street, living seconds 20`
    Path {
        name: Name,
        shots: Vec<Name>,
        seconds: f64,
    },
    Grid {
        dir: AxisDir,
        axes: Vec<NameItem>,
        spacing: Spacing,
        /// Degrees to the left about a point.
        turned: Option<(f64, AnchorPat)>,
    },
    Level {
        name: Name,
        elevation: f64,
        template: Option<Name>,
        /// `part east`: floors half a storey apart from the rest.
        part: Option<Name>,
        /// Of the roof of a house over the stair: no level of the building.
        stairhead: bool,
    },
    Levels {
        first: Name,
        last: Name,
        from: f64,
        step: f64,
        template: Option<Name>,
        part: Option<Name>,
    },
    Type {
        kind: Kind,
        name: Name,
        props: Vec<Prop>,
    },
    Template {
        name: Name,
        body: Vec<BodyStmt>,
    },
    Override {
        levels: Vec<NameItem>,
        body: Vec<BodyStmt>,
    },
    /// `section S1 along B [offset 600] from 1 to 6 [look east]`: a vertical cut on a grid
    /// axis, optionally moved parallel to it.
    Section {
        name: Name,
        axis: Name,
        offset: f64,
        from: Name,
        to: Name,
        look: Option<Name>,
    },
    /// `works`: what stands above it stands already, what follows is done to it.
    Works,
    /// `option tall`: `let`, `level` and `levels` lines that replace the model's own.
    Option {
        name: Name,
        body: Vec<Stmt>,
    },
    /// `massing office within A/1 .. D/3 levels L00..L05 [as tower]`
    Massing {
        usage: Name,
        within: Box<(AnchorPat, AnchorPat)>,
        levels: Vec<NameItem>,
        name: Option<Name>,
    },
    /// `shaft air within A/1 .. B/2 levels L00..RF [for air, water]`, `… levels B1..L12 cars 2 P13 doors south`
    Shaft {
        name: Name,
        within: Box<(AnchorPat, AnchorPat)>,
        levels: Vec<NameItem>,
        media: Vec<Name>,
        cars: Option<Cars>,
        /// `walls W20`: a wall along each side, on every level of it.
        walls: Option<Name>,
        cased: Option<Cased>,
    },
    /// `region lift of core [without hall, ...] [west 3400] [inset 200 | 200x0]`
    Region {
        name: Name,
        base: RegionBase,
        without: Vec<Name>,
        /// One side, or two that meet: a corner.
        strip: Vec<(Side, f64)>,
        inset: (f64, f64),
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Prop {
    pub key: &'static str,
    pub value: PropValue,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PropValue {
    Number(f64),
    Size(f64, f64),
    Word(String),
    /// In quotes.
    Text(String),
    Layers(Vec<Layer>),
    /// `fire EI 60 by "report 123"`
    Fire(crate::model::Fire),
    /// `sound Rw 52 C -2 Ctr -6 by "report 123"`
    Sound(crate::model::Sound),
    /// A size and what it is of: `spandrel 700 stone`.
    Of(f64, String),
    /// Panels of a curtain wall in a row, how many of each, and `shift`.
    Panels(Vec<(String, u32)>, u32),
}

/// `cars 2 P13 doors south`: the lifts of a shaft, side by side.
#[derive(Debug, Clone, PartialEq)]
pub struct Cars {
    pub count: u32,
    pub lift: Name,
    pub doors: Look,
    /// `stops L00, L15..L29`: levels with a door; empty: all.
    pub stops: Vec<NameItem>,
}

/// `cased IW access 600x600 on east`: thin walls beside the open sides of a shaft, and a panel on every level.
#[derive(Debug, Clone, PartialEq)]
pub struct Cased {
    pub wall: Name,
    pub access: Option<((f64, f64), Option<Look>)>,
}

/// A statement inside a `template` or `override` block.
#[derive(Debug, Clone, PartialEq)]
pub struct BodyStmt {
    pub span: Span,
    pub kind: BodyKind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BodyKind {
    Element(ElemStmt),
    /// `remove <kind> <selector>` (overrides only)
    Remove {
        kind: ElemKind,
        sel: Selector,
    },
    /// `replace <kind> <selector> with <type>` (overrides only)
    Replace {
        kind: ElemKind,
        sel: Selector,
        with: Name,
    },
    Rooms(RoomsStmt),
    Furnish(FurnishStmt),
}

/// `furnish living: sofa on south, coffee-table before sofa, armchair x2 beside coffee-table`
#[derive(Debug, Clone, PartialEq)]
pub struct FurnishStmt {
    /// Each gets the same pieces.
    pub rooms: Vec<Name>,
    pub pieces: Vec<PieceItem>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PieceItem {
    /// A type, or a word of [`crate::model::PIECES`].
    pub piece: Name,
    /// `x2`; `None` is one.
    pub count: Option<u32>,
    pub place: PlacePat,
    pub gap: Option<f64>,
    pub name: Option<Name>,
}

/// Where a piece stands; see [`crate::model::PiecePlace`].
#[derive(Debug, Clone, PartialEq)]
pub enum PlacePat {
    On(Look, Option<(Look, f64)>),
    Along(Look),
    Centre(Look),
    Before(Name),
    /// On the other side of a desk.
    Across(Name),
    /// Evenly over the floor in islands of so many, the first of each looking that way.
    Spread(u32, Option<Look>),
    Beside(Name, Option<Look>),
    Around(Name),
    Over(Name),
    /// Under a window of its level, by name.
    Under(Name),
}

/// `rooms in flat along x [wall W10 [height 2400]]: bath 2400, hall rest min 1200`
#[derive(Debug, Clone, PartialEq)]
pub struct RoomsStmt {
    /// Regions that are split alike.
    pub regions: Vec<Name>,
    /// The direction in which the rooms follow each other.
    pub dir: AxisDir,
    pub wall: Option<Name>,
    pub height: Option<f64>,
    pub rooms: Vec<Room>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Room {
    pub usage: Name,
    pub name: Option<Name>,
    /// Clear width; `None` is `rest`.
    pub size: Option<f64>,
    pub min: Option<f64>,
    pub max: Option<f64>,
}

/// Element keywords of the language. `void` is an opening in a slab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ElemKind {
    Column,
    Wall,
    Slab,
    Beam,
    Door,
    Window,
    Opening,
    Void,
    Space,
    Stair,
    Ramp,
    Parking,
    Railing,
    Duct,
    Pipe,
    Tray,
    /// Written by `furnish`.
    Piece,
    /// Made by a `shaft … cars` line, never written in a block.
    Lift,
    /// Pads, strips or a raft.
    Footing,
    /// A slab and railings outside the facade.
    Balcony,
    /// The gutters and downpipes of a roof.
    Drain,
    /// A small roof with a window that comes out of a roof.
    Dormer,
}

impl ElemKind {
    pub const ALL: [ElemKind; 21] = [
        ElemKind::Column,
        ElemKind::Wall,
        ElemKind::Slab,
        ElemKind::Beam,
        ElemKind::Door,
        ElemKind::Window,
        ElemKind::Opening,
        ElemKind::Void,
        ElemKind::Space,
        ElemKind::Stair,
        ElemKind::Ramp,
        ElemKind::Parking,
        ElemKind::Railing,
        ElemKind::Balcony,
        ElemKind::Duct,
        ElemKind::Pipe,
        ElemKind::Tray,
        ElemKind::Piece,
        ElemKind::Footing,
        ElemKind::Drain,
        ElemKind::Dormer,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            ElemKind::Column => "column",
            ElemKind::Wall => "wall",
            ElemKind::Slab => "slab",
            ElemKind::Beam => "beam",
            ElemKind::Door => "door",
            ElemKind::Window => "window",
            ElemKind::Opening => "opening",
            ElemKind::Void => "void",
            ElemKind::Space => "space",
            ElemKind::Stair => "stair",
            ElemKind::Ramp => "ramp",
            ElemKind::Parking => "parking",
            ElemKind::Railing => "railing",
            ElemKind::Duct => "duct",
            ElemKind::Pipe => "pipe",
            ElemKind::Tray => "tray",
            ElemKind::Piece => "piece",
            ElemKind::Lift => "lift",
            ElemKind::Footing => "footing",
            ElemKind::Drain => "drain",
            ElemKind::Dormer => "dormer",
            ElemKind::Balcony => "balcony",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.as_str() == s)
    }
}

/// `column C60 at */* as x`: keyword, head word (type, or usage for `space`), clauses.
#[derive(Debug, Clone, PartialEq)]
pub struct ElemStmt {
    pub kind: ElemKind,
    pub head: Option<Name>,
    pub clauses: Vec<Clause>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Clause {
    /// `at A/1 B/2` (columns)
    At(Vec<AnchorPat>),
    /// `at 1200`: distance along the host wall (doors, windows, openings)
    /// `at 1200 from B`: from an axis of `between`, or from the north, south, east or west end
    AtDist(f64, Option<Name>),
    Along(Vec<NameItem>),
    From(Endpoint),
    To(Endpoint),
    Within(AnchorPat, AnchorPat),
    /// Corners, and by how much the edge after a corner is arched outwards.
    Outline(Vec<AnchorPat>, Vec<(usize, f64)>),
    Circle(AnchorPat, f64),
    /// Corners, and the edges that are arcs as in [`Clause::Outline`].
    Loop(Vec<AnchorPat>, Vec<(usize, f64)>),
    /// A guard round a hole, open where nobody falls.
    Around(Vec<AnchorPat>),
    /// Bows the way to the next `to`.
    Arc(f64),
    /// Of a ramp: half as steep so far at both ends.
    Ease(f64),
    /// `for people`, of a ramp.
    ForPeople,
    On(Name),
    /// `at A, C`: the axes the downpipes of a roof stand at
    AtAxes(Vec<Name>),
    /// `to north, east`: the edges of a flat roof its water goes over (drains)
    ToSides(Vec<Look>),
    /// `into riser`: the shafts it goes down (drains)
    IntoShafts(Vec<Name>),
    /// `overflow south`: where it goes if the outlets are blocked (drains)
    Overflow(Vec<Look>),
    /// `fall 2`: towards the outlets of a flat roof, in percent (drains)
    Slight(f64),
    /// `gable 60`: to both sides, in percent (dormers)
    Gable(f64),
    /// `inset 800`: so far in from the low side of the roof (dormers)
    Inset(f64),
    /// `window F12` (dormers)
    OfWindow(Name),
    Between(Name, Name),
    /// `into bath`: the room a door opens to
    Into(Name),
    /// `hinge north`: the side of the door its leaf hangs on
    Hinge(Look),
    /// `facing ne`: the side a wall of parts looks to there, as the round wall of `in drum`
    Facing(Compass),
    /// `of flat-1, flat-2`: the regions whose rooms `between` and `into` name
    Of(Vec<Name>),
    In(Name),
    Offset(f64),
    Height(f64),
    Rotate(f64),
    Sill(f64),
    Drop(f64),
    Size(f64, f64),
    Width(f64),
    Thickness(f64),
    /// `tread 280`: how far it is from step to step (stairs with a landing)
    Tread(f64),
    /// `riser 160`: steps are no higher
    Riser(f64),
    /// `turn right`: the side of the way back (stairs with a landing)
    Turn(bool),
    /// One flight through the region: `within flight from west straight`.
    Straight,
    /// `aisle north 6000`
    Aisle(Look, Option<f64>),
    /// `lean 1500 south`: the head beside the foot, one or two ways (columns)
    Lean(Vec<(f64, Look)>),
    /// `lean 500 out`: the head of a round wall or of one in a loop; `in` is below 0.
    LeanOut(f64),
    /// `fall 33 north south`: percent, and the sides it falls to (roof slabs)
    Fall(f64, Vec<Look>),
    /// `dome 4000`, `vault 3000 along x`: how high a round roof is
    Round(Curve),
    /// `loop … out 600`: so far outside the loop
    Out(f64),
    Eaves(f64),
    /// `under roof`: up to the roof slab over it (walls)
    UnderRoof,
    /// `under column *`, `under wall W30, core`: names of elements or of their types (footings)
    Carries(ElemKind, Selector),
    /// `deep 1500`: how far the underside of a footing is below its level.
    Deep(f64),
    /// `margin 1500`: past its rectangle on every side (rafts)
    Margin(f64),
    /// `depth 1500`: how far a balcony reaches out
    Depth(f64),
    /// `railing R11` (balconies)
    Railing(Name),
    /// Guards of a stair or ramp: the railing type, and the sides as one climbs if they are named.
    Guard(Name, Option<Guarded>),
    /// `under slab`, `under beams`, `above ceiling`
    Hang(Hang),
    /// `from shaft riser`, for a run
    FromShaft(Name),
    /// `through corridor`
    Through(Vec<Name>),
    /// `to office-1, office-2`, after `from shaft`
    ToRooms(Vec<Name>),
    /// `gap 50`
    Gap(f64),
    Count(u32),
    EachBay,
    UpTo(Name),
    /// To the next level over it, of whatever part.
    UpHalf,
    As(Name),
}

impl Clause {
    /// The clause's keyword, used in diagnostics and allow-lists.
    pub fn keyword(&self) -> &'static str {
        match self {
            Clause::At(_) | Clause::AtDist(..) | Clause::AtAxes(_) => "at",
            Clause::Along(_) => "along",
            Clause::From(_) => "from",
            Clause::To(_) => "to",
            Clause::Within(..) => "within",
            Clause::Outline(..) => "outline",
            Clause::Circle(..) => "circle",
            Clause::Loop(..) => "loop",
            Clause::Around(_) => "round",
            Clause::Arc(_) => "arc",
            Clause::Ease(_) => "ease",
            Clause::ForPeople => "for",
            Clause::On(_) => "on",
            Clause::ToSides(_) => "to",
            Clause::IntoShafts(_) => "into",
            Clause::Overflow(_) => "overflow",
            Clause::Slight(_) => "fall",
            Clause::Gable(_) => "gable",
            Clause::Inset(_) => "inset",
            Clause::OfWindow(_) => "window",
            Clause::Between(..) => "between",
            Clause::Into(_) => "into",
            Clause::Hinge(_) => "hinge",
            Clause::Facing(_) => "facing",
            Clause::Of(_) => "of",
            Clause::In(_) => "in",
            Clause::Offset(_) => "offset",
            Clause::Height(_) => "height",
            Clause::Rotate(_) => "rotate",
            Clause::Sill(_) => "sill",
            Clause::Drop(_) => "drop",
            Clause::Size(..) => "size",
            Clause::Width(_) => "width",
            Clause::Thickness(_) => "thickness",
            Clause::Tread(_) => "tread",
            Clause::Riser(_) => "riser",
            Clause::Turn(_) => "turn",
            Clause::Straight => "straight",
            Clause::Aisle(..) => "aisle",
            Clause::Lean(..) | Clause::LeanOut(..) => "lean",
            Clause::Out(_) => "out",
            Clause::Fall(..) => "fall",
            Clause::Round(Curve::Dome { .. }) => "dome",
            Clause::Round(Curve::Vault { .. }) => "vault",
            Clause::Eaves(_) => "eaves",
            Clause::UnderRoof | Clause::Carries(..) => "under",
            Clause::Hang(Hang::AboveCeiling) => "above",
            Clause::Hang(_) => "under",
            Clause::Gap(_) => "gap",
            Clause::FromShaft(_) => "from",
            Clause::Through(_) => "through",
            Clause::ToRooms(_) => "to",
            Clause::Margin(_) => "margin",
            Clause::Deep(_) => "deep",
            Clause::Depth(_) => "depth",
            Clause::Railing(_) | Clause::Guard(..) => "railing",
            Clause::Count(_) => "count",
            Clause::EachBay => "each",
            Clause::UpTo(_) | Clause::UpHalf => "up",
            Clause::As(_) => "as",
        }
    }
}

/// End of a wall, beam or stair: an axis name (`from A to F`) or an anchor (`from B/2+(0,400)`).
#[derive(Debug, Clone, PartialEq)]
pub enum Endpoint {
    Axis(Name),
    Anchor(AnchorPat),
}

/// What `remove`/`replace` match: `*`, names, or grid positions (`at C/2`).
#[derive(Debug, Clone, PartialEq)]
pub enum Selector {
    All(Span),
    Names(Vec<Name>),
    At(Vec<AnchorPat>),
}

// ---- canonical printing ----

impl Display for Name {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl Display for NameItem {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            NameItem::One(n) => write!(f, "{n}"),
            NameItem::Range(a, b) => write!(f, "{a}..{b}"),
            NameItem::All(_) => f.write_str("*"),
        }
    }
}

impl Display for PointPat {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            PointPat::Grid(x, y) => write!(f, "{x}/{y}"),
            PointPat::Region(n, c) => {
                let c = Corner::ALL.iter().find(|a| a.0 == *c).map_or("", |a| a.1);
                write!(f, "{n}.{c}")
            }
        }
    }
}

impl Display for AnchorPat {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.at)?;
        if let Some((dx, dy)) = self.offset {
            write!(f, "+({dx},{dy})")?;
        }
        Ok(())
    }
}

impl Display for Endpoint {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Endpoint::Axis(n) => write!(f, "{n}"),
            Endpoint::Anchor(a) => write!(f, "{a}"),
        }
    }
}

/// Writes items separated by `sep`.
fn list<T: Display>(f: &mut Formatter<'_>, items: &[T], sep: &str) -> fmt::Result {
    for (i, it) in items.iter().enumerate() {
        if i > 0 {
            f.write_str(sep)?;
        }
        write!(f, "{it}")?;
    }
    Ok(())
}

impl Display for Selector {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Selector::All(_) => f.write_str("*"),
            Selector::Names(n) => list(f, n, ", "),
            Selector::At(a) => {
                f.write_str("at ")?;
                list(f, a, " ")
            }
        }
    }
}

impl Display for Clause {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Clause::At(a) => {
                f.write_str("at ")?;
                list(f, a, " ")
            }
            Clause::AtDist(d, None) => write!(f, "at {d}"),
            Clause::AtDist(d, Some(n)) => write!(f, "at {d} from {n}"),
            Clause::Along(a) => {
                f.write_str("along ")?;
                list(f, a, ", ")
            }
            Clause::From(e) => write!(f, "from {e}"),
            Clause::To(e) => write!(f, "to {e}"),
            Clause::Within(a, b) => write!(f, "within {a} .. {b}"),
            Clause::Outline(a, arcs) | Clause::Loop(a, arcs) => {
                f.write_str(self.keyword())?;
                for (i, p) in a.iter().enumerate() {
                    write!(f, " {p}")?;
                    if let Some((_, rise)) = arcs.iter().find(|x| x.0 == i) {
                        write!(f, " arc {rise}")?;
                    }
                }
                Ok(())
            }
            Clause::Around(a) => {
                f.write_str("round")?;
                a.iter().try_for_each(|p| write!(f, " {p}"))
            }
            Clause::Circle(p, r) => write!(f, "circle {p} radius {r}"),
            Clause::Arc(rise) => write!(f, "arc {rise}"),
            Clause::Ease(v) => write!(f, "ease {v}"),
            Clause::ForPeople => f.write_str("for people"),
            Clause::On(n) => write!(f, "on {n}"),
            Clause::ToSides(v) | Clause::Overflow(v) => {
                write!(f, "{} ", self.keyword())?;
                let v: Vec<&str> = v.iter().map(|l| l.name()).collect();
                list(f, &v, ", ")
            }
            Clause::IntoShafts(v) => {
                f.write_str("into ")?;
                list(f, v, ", ")
            }
            Clause::Slight(v) => write!(f, "fall {v}"),
            Clause::Gable(v) => write!(f, "gable {v}"),
            Clause::Inset(v) => write!(f, "inset {v}"),
            Clause::OfWindow(v) => write!(f, "window {v}"),
            Clause::AtAxes(v) => {
                f.write_str("at ")?;
                list(f, v, ", ")
            }
            Clause::Between(a, b) => write!(f, "between {a} and {b}"),
            Clause::Into(a) => write!(f, "into {a}"),
            Clause::Hinge(l) => write!(f, "hinge {}", l.name()),
            Clause::Facing(w) => write!(f, "facing {w}"),
            Clause::Of(v) => {
                f.write_str("of ")?;
                list(f, v, ", ")
            }
            Clause::In(n) => write!(f, "in {n}"),
            Clause::Offset(v) => write!(f, "offset {v}"),
            Clause::Height(v) => write!(f, "height {v}"),
            Clause::Rotate(v) => write!(f, "rotate {v}"),
            Clause::Sill(v) => write!(f, "sill {v}"),
            Clause::Drop(v) => write!(f, "drop {v}"),
            Clause::Size(w, h) => write!(f, "size {w}x{h}"),
            Clause::Width(v) => write!(f, "width {v}"),
            Clause::Thickness(v) => write!(f, "thickness {v}"),
            Clause::Tread(v) => write!(f, "tread {v}"),
            Clause::Riser(v) => write!(f, "riser {v}"),
            Clause::Straight => f.write_str("straight"),
            Clause::Turn(right) => {
                write!(f, "turn {}", if *right { "right" } else { "left" })
            }
            Clause::Aisle(l, v) => {
                write!(f, "aisle {}", l.name())?;
                v.map_or(Ok(()), |v| write!(f, " {v}"))
            }
            Clause::Fall(v, to) => {
                write!(f, "fall {v}")?;
                to.iter().try_for_each(|l| write!(f, " {}", l.name()))
            }
            Clause::Round(c) => write!(f, "{c}"),
            Clause::Out(v) => write!(f, "out {v}"),
            Clause::Eaves(v) => write!(f, "eaves {v}"),
            Clause::Margin(v) => write!(f, "margin {v}"),
            Clause::Deep(v) => write!(f, "deep {v}"),
            Clause::UnderRoof => f.write_str("under roof"),
            Clause::Carries(k, sel) => write!(f, "under {} {sel}", k.as_str()),
            Clause::LeanOut(v) if *v < 0.0 => write!(f, "lean {} in", 0.0 - v),
            Clause::LeanOut(v) => write!(f, "lean {v} out"),
            Clause::Lean(ways) => {
                f.write_str("lean")?;
                ways.iter()
                    .try_for_each(|(v, l)| write!(f, " {v} {}", l.name()))
            }
            Clause::Depth(v) => write!(f, "depth {v}"),
            Clause::Railing(n) | Clause::Guard(n, None) => write!(f, "railing {n}"),
            Clause::Guard(n, Some(on)) => write!(f, "railing {n} {}", on.name()),
            Clause::Hang(h) => f.write_str(match h {
                Hang::UnderSlab => "under slab",
                Hang::UnderBeams => "under beams",
                Hang::AboveCeiling => "above ceiling",
            }),
            Clause::Gap(v) => write!(f, "gap {v}"),
            Clause::FromShaft(n) => write!(f, "from shaft {n}"),
            Clause::Through(v) | Clause::ToRooms(v) => {
                let all: Vec<String> = v.iter().map(Name::to_string).collect();
                write!(f, "{} {}", self.keyword(), all.join(", "))
            }
            Clause::Count(n) => write!(f, "count {n}"),
            Clause::EachBay => f.write_str("each bay"),
            Clause::UpHalf => f.write_str("up half"),
            Clause::UpTo(n) => write!(f, "up to {n}"),
            Clause::As(n) => write!(f, "as {n}"),
        }
    }
}

impl Display for ElemStmt {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(self.kind.as_str())?;
        if let Some(h) = &self.head {
            write!(f, " {h}")?;
        }
        for c in &self.clauses {
            write!(f, " {c}")?;
        }
        Ok(())
    }
}

impl Display for RoomsStmt {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let d = match self.dir {
            AxisDir::X => "x",
            AxisDir::Y => "y",
        };
        f.write_str("rooms in ")?;
        list(f, &self.regions, ", ")?;
        write!(f, " along {d}")?;
        if let Some(w) = &self.wall {
            write!(f, " wall {w}")?;
        }
        if let Some(h) = self.height {
            write!(f, " height {h}")?;
        }
        f.write_str(": ")?;
        list(f, &self.rooms, ", ")
    }
}

impl Display for FurnishStmt {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("furnish ")?;
        list(f, &self.rooms, ", ")?;
        f.write_str(": ")?;
        list(f, &self.pieces, ", ")
    }
}

impl Display for PieceItem {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.piece)?;
        if let Some(n) = self.count {
            write!(f, " x{n}")?;
        }
        match &self.place {
            PlacePat::On(side, None) => write!(f, " on {}", side.name())?,
            PlacePat::On(side, Some((end, d))) => {
                write!(f, " on {} from {} {d}", side.name(), end.name())?;
            }
            PlacePat::Along(side) => write!(f, " along {}", side.name())?,
            PlacePat::Centre(look) => write!(f, " centre look {}", look.name())?,
            PlacePat::Before(of) => write!(f, " before {of}")?,
            PlacePat::Beside(of, None) => write!(f, " beside {of}")?,
            PlacePat::Beside(of, Some(side)) => write!(f, " beside {of} {}", side.name())?,
            PlacePat::Around(of) => write!(f, " around {of}")?,
            PlacePat::Across(of) => write!(f, " across {of}")?,
            PlacePat::Spread(by, look) => {
                f.write_str(" spread")?;
                if *by > 1 {
                    write!(f, " by {by}")?;
                }
                if let Some(look) = look {
                    write!(f, " look {}", look.name())?;
                }
            }
            PlacePat::Over(of) => write!(f, " over {of}")?,
            PlacePat::Under(of) => write!(f, " under {of}")?,
        }
        if let Some(g) = self.gap {
            write!(f, " gap {g}")?;
        }
        match &self.name {
            Some(n) => write!(f, " as {n}"),
            None => Ok(()),
        }
    }
}

impl Display for Room {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.usage)?;
        match self.size {
            Some(v) => write!(f, " {v}")?,
            None => f.write_str(" rest")?,
        }
        for (k, v) in [("min", self.min), ("max", self.max)] {
            if let Some(v) = v {
                write!(f, " {k} {v}")?;
            }
        }
        match &self.name {
            Some(n) => write!(f, " as {n}"),
            None => Ok(()),
        }
    }
}

impl Display for BodyKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            BodyKind::Element(e) => write!(f, "{e}"),
            BodyKind::Rooms(r) => write!(f, "{r}"),
            BodyKind::Furnish(r) => write!(f, "{r}"),
            BodyKind::Remove { kind, sel } => write!(f, "remove {} {sel}", kind.as_str()),
            BodyKind::Replace { kind, sel, with } => {
                write!(f, "replace {} {sel} with {with}", kind.as_str())
            }
        }
    }
}

impl Display for PropValue {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            PropValue::Number(v) => write!(f, "{v}"),
            PropValue::Size(w, h) => write!(f, "{w}x{h}"),
            PropValue::Word(w) => f.write_str(w),
            PropValue::Text(t) => write!(f, "\"{t}\""),
            PropValue::Fire(x) => match &x.by {
                Some(by) => write!(f, "{x} by \"{by}\""),
                None => write!(f, "{x}"),
            },
            PropValue::Sound(x) => match &x.by {
                Some(by) => write!(f, "{x} by \"{by}\""),
                None => write!(f, "{x}"),
            },
            PropValue::Of(v, w) => write!(f, "{v} {w}"),
            PropValue::Panels(all, shift) => {
                for (i, (w, n)) in all.iter().enumerate() {
                    let sep = if i > 0 { ", " } else { "" };
                    write!(f, "{sep}{w}")?;
                    if *n > 1 {
                        write!(f, " x{n}")?;
                    }
                }
                match shift {
                    0 => Ok(()),
                    n => write!(f, " shift {n}"),
                }
            }
            PropValue::Layers(all) => {
                for (i, l) in all.iter().enumerate() {
                    let sep = if i > 0 { ", " } else { "" };
                    write!(f, "{sep}{} {}", l.material, l.thickness)?;
                    if l.count > 1 {
                        write!(f, " x{}", l.count)?;
                    }
                    for w in l.studs.iter().chain(&l.fill) {
                        write!(f, " {w}")?;
                    }
                }
                Ok(())
            }
        }
    }
}

fn use_clause(f: &mut Formatter<'_>, t: &Option<Name>, part: &Option<Name>) -> fmt::Result {
    if let Some(t) = t {
        write!(f, " use {t}")?;
    }
    match part {
        Some(p) => write!(f, " part {p}"),
        None => Ok(()),
    }
}

/// The statement header in canonical form; block bodies are not included.
impl Display for StmtKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            StmtKind::Building(n) => write!(f, "building \"{n}\""),
            StmtKind::Language(l) => write!(f, "language {l}"),
            StmtKind::Office { name, logo } => {
                write!(f, "office \"{name}\"")?;
                logo.iter().try_for_each(|l| write!(f, " logo \"{l}\""))
            }
            StmtKind::Title(all) => {
                write!(f, "title")?;
                all.iter().try_for_each(|(w, t)| write!(f, " {w} \"{t}\""))
            }
            StmtKind::Board {
                name,
                title,
                modern,
                paper,
                shows,
            } => {
                let layout = if *modern { "modern" } else { "calm" };
                write!(f, "board {name} {layout} {paper}")?;
                if let Some(t) = title {
                    write!(f, " title \"{t}\"")?;
                }
                for (i, (what, which)) in shows.iter().enumerate() {
                    write!(f, "{}{what}", if i == 0 { ": " } else { ", " })?;
                    if let Some(w) = which {
                        write!(f, " {w}")?;
                    }
                }
                Ok(())
            }
            StmtKind::Sheets { rooms } => {
                let all: Vec<&str> = rooms.iter().map(|r| r.text.as_str()).collect();
                write!(f, "sheets rooms {}", all.join(", "))
            }
            StmtKind::Points { rooms, items } => {
                let all: Vec<&str> = rooms.iter().map(|r| r.text.as_str()).collect();
                write!(f, "points {}", all.join(", "))?;
                let items: Vec<String> = items.iter().map(|x| x.0.to_string()).collect();
                match items.is_empty() {
                    true => Ok(()),
                    false => write!(f, ": {}", items.join(", ")),
                }
            }
            StmtKind::Label { usage, text } => write!(f, "label {usage} \"{text}\""),
            StmtKind::Import(p) => write!(f, "import \"{p}\""),
            StmtKind::Let { name, value } => write!(f, "let {name} = {value}"),
            StmtKind::Look { name, finish } => {
                let [r, g, b] = finish.colour;
                write!(
                    f,
                    "look {name} colour \"{r:02x}{g:02x}{b:02x}\" rough {} metal {} opacity {}",
                    finish.rough, finish.metal, finish.opacity
                )?;
                finish
                    .texture
                    .map_or(Ok(()), |t| write!(f, " texture {t}"))?;
                finish.joints.map_or(Ok(()), |j| write!(f, " joints {j}"))
            }
            StmtKind::Style { name, sets } => {
                let sets: Vec<String> = sets.iter().map(|(a, b)| format!("{a} {b}")).collect();
                match sets.is_empty() {
                    true => write!(f, "style {name}"),
                    false => write!(f, "style {name}: {}", sets.join(", ")),
                }
            }
            StmtKind::Finish {
                uses,
                levels,
                finish: x,
            } => {
                let uses: Vec<String> = uses.iter().map(ToString::to_string).collect();
                write!(f, "finish {}", uses.join(", "))?;
                if !levels.is_empty() {
                    f.write_str(" levels ")?;
                    list(f, levels, ", ")?;
                }
                for (on, w) in [
                    ("floor", &x.floor),
                    ("walls", &x.walls),
                    ("skirting", &x.skirting),
                    ("ceiling", &x.ceiling),
                ] {
                    if let Some(w) = w {
                        write!(f, " {on} {w}")?;
                    }
                    if let (Some(db), "floor") = (x.takes, on) {
                        write!(f, " dLw {db}")?;
                    }
                    if let (Some(mm), "floor") = (x.warm, on) {
                        write!(f, " warm {mm}")?;
                    }
                }
                if x.drop > 0.0 {
                    write!(f, " drop {}", x.drop)?;
                }
                match x.border {
                    Some(b) => {
                        let cove = if b.cove { " cove" } else { "" };
                        let side = b.side.map_or("", |s| s.word());
                        let gap = if side.is_empty() { "" } else { " " };
                        write!(f, " border {side}{gap}{} drop {}{cove}", b.width, b.drop)
                    }
                    None => Ok(()),
                }
            }
            StmtKind::Site(SiteStmt::Pit(x)) => {
                write!(f, "site pit room {}", x.room)?;
                match x.slope < 90.0 {
                    true => write!(f, " slope {} degrees", x.slope),
                    false => Ok(()),
                }
            }
            StmtKind::Site(SiteStmt::Climate(n)) => write!(f, "site climate {n}"),
            StmtKind::Site(SiteStmt::Cold(t)) => write!(f, "site cold {t}"),
            StmtKind::Site(SiteStmt::Hot(t)) => write!(f, "site hot {t}"),
            StmtKind::Site(SiteStmt::Months(v)) => write!(f, "site months{}", row(v)),
            StmtKind::Site(SiteStmt::Sun(v)) => write!(f, "site sun{}", row(v)),
            StmtKind::Site(SiteStmt::Place(p)) => {
                write!(f, "site latitude {} longitude {}", p.latitude, p.longitude)?;
                write!(f, " north {} zone {}", p.north, p.zone())
            }
            StmtKind::Shot { name, stand, lens } => {
                write!(f, "shot {name} ")?;
                match stand {
                    StandPat::Around { from, distance } => {
                        write!(f, "from {from}")?;
                        if let Some(d) = distance {
                            write!(f, " distance {d}")?;
                        }
                    }
                    StandPat::Room { space, look } => write!(f, "in {space} look {look}")?,
                    StandPat::Door { space, door } => write!(f, "in {space} from {door}")?,
                    StandPat::Grid { at, level, look } => {
                        write!(f, "at {at} level {level} look {look}")?;
                    }
                }
                write!(f, " eye {}", lens.eye)?;
                if let Some(focal) = lens.focal {
                    write!(f, " lens {focal}")?;
                }
                if let Some(t) = lens.sun {
                    write!(f, " sun {t}")?;
                }
                if lens.mood != Mood::Day {
                    write!(f, " mood {}", lens.mood)?;
                }
                write!(f, " size {}x{}", lens.size.0, lens.size.1)
            }
            StmtKind::Path {
                name,
                shots,
                seconds,
            } => {
                let names: Vec<&str> = shots.iter().map(|n| n.text.as_str()).collect();
                write!(
                    f,
                    "path {name} through {} seconds {seconds}",
                    names.join(", ")
                )
            }
            StmtKind::Rule {
                kind,
                measure,
                max,
                min,
                types,
                one,
                on,
                when,
            } => {
                let word = match kind {
                    Kind::Space => "room".to_string(),
                    Kind::Lamp => "light".to_string(),
                    k => k.to_string(),
                };
                let (measure, per) = match (kind, measure.split_once('/')) {
                    (Kind::Lamp, Some((m, per))) => (m, format!(" per {per}")),
                    _ => (*measure, String::new()),
                };
                if let (Kind::Space, "even", Some(v)) = (kind, measure, min) {
                    write!(f, "rule room light even {v}")?;
                } else if let (Kind::Space, "glare") = (kind, measure) {
                    write!(f, "rule room light glare")?;
                } else {
                    write!(f, "rule {word} {measure}")?;
                }
                let bounds = [("max", max), ("min", min)];
                for (word, v) in bounds.into_iter().filter(|_| measure != "even") {
                    if let Some(v) = v {
                        write!(f, " {word} {v}{per}")?;
                    }
                }
                if let Some((month, day)) = on {
                    write!(f, " on {month:02}-{day:02}")?;
                }
                if !types.is_empty() {
                    let names: Vec<&str> = types.iter().map(|n| n.text.as_str()).collect();
                    let one = if *one { "one " } else { "" };
                    write!(f, " for {one}{}", names.join(", "))?;
                }
                if let Some(n) = when.storeys {
                    write!(f, " from {n} storeys")?;
                }
                if when.no_lift {
                    f.write_str(" without lift")?;
                }
                Ok(())
            }
            StmtKind::Heat {
                part,
                max,
                types,
                when,
            } => {
                write!(f, "rule heat {part} max {max}")?;
                if !types.is_empty() {
                    f.write_str(" for ")?;
                    list(f, types, ", ")?;
                }
                match when.climate {
                    Some((a, b)) if a == b => write!(f, " in climate {a}"),
                    Some((a, b)) => write!(f, " in climate {a} to {b}"),
                    None => Ok(()),
                }
            }
            StmtKind::Part {
                kind,
                least,
                types,
                between,
                when,
            } => {
                let below = matches!(
                    least,
                    crate::model::Asked::Room(crate::model::Calm::Steps { .. })
                );
                match least {
                    crate::model::Asked::Room(x) if below => write!(f, "rule room steps max {x}")?,
                    crate::model::Asked::Room(x) => write!(f, "rule room sound min {x}")?,
                    crate::model::Asked::Fire(x) => write!(f, "rule {kind} fire min {x}")?,
                    crate::model::Asked::Sound(x) => write!(f, "rule {kind} sound min {x}")?,
                }
                if !types.is_empty() {
                    f.write_str(" for ")?;
                    list(f, types, ", ")?;
                }
                if let Some([a, b]) = between {
                    f.write_str(if below { " of " } else { " between " })?;
                    list(f, a, ", ")?;
                    f.write_str(if below { " over " } else { " and " })?;
                    list(f, b, ", ")?;
                }
                when.from(f)
            }
            StmtKind::Compartment {
                of,
                max,
                least,
                uses,
                when,
            } => {
                match least {
                    Some(x) => write!(f, "rule compartment fire min {x}")?,
                    None => write!(f, "rule compartment {of} max {max}")?,
                }
                if !uses.is_empty() {
                    f.write_str(" for ")?;
                    list(f, uses, ", ")?;
                }
                when.from(f)
            }
            StmtKind::Exit {
                of,
                value,
                from,
                uses,
                when,
            } => {
                let most = ["stair", "door", "dead", "swing"].contains(of);
                let word = if most { "max" } else { "min" };
                write!(f, "rule exit {of} {word} {value}")?;
                if *from > 0.0 {
                    write!(f, " from {from} people")?;
                }
                if !uses.is_empty() {
                    f.write_str(" for ")?;
                    list(f, uses, ", ")?;
                }
                when.from(f)
            }
            StmtKind::By { rule, by } => write!(f, "{rule} by \"{by}\""),
            StmtKind::Rules(n) => write!(f, "rules {n}"),
            StmtKind::Unit {
                names,
                levels,
                with,
            } => {
                f.write_str("unit ")?;
                list(f, names, ", ")?;
                if !levels.is_empty() {
                    f.write_str(" on ")?;
                    list(f, levels, ", ")?;
                }
                if !with.is_empty() {
                    f.write_str(" with ")?;
                    list(f, with, ", ")?;
                }
                Ok(())
            }
            StmtKind::Shares { of, by } => write!(f, "shares {of} by {}", by.word()),
            StmtKind::Home {
                names,
                all,
                kind,
                joins,
            } => {
                f.write_str("home ")?;
                if *all {
                    f.write_str("*")?;
                }
                list(f, names, ", ")?;
                if let Some(k) = kind {
                    write!(f, " type {k}")?;
                }
                if !joins.is_empty() {
                    f.write_str(" joins ")?;
                    list(f, joins, ", ")?;
                }
                Ok(())
            }
            StmtKind::Lamp { name, lamp } => {
                write!(f, "type lamp {name}")?;
                if let Some(path) = &lamp.file {
                    write!(f, " file \"{path}\"")?;
                }
                let numbers = [("lumens", lamp.lumens), ("watts", lamp.watts)];
                for (word, v) in numbers {
                    v.map_or(Ok(()), |v| write!(f, " {word} {v}"))?;
                }
                lamp.shape.map_or(Ok(()), |s| write!(f, " shape {s}"))?;
                lamp.size.map_or(Ok(()), |v| write!(f, " size {v}"))
            }
            StmtKind::Conducts { material, value } => write!(f, "conducts {material} {value}"),
            StmtKind::Vapour { material, value } => write!(f, "vapour {material} {value}"),
            StmtKind::People {
                each,
                by_area,
                uses,
            } => {
                let m2 = if *by_area { " m2" } else { "" };
                write!(f, "people {each}{m2} for ")?;
                list(f, uses, ", ")
            }
            StmtKind::Demand {
                uses,
                medium,
                each,
                per,
            } => {
                f.write_str("demand ")?;
                list(f, uses, ", ")?;
                write!(f, " {medium} {each} per {per}")
            }
            StmtKind::Needs { uses, media } => {
                f.write_str("needs ")?;
                list(f, uses, ", ")?;
                f.write_str(" ")?;
                list(f, media, ", ")
            }
            StmtKind::RoomShaft { max, media } => {
                write!(f, "rule room shaft max {max}")?;
                if !media.is_empty() {
                    f.write_str(" for ")?;
                    list(f, media, ", ")?;
                }
                Ok(())
            }
            StmtKind::RoomHeight { min, uses } | StmtKind::RoomPassage { min, uses } => {
                let what = match self {
                    StmtKind::RoomHeight { .. } => "height",
                    _ => "passage",
                };
                write!(f, "rule room {what} min {min}")?;
                if !uses.is_empty() {
                    f.write_str(" for ")?;
                    list(f, uses, ", ")?;
                }
                Ok(())
            }
            StmtKind::Circuit { of, max, uses } => {
                write!(f, "rule circuit {of} max {max}")?;
                if !uses.is_empty() {
                    f.write_str(" for ")?;
                    list(f, uses, ", ")?;
                }
                Ok(())
            }
            StmtKind::Circuits { of, min, from, .. } => {
                write!(f, "rule circuit {of} min {min}")?;
                if *from > 0.0 {
                    write!(f, " from {from} m2")?;
                }
                Ok(())
            }
            StmtKind::Quiet { uses, .. } if uses.is_empty() => f.write_str("rule quiet none"),
            StmtKind::Quiet { uses, from } => {
                f.write_str("rule quiet ")?;
                list(f, uses, ", ")?;
                f.write_str(" from ")?;
                list(f, from, ", ")
            }
            StmtKind::Ratio {
                uses,
                below,
                apart,
                most,
            } => {
                f.write_str("rule ratio not ")?;
                match uses.is_empty() {
                    true => f.write_str("all")?,
                    false => list(f, uses, ", ")?,
                }
                if *below {
                    f.write_str(" below ground")?;
                }
                if *apart {
                    f.write_str(" apart")?;
                }
                match most {
                    None => Ok(()),
                    Some(crate::model::Most::Area(a)) => write!(f, " max {a} m2"),
                    Some(crate::model::Most::Share(a)) if uses.is_empty() => {
                        write!(f, " max {a} percent")
                    }
                    Some(crate::model::Most::Share(a)) => write!(f, " max {a} percent of home"),
                }
            }
            StmtKind::Quota {
                count,
                each,
                of,
                uses,
            } => {
                use crate::model::QuotaOf;
                match of {
                    QuotaOf::Homes(to) => {
                        let homes = if *each == 1.0 { "home" } else { "homes" };
                        write!(f, "rule cars {count} for {each} {homes}")?;
                        to.map_or(Ok(()), |m| write!(f, " up to {m} m2"))
                    }
                    QuotaOf::Uses(_) => {
                        write!(f, "rule cars {count} for {each} m2 of ")?;
                        list(f, uses, ", ")
                    }
                    QuotaOf::Garden => write!(f, "rule trees {count} for {each} m2"),
                }
            }
            StmtKind::WetOver { uses } => {
                f.write_str("rule wet over not ")?;
                list(f, uses, ", ")
            }
            StmtKind::Load {
                usage,
                live,
                dead,
                levels,
            } => {
                let usage = usage.as_ref().map_or("*", |u| u.text.as_str());
                write!(f, "load {usage} live {live} dead {dead}")?;
                match levels {
                    Some(l) => {
                        f.write_str(" on ")?;
                        list(f, l, ", ")
                    }
                    None => Ok(()),
                }
            }
            StmtKind::Site(SiteStmt::Ground(g)) => {
                f.write_str("site ground")?;
                for (side, m) in Look::ALL.iter().zip(g.margins) {
                    write!(f, " {} {m}", side.name())?;
                }
                write!(f, " at {}", g.elevation)?;
                if let Some(x) = &g.falls {
                    write!(f, " falls {} {}", x.by, x.to.name())?;
                }
                write!(f, " look {}", g.look)
            }
            StmtKind::Site(SiteStmt::Street(s)) => write!(
                f,
                "site street {} width {} look {}",
                s.side.name(),
                s.width,
                s.look
            ),
            StmtKind::Site(SiteStmt::Neighbour(n)) => {
                write!(f, "site neighbour {} gap {}", n.side.name(), n.gap)?;
                write!(f, " size {}x{} height {}", n.size.0, n.size.1, n.height)?;
                if let Some(at) = n.at {
                    write!(f, " at {at}")?;
                }
                write!(f, " look {}", n.look)
            }
            StmtKind::Site(SiteStmt::Patch(x)) => {
                let what = if x.rim.is_some() { "pool" } else { "paving" };
                write!(f, "site {what} {} gap {}", x.side.name(), x.gap)?;
                write!(f, " size {}x{}", x.size.0, x.size.1)?;
                if let Some(at) = x.at {
                    write!(f, " at {at}")?;
                }
                if let Some(rim) = x.rim {
                    write!(f, " rim {rim}")?;
                }
                if let Some(depth) = x.depth {
                    write!(f, " depth {depth}")?;
                }
                for (word, v) in [("level", x.level), ("wall", x.wall), ("guard", x.guard)] {
                    if let Some(v) = v {
                        write!(f, " {word} {v}")?;
                    }
                }
                write!(f, " look {}", x.look)?;
                if let Some(n) = &x.region {
                    write!(f, " as {n}")?;
                }
                for w in &x.ways {
                    write!(f, " {} {}", w.word(), w.side.name())?;
                    if w.to_street {
                        write!(f, " to street")?;
                    }
                    write!(f, " width {}", w.wide())?;
                    if let Some(at) = w.at {
                        write!(f, " at {at}")?;
                    }
                }
                Ok(())
            }
            StmtKind::Site(SiteStmt::Edging(x)) => {
                let (kind, side) = (x.kind.name(), x.side.name());
                write!(
                    f,
                    "site {kind} {side} height {} thick {}",
                    x.height, x.thick
                )?;
                write!(f, " gap {}", x.gap)?;
                if x.by_house {
                    write!(f, " from house")?;
                }
                if let Some(at) = x.at {
                    write!(f, " at {at}")?;
                }
                if let Some(l) = x.length {
                    write!(f, " length {l}")?;
                }
                for (w, at) in &x.gates {
                    write!(f, " gate {w}")?;
                    if let Some(at) = at {
                        write!(f, " at {at}")?;
                    }
                }
                for x in &x.plants {
                    write!(f, " plant \"{}\"", x.name)?;
                    if let Some(n) = x.per {
                        let unit = if kind == "bed" { "m2" } else { "m" };
                        write!(f, " {n} per {unit}")?;
                    }
                }
                write!(f, " look {}", x.look)
            }
            StmtKind::Site(SiteStmt::Approach(x)) => {
                write!(f, "site path to {} width {}", x.door, x.width)?;
                write!(f, "{} look {}", if x.ramp { " ramp" } else { "" }, x.look)
            }
            StmtKind::Site(SiteStmt::Lights(x)) => {
                write!(f, "site lights {}", x.kind.name())?;
                if let Some(s) = x.side {
                    write!(f, " {}", s.name())?;
                }
                if let Some(v) = x.every {
                    write!(f, " every {v}")?;
                }
                if let Some(l) = &x.lamp {
                    write!(f, " lamp {l}")?;
                }
                Ok(())
            }
            StmtKind::Site(SiteStmt::Trees(t)) => {
                let (side, every) = (t.side.name(), t.every);
                write!(
                    f,
                    "site trees {side} every {every} height {} gap {}",
                    t.height, t.gap
                )?;
                match &t.plant {
                    Some(x) => write!(f, " plant \"{x}\""),
                    None => Ok(()),
                }
            }
            StmtKind::Grid {
                dir,
                axes,
                spacing,
                turned,
            } => {
                let d = match dir {
                    AxisDir::X => "x",
                    AxisDir::Y => "y",
                };
                write!(f, "grid {d} ")?;
                list(f, axes, " ")?;
                match spacing {
                    Spacing::Every { step, from } if *from == 0.0 => write!(f, " every {step}"),
                    Spacing::Every { step, from } => write!(f, " every {step} from {from}"),
                    Spacing::At(v) => {
                        f.write_str(" at ")?;
                        list(f, v, " ")
                    }
                }?;
                match turned {
                    Some((d, at)) => write!(f, " turned {d} at {at}"),
                    None => Ok(()),
                }
            }
            StmtKind::Level {
                name,
                elevation,
                template,
                part,
                stairhead,
            } => {
                write!(f, "level {name} at {elevation}")?;
                use_clause(f, template, part)?;
                f.write_str(if *stairhead { " stairhead" } else { "" })
            }
            StmtKind::Levels {
                first,
                last,
                from,
                step,
                template,
                part,
            } => {
                write!(f, "levels {first}..{last} from {from} step {step}")?;
                use_clause(f, template, part)
            }
            StmtKind::Type { kind, name, props } => {
                write!(f, "type {kind} {name}")?;
                for p in props {
                    write!(f, " {} {}", p.key, p.value)?;
                }
                Ok(())
            }
            StmtKind::Template { name, .. } => write!(f, "template {name}"),
            StmtKind::Override { levels, .. } => {
                f.write_str("override ")?;
                list(f, levels, ", ")
            }
            StmtKind::Works => f.write_str("works"),
            StmtKind::Option { name, .. } => write!(f, "option {name}"),
            StmtKind::Massing {
                usage,
                within: r,
                levels,
                name,
            } => {
                write!(f, "massing {usage} within {} .. {} levels ", r.0, r.1)?;
                list(f, levels, ", ")?;
                match name {
                    Some(n) => write!(f, " as {n}"),
                    None => Ok(()),
                }
            }
            StmtKind::Shaft {
                name,
                within: r,
                levels,
                media,
                cars,
                walls,
                cased,
            } => {
                write!(f, "shaft {name} within {} .. {} levels ", r.0, r.1)?;
                list(f, levels, ", ")?;
                if let Some(c) = cars {
                    f.write_str(" cars ")?;
                    if c.count > 1 {
                        write!(f, "{} ", c.count)?;
                    }
                    write!(f, "{} doors {}", c.lift, c.doors.name())?;
                    if !c.stops.is_empty() {
                        f.write_str(" stops ")?;
                        list(f, &c.stops, ", ")?;
                    }
                }
                if !media.is_empty() {
                    f.write_str(" for ")?;
                    list(f, media, ", ")?;
                }
                if let Some(w) = walls {
                    write!(f, " walls {w}")?;
                }
                if let Some(c) = cased {
                    write!(f, " cased {}", c.wall)?;
                    if let Some(((w, h), on)) = &c.access {
                        write!(f, " access {w}x{h}")?;
                        if let Some(on) = on {
                            write!(f, " on {}", on.name())?;
                        }
                    }
                }
                Ok(())
            }
            StmtKind::Region {
                name,
                base,
                without,
                strip,
                inset,
            } => {
                match base {
                    RegionBase::Within(r) => write!(f, "region {name} within {} .. {}", r.0, r.1)?,
                    RegionBase::Of(n) => write!(f, "region {name} of {n}")?,
                }
                if !without.is_empty() {
                    f.write_str(" without ")?;
                    list(f, without, ", ")?;
                }
                for (side, by) in strip {
                    let side = Side::ALL.iter().find(|s| s.0 == *side).map_or("", |s| s.1);
                    write!(f, " {side} {by}")?;
                }
                match inset {
                    (0.0, 0.0) => Ok(()),
                    (x, y) if x == y => write!(f, " inset {x}"),
                    (x, y) => write!(f, " inset {x}x{y}"),
                }
            }
            StmtKind::Section {
                name,
                axis,
                offset,
                from,
                to,
                look,
            } => {
                write!(f, "section {name} along {axis}")?;
                if *offset != 0.0 {
                    write!(f, " offset {offset}")?;
                }
                write!(f, " from {from} to {to}")?;
                match look {
                    Some(l) => write!(f, " look {l}"),
                    None => Ok(()),
                }
            }
        }
    }
}

impl File {
    /// One line per statement, `line:col canonical-form`, block bodies indented. This is the
    /// AST summary the golden tests compare.
    pub fn summary(&self) -> String {
        let mut out = String::new();
        for s in &self.stmts {
            out += &format!("{}:{} {}\n", s.span.line, s.span.col, s.kind);
            if let StmtKind::Template { body, .. } | StmtKind::Override { body, .. } = &s.kind {
                for b in body {
                    out += &format!("  {}:{} {}\n", b.span.line, b.span.col, b.kind);
                }
            }
        }
        out
    }
}

fn row(v: &[f64]) -> String {
    v.iter().map(|x| format!(" {x}")).collect()
}
