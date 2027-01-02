// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Element types: named, reusable definitions that elements refer to by name.

use super::{ElementData, Kind, Mm, Point2};
use std::collections::BTreeMap;

/// One layer of a wall, from outside to inside, or of a slab, from the top down.
#[derive(Debug, Clone, PartialEq)]
pub struct Layer {
    pub material: String,
    /// Of one sheet.
    pub thickness: Mm,
    /// Sheets of it, one on the other.
    pub count: u32,
    /// What is between the studs.
    pub fill: Option<String>,
    /// What the studs are of, if the model says so.
    pub studs: Option<String>,
}

/// What of a layer studs and rails of timber take: 60 wide every 600, with rails above and below.
const OF_TIMBER: f64 = 0.15;
/// The same of thin steel: 40 kg in a m³ of the layer.
const OF_STEEL: f64 = 40.0 / 7850.0;

impl Layer {
    pub fn total(&self) -> Mm {
        self.thickness * f64::from(self.count)
    }

    /// What the studs are of and what part of the layer they take, if the model says what they are of.
    pub fn studs(&self) -> Option<(&str, f64)> {
        let word = self.studs.as_deref()?;
        Some((word, Self::part(word)?))
    }

    /// The part of a layer that studs of a material take; `None`: nobody makes studs of it.
    pub fn part(word: &str) -> Option<f64> {
        match kin(word) {
            "timber" => Some(OF_TIMBER),
            "steel" => Some(OF_STEEL),
            _ => None,
        }
    }
}

/// How hard it is for vapour to get through.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Vapour {
    /// So many times harder than through air as thick.
    Mu(f64),
    /// As through so many metres of air, whatever its thickness.
    Sd(f64),
}

impl std::fmt::Display for Vapour {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Vapour::Mu(v) => write!(f, "{v}"),
            Vapour::Sd(v) => write!(f, "sd {v}"),
        }
    }
}

/// Materials that can carry; the thickest layer of one of them is the core.
const BEARING: [&str; 10] = [
    "concrete", "masonry", "brick", "steel", "timber", "wood", "stud", "glulam", "clt", "lvl",
];

/// What a material word is at heart: glued timber and the softwoods one builds with are `timber`, all else
/// is itself. Checks, hatches and usual values go by it.
pub fn kin(word: &str) -> &str {
    match word {
        "wood" | "glulam" | "clt" | "lvl" | "larch" | "spruce" | "pine" | "fir" => "timber",
        w => w,
    }
}

/// The layer that carries the others: the thickest of a material that can, else the thickest.
pub fn core(layers: &[Layer]) -> Option<usize> {
    let rank = |l: &Layer| (BEARING.contains(&l.material.as_str()), l.total());
    let mut best = 0;
    for (i, l) in layers.iter().enumerate() {
        if rank(l) > rank(&layers[best]) {
            best = i;
        }
    }
    (!layers.is_empty()).then_some(best)
}

fn core_thickness(layers: &[Layer], all: Mm) -> Mm {
    core(layers).map_or(all, |i| layers[i].total())
}

#[derive(Debug, Clone, PartialEq)]
pub struct WallType {
    /// Of all layers.
    pub thickness: Mm,
    /// Of the core.
    pub material: String,
    /// From outside to inside; empty for a wall of one material.
    pub layers: Vec<Layer>,
    /// Set for a curtain wall.
    pub curtain: Option<Curtain>,
}

/// How long an element holds in a fire, as a test of it says: the letters of EN 13501-2 and minutes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fire {
    /// Carries its load.
    pub r: bool,
    /// Lets no flames through.
    pub e: bool,
    /// Stays cool on the other side.
    pub i: bool,
    pub minutes: u32,
    /// The test or paper it is from.
    pub by: Option<String>,
}

/// Minutes there are classes for.
pub const MINUTES: [u32; 10] = [15, 20, 30, 45, 60, 90, 120, 180, 240, 360];

impl Fire {
    /// `REI`, `EI`, `R` …; `None` for other letters.
    pub fn letters(word: &str) -> Option<[bool; 3]> {
        let known = ["R", "E", "EI", "RE", "REI"];
        let word = word.to_ascii_uppercase();
        let has = |c| word.contains(c);
        (known.contains(&word.as_str())).then(|| [has('R'), has('E'), has('I')])
    }

    /// What a property of an IFC says: `REI 90`, `EI60`.
    pub fn read(text: &str) -> Option<Fire> {
        let text = text.trim();
        let end = text.find(|c: char| !c.is_ascii_alphabetic())?;
        let [r, e, i] = Fire::letters(&text[..end])?;
        let rest = text[end..].trim_start();
        let digits = rest.find(|c: char| !c.is_ascii_digit());
        let minutes = rest[..digits.unwrap_or(rest.len())].parse().ok()?;
        MINUTES.contains(&minutes).then_some(Fire {
            r,
            e,
            i,
            minutes,
            by: None,
        })
    }

    /// Whether it does what another asks, by letters and minutes.
    pub fn meets(&self, asked: &Fire) -> bool {
        let letters = (self.r || !asked.r) && (self.e || !asked.e) && (self.i || !asked.i);
        letters && self.minutes >= asked.minutes
    }
}

/// `REI 90`.
impl std::fmt::Display for Fire {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (has, c) in [(self.r, 'R'), (self.e, 'E'), (self.i, 'I')] {
            if has {
                write!(f, "{c}")?;
            }
        }
        write!(f, " {}", self.minutes)
    }
}

/// What a part lets through of sound, as a test in a laboratory says: dB of one number (EN ISO 717).
/// Of the part alone; in a building sound goes round it too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sound {
    /// Rw: how much less there is behind it.
    pub rw: i32,
    /// What to add to Rw for talk and music.
    pub c: Option<i32>,
    /// What to add to Rw for traffic and bass.
    pub ctr: Option<i32>,
    /// Ln,w of a bare floor: how loud steps on it are below; less is better.
    pub lnw: Option<i32>,
    /// ΔLw: what its layers take away of steps, as a floating screed does.
    pub dlw: Option<i32>,
    /// The test or paper it is from.
    pub by: Option<String>,
}

impl Sound {
    /// The words a type and the property of an IFC say, with what they may be.
    pub const WORDS: [(&'static str, i32, i32); 5] = [
        ("Rw", 5, 90),
        ("C", -20, 5),
        ("Ctr", -30, 5),
        ("Lnw", 20, 120),
        ("dLw", 0, 60),
    ];

    /// Sets one of [`Sound::WORDS`].
    pub fn set(&mut self, word: &str, v: i32) {
        match word {
            "Rw" => self.rw = v,
            "C" => self.c = Some(v),
            "Ctr" => self.ctr = Some(v),
            "Lnw" => self.lnw = Some(v),
            _ => self.dlw = Some(v),
        }
    }

    /// Nothing said yet.
    pub fn none() -> Sound {
        Sound {
            rw: 0,
            c: None,
            ctr: None,
            lnw: None,
            dlw: None,
            by: None,
        }
    }

    /// What a property of an IFC says: `Rw 52 C -2 Ctr -6`, `Rw 52 (-2;-6) dB`. A number alone may be
    /// anything, and one measured in a building (`R'w`, `DnT,w`) is not of the part.
    pub fn read(text: &str) -> Option<Sound> {
        let text = text.replace("(C;Ctr)", " ").replace("L_n,w", "Lnw");
        let text = text.replace("Ln,w", "Lnw").replace("R_w", "Rw");
        let split = |c: char| c.is_whitespace() || "=:;,()".contains(c);
        let mut words = text.split(split).filter(|w| !w.is_empty() && *w != "dB");
        let (mut out, mut bare) = (Sound::none(), ["C", "Ctr"].into_iter());
        while let Some(w) = words.next() {
            let (word, value) = match Sound::WORDS.iter().find(|k| k.0 == w) {
                Some(k) => (k.0, words.next()?),
                None if out.rw > 0 => (bare.next()?, w),
                None => return None,
            };
            let value: i32 = value.trim_end_matches("dB").parse().ok()?;
            let (_, lo, hi) = Sound::WORDS.into_iter().find(|k| k.0 == word)?;
            if !(lo..=hi).contains(&value) {
                return None;
            }
            out.set(word, value);
        }
        (out.rw > 0).then_some(out)
    }

    /// Rw, or with C or Ctr; `None` where the test does not say that one.
    pub fn value(&self, with: Option<&str>) -> Option<i32> {
        match with {
            None => Some(self.rw),
            Some("C") => self.c.map(|c| self.rw + c),
            Some(_) => self.ctr.map(|c| self.rw + c),
        }
    }

    pub fn meets(&self, asked: &Quiet) -> bool {
        self.value(asked.with).is_some_and(|v| v >= asked.rw)
    }
}

/// `Rw 52 C -2 Ctr -6`.
impl std::fmt::Display for Sound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Rw {}", self.rw)?;
        for (word, v) in [
            ("C", self.c),
            ("Ctr", self.ctr),
            ("Lnw", self.lnw),
            ("dLw", self.dlw),
        ] {
            if let Some(v) = v {
                write!(f, " {word} {v}")?;
            }
        }
        Ok(())
    }
}

/// What a rule asks of a part: `Rw 52 with C`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quiet {
    pub rw: i32,
    /// `C` or `Ctr`, added to Rw before it is judged.
    pub with: Option<&'static str>,
}

impl std::fmt::Display for Quiet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Rw {}", self.rw)?;
        self.with.map_or(Ok(()), |w| write!(f, " with {w}"))
    }
}

/// What a `rule … min` of a part between rooms asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asked {
    Fire(Fire),
    Sound(Quiet),
    Room(Calm),
}

/// What a rule asks from room to room, in the building: `DnT 52 with C door 38`, or steps of `54` at most.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Calm {
    /// DnT,w, with C or Ctr if it says so; `door`: where a door is between them.
    Air {
        least: i32,
        with: Option<&'static str>,
        door: Option<i32>,
    },
    /// L'nT,w.
    Steps { most: i32 },
}

impl std::fmt::Display for Calm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Calm::Air { least, with, door } => {
                write!(f, "DnT {least}")?;
                with.map_or(Ok(()), |w| write!(f, " with {w}"))?;
                door.map_or(Ok(()), |d| write!(f, " door {d}"))
            }
            Calm::Steps { most } => write!(f, "{most}"),
        }
    }
}

/// A thing rules ask of parts.
pub trait Ask: std::fmt::Display {
    /// What the line and `by` call it.
    fn word(&self) -> &'static str;
}

impl Ask for Fire {
    fn word(&self) -> &'static str {
        "fire"
    }
}

impl Ask for Quiet {
    fn word(&self) -> &'static str {
        match self.with {
            None => "sound",
            Some("C") => "sound with C",
            Some(_) => "sound with Ctr",
        }
    }
}

impl Ask for Calm {
    fn word(&self) -> &'static str {
        match self {
            Calm::Steps { .. } => "steps",
            Calm::Air { with: None, .. } => "sound",
            Calm::Air {
                with: Some("C"), ..
            } => "sound with C",
            Calm::Air { .. } => "sound with Ctr",
        }
    }
}

impl Asked {
    pub fn word(&self) -> &'static str {
        match self {
            Asked::Fire(x) => x.word(),
            Asked::Sound(x) => x.word(),
            Asked::Room(x) => x.word(),
        }
    }
}

/// Which way the blades of a screen run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blades {
    /// Upright.
    Fins,
    /// Level.
    Louvres,
}

/// How a curtain wall is divided. Mullions stand on the axes that cross it.
#[derive(Debug, Clone, PartialEq)]
pub struct Curtain {
    /// Width of mullions and transoms as seen from the front; they are as deep as the wall.
    pub mullion: Mm,
    /// Largest distance between mullions.
    pub every: Mm,
    /// Height of the opaque panel at the head, in front of beams and ceiling; 0 for none.
    pub spandrel: Mm,
    /// Look or material of the panel at the head, if the type names one.
    pub head: Option<String>,
    /// Looks or materials of the panels along the wall, over and over; empty for glass.
    pub panels: Vec<String>,
    /// By how many panels the row moves on with every storey.
    pub shift: usize,
    /// Nothing but blades, `mullion` thick and `every` apart: a screen in front of a facade.
    pub blades: Option<Blades>,
}

impl WallType {
    /// Thickness of the layer that carries.
    pub fn core(&self) -> Mm {
        core_thickness(&self.layers, self.thickness)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SlabType {
    /// Of all layers.
    pub thickness: Mm,
    /// Of the core.
    pub material: String,
    /// From the top down; empty for a slab of one material.
    pub layers: Vec<Layer>,
}

impl SlabType {
    /// Thickness of the layer that carries.
    pub fn core(&self) -> Mm {
        core_thickness(&self.layers, self.thickness)
    }
}

/// What the rooms of one usage wear.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RoomFinish {
    pub floor: Option<String>,
    /// What the floor takes away of steps: ΔLw of its test, in dB.
    pub takes: Option<i32>,
    /// Pipes that warm it, so many mm apart.
    pub warm: Option<Mm>,
    pub walls: Option<String>,
    pub ceiling: Option<String>,
    /// At the foot of the walls.
    pub skirting: Option<String>,
    /// How far the ceiling hangs below the slab.
    pub drop: Mm,
    /// Its lower edge along the walls.
    pub border: Option<Border>,
}

/// A side of a room as the plan shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Along {
    North,
    East,
    South,
    West,
}

impl Along {
    pub const ALL: [Along; 4] = [Along::North, Along::East, Along::South, Along::West];

    pub fn word(self) -> &'static str {
        match self {
            Along::North => "north",
            Along::East => "east",
            Along::South => "south",
            Along::West => "west",
        }
    }

    /// How far a place lies to that side.
    pub fn far(self, q: Point2) -> Mm {
        match self {
            Along::North => q.y,
            Along::East => q.x,
            Along::South => -q.y,
            Along::West => -q.x,
        }
    }
}

/// A strip of ceiling that would do, along that side and so wide.
pub type Strip = (Along, Mm);

/// A band of a ceiling along the walls of a room that hangs lower than the rest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Border {
    /// Along the wall that is farthest to that side; `None`: along all.
    pub side: Option<Along>,
    pub width: Mm,
    /// How far it hangs below the slab.
    pub drop: Mm,
    /// A line of light lies in it and shines on the field.
    pub cove: bool,
}

/// Cross-section of a column or beam.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Section {
    /// Width (local x) by depth (local y), e.g. `600x600`.
    Rect {
        width: Mm,
        depth: Mm,
    },
    Circle {
        diameter: Mm,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct ColumnType {
    pub section: Section,
    pub material: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BeamType {
    pub section: Section,
    pub material: String,
}

/// Frame of a window or door and the panes (or leaves) in it.
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    /// Width of the frame members as seen from the front.
    pub width: Mm,
    /// Panes across and up; leaves of a door across.
    pub panes: (u32, u32),
    pub material: String,
    /// Panes are glass; otherwise they are of the frame's material.
    pub glass: bool,
    /// The panes are sashes on two tracks: every other one slides before the one beside it.
    pub tracks: bool,
}

impl Frame {
    /// What a window gets when its type does not say: a sash per 1200 mm.
    pub fn window(width: Mm, height: Mm) -> Self {
        Frame {
            width: 60f64.min(width / 10.0).min(height / 10.0),
            panes: ((width / 1200.0).ceil().max(1.0) as u32, 1),
            material: "aluminium".into(),
            glass: true,
            tracks: false,
        }
    }

    /// What a door gets when its type does not say: two leaves from 1400 mm on.
    pub fn door(width: Mm, height: Mm) -> Self {
        Frame {
            width: 50f64.min(width / 10.0).min(height / 10.0),
            panes: (if width >= 1400.0 { 2 } else { 1 }, 1),
            material: "wood".into(),
            glass: false,
            tracks: false,
        }
    }

    /// The frame, equally wide all around one pane, that leaves `share` of the hole to glass:
    /// all that an imported window or door tells. No glass if the share is not known.
    pub fn glazed(width: Mm, height: Mm, share: Option<f64>, sill: bool) -> Self {
        let g = share.filter(|g| *g > 0.0 && *g <= 1.0);
        let k = if sill { 2.0 } else { 1.0 };
        // (width - 2f)(height - kf) = g · width · height
        let b = k * width + 2.0 * height;
        let rest = width * height * (1.0 - g.unwrap_or(1.0));
        Frame {
            width: (b - (b * b - 8.0 * k * rest).max(0.0).sqrt()) / (4.0 * k),
            panes: (1, 1),
            material: String::new(),
            glass: g.is_some(),
            tracks: false,
        }
    }

    /// As [`Frame::glazed`] for a door of so many leaves, its bars as wide as its frame.
    pub fn leaves((width, height): (Mm, Mm), share: Option<f64>, n: u32) -> Self {
        let one = Frame::glazed(width, height, share, false);
        if n < 2 {
            return one;
        }
        // (width - (n + 1)f)(height - f) = g · width · height
        let k = f64::from(n) + 1.0;
        let b = width + k * height;
        let rest = width * height * (1.0 - share.filter(|_| one.glass).unwrap_or(1.0));
        Frame {
            width: (b - (b * b - 4.0 * k * rest).max(0.0).sqrt()) / (2.0 * k),
            panes: (n, 1),
            ..one
        }
    }

    /// Clear size of one pane in a hole of the given size; not positive if the frame leaves no
    /// room. `sill`: the frame also runs along the bottom.
    pub fn pane(&self, width: Mm, height: Mm, sill: bool) -> (Mm, Mm) {
        let (c, r) = (f64::from(self.panes.0), f64::from(self.panes.1));
        let bars = if sill { r + 1.0 } else { r };
        (
            (width - (c + 1.0) * self.width) / c,
            (height - bars * self.width) / r,
        )
    }

    /// Glass in one window or door of the given size, in mm².
    pub fn glass_area(&self, width: Mm, height: Mm, sill: bool) -> Mm {
        if self.tracks {
            // every sash has stiles of its own, which cover those of its neighbours
            let n = f64::from(self.panes.0);
            let wide = width - (n + 3.0) * self.width;
            return wide.max(0.0) * (height - 3.0 * self.width).max(0.0);
        }
        let (w, h) = self.pane(width, height, sill);
        if self.glass {
            w * h * f64::from(self.panes.0 * self.panes.1)
        } else {
            0.0
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DoorType {
    pub width: Mm,
    pub height: Mm,
    pub frame: Frame,
    /// Two leaves that slide apart instead of one or two that turn; of glass in panes: sashes on tracks.
    pub slides: bool,
    /// Its foot over the floor.
    pub sill: Mm,
}

impl DoorType {
    /// One that begins more than a high step over the floor is a hatch: no way for people.
    pub fn hatch(&self) -> bool {
        self.sill > 300.0
    }

    /// How wide it stands open, from jamb to jamb: of sashes on tracks only what slides away.
    pub fn passage(&self) -> Mm {
        let n = self.frame.panes.0;
        match self.frame.tracks {
            true => self.width * f64::from(n / 2) / f64::from(n),
            false => self.width,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct WindowType {
    pub width: Mm,
    pub height: Mm,
    /// Default sill height above the level; a window may override it.
    pub sill: Mm,
    /// Largest pane of a ribbon window, which is as wide as its stretch of wall: the windows are
    /// of types made from this one, named with their width (`RB-18600`).
    pub every: Option<Mm>,
    pub frame: Frame,
    /// How its panes open, if the model says so: one of [`WINDOW_OPENS`].
    pub opens: Option<&'static str>,
}

/// The ways the panes of a window open.
pub const WINDOW_OPENS: [&str; 5] = ["turn", "tilt", "tilt-turn", "slide", "fixed"];

/// What fills a railing between its posts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Infill {
    Bars,
    Glass,
    Open,
}

impl Infill {
    pub const ALL: [(Infill, &str); 3] = [
        (Infill::Bars, "bars"),
        (Infill::Glass, "glass"),
        (Infill::Open, "open"),
    ];
}

#[derive(Debug, Clone, PartialEq)]
pub struct RailingType {
    pub height: Mm,
    /// Side of a square post; the hand rail is as wide.
    pub post: Mm,
    /// Largest distance between posts.
    pub every: Mm,
    pub infill: Infill,
    pub material: String,
}

/// What a stair is made of. One of concrete is cast with a leaning slab; any other has treads
/// between two strings.
#[derive(Debug, Clone, PartialEq)]
pub struct StairType {
    pub material: String,
    /// Of a tread; of the leaning slab of a cast one, at right angles to it.
    pub thickness: Mm,
    /// Nothing closes it between one tread and the next.
    pub open: bool,
    /// Material of the strings.
    pub strings: String,
}

impl StairType {
    /// One casts it.
    pub fn cast(&self) -> bool {
        self.material == "concrete"
    }
}

/// A lift: what its maker's sheet says.
#[derive(Debug, Clone, PartialEq)]
pub struct LiftType {
    /// The car from inside: along its door, and into it.
    pub width: Mm,
    pub depth: Mm,
    pub height: Mm,
    /// Type of the doors on the floors.
    pub door: String,
    pub persons: u32,
    /// Metres a second.
    pub speed: f64,
}

/// A pad has a size, a strip a width, a raft neither.
#[derive(Debug, Clone, PartialEq)]
pub struct FootingType {
    pub size: Option<(Mm, Mm)>,
    pub width: Option<Mm>,
    pub thickness: Mm,
    pub material: String,
}

/// Furniture bimowl can build from sizes: word, then width, depth and height of a usual one.
pub const PIECES: [(&str, [Mm; 3]); 44] = [
    ("sofa", [2200.0, 950.0, 800.0]),
    ("armchair", [850.0, 850.0, 800.0]),
    ("coffee-table", [1100.0, 600.0, 400.0]),
    ("table", [1600.0, 900.0, 750.0]),
    ("chair", [450.0, 520.0, 850.0]),
    ("bed", [1600.0, 2100.0, 950.0]),
    ("nightstand", [450.0, 400.0, 500.0]),
    ("wardrobe", [1800.0, 600.0, 2200.0]),
    ("shelf", [900.0, 350.0, 2000.0]),
    ("lowboard", [1800.0, 400.0, 500.0]),
    ("kitchen", [2400.0, 600.0, 900.0]),
    ("desk", [1400.0, 700.0, 740.0]),
    ("toilet", [380.0, 680.0, 800.0]),
    ("basin", [600.0, 480.0, 850.0]),
    ("bath", [1700.0, 750.0, 580.0]),
    ("shower", [900.0, 900.0, 2000.0]),
    ("rug", [2400.0, 1700.0, 10.0]),
    ("round-table", [900.0, 900.0, 350.0]),
    ("floor-lamp", [360.0, 360.0, 1600.0]),
    ("pendant", [450.0, 450.0, 260.0]),
    ("plant", [500.0, 500.0, 1300.0]),
    ("art", [700.0, 30.0, 900.0]),
    // a tall one reaches nearly to the floor
    ("mirror", [600.0, 30.0, 900.0]),
    ("panel", [2400.0, 50.0, 2700.0]),
    ("curtain", [2400.0, 150.0, 2700.0]),
    ("corner-sofa", [2700.0, 1700.0, 800.0]),
    ("corner-kitchen", [2700.0, 1800.0, 900.0]),
    ("office-chair", [620.0, 620.0, 950.0]),
    ("open-wardrobe", [1800.0, 600.0, 2200.0]),
    ("washer", [600.0, 600.0, 850.0]),
    ("balcony-set", [1500.0, 650.0, 740.0]),
    ("planter", [1000.0, 350.0, 800.0]),
    // for a garden or a terrace
    ("lounger", [700.0, 1950.0, 850.0]),
    ("parasol", [2700.0, 2700.0, 2600.0]),
    ("bench", [1600.0, 550.0, 820.0]),
    ("radiator", [1200.0, 100.0, 600.0]),
    ("boiler", [450.0, 350.0, 750.0]),
    // where the loops of warm floors begin
    ("manifold", [600.0, 110.0, 600.0]),
    // keeps cold water
    ("tank", [1000.0, 1000.0, 1500.0]),
    // what blows cold air, high on a wall
    ("cooler", [800.0, 200.0, 300.0]),
    // brings air from outside and gets heat back from what goes out
    ("air-unit", [1800.0, 900.0, 1500.0]),
    // where water comes in
    ("meter", [300.0, 120.0, 200.0]),
    // where the circuits of a home begin
    ("fuseboard", [400.0, 110.0, 600.0]),
    // whatever has no shape of its own here
    ("box", [600.0, 600.0, 600.0]),
];

/// A piece of furniture or sanitary ware.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PieceType {
    /// One of the words of [`PIECES`].
    pub shape: &'static str,
    /// Along its back.
    pub width: Mm,
    /// From back to front.
    pub depth: Mm,
    pub height: Mm,
}

impl PieceType {
    /// The usual one of a word, or of another word for it.
    pub fn built_in(word: &str) -> Option<PieceType> {
        let of = |word: &str| PIECES.iter().find(|x| x.0 == word);
        // the table of words is read only for one that is not known: layouts ask very often
        let (shape, [width, depth, height]) =
            *of(word).or_else(|| of(super::usual("piece", word)))?;
        Some(PieceType {
            shape,
            width,
            depth,
            height,
        })
    }

    /// Whether one sits on it.
    pub fn seat(&self) -> bool {
        [
            "sofa",
            "corner-sofa",
            "armchair",
            "chair",
            "office-chair",
            "bench",
        ]
        .contains(&self.shape)
    }

    /// Whether seats turn to it.
    pub fn table(&self) -> bool {
        ["table", "coffee-table", "desk", "round-table"].contains(&self.shape)
    }

    /// Takes no floor: a rug, what is on a wall or hangs from the ceiling, or a parasol with a table round its pole.
    pub fn flat(&self) -> bool {
        [
            "rug", "art", "mirror", "panel", "curtain", "pendant", "cooler", "parasol",
        ]
        .contains(&self.shape)
    }

    /// Lines a wall, so that whatever stands there stands before it.
    pub fn lining(&self) -> bool {
        ["panel", "curtain"].contains(&self.shape)
    }

    /// How deep the two arms are of a piece that turns a corner.
    pub fn arm(&self) -> Option<Mm> {
        match self.shape {
            "corner-sofa" => Some(950.0),
            "corner-kitchen" => Some(600.0),
            _ => None,
        }
    }

    /// Joined to water or drain.
    pub fn sanitary(&self) -> bool {
        ["toilet", "basin", "bath", "shower", "washer"].contains(&self.shape)
    }

    /// Gives heat to its room.
    pub fn heater(&self) -> bool {
        self.shape == "radiator"
    }

    /// Takes heat out of its room.
    pub fn cooler(&self) -> bool {
        self.shape == "cooler"
    }

    /// Fitted to its place: one does not carry it from room to room.
    pub fn fitted(&self) -> bool {
        [
            "kitchen",
            "corner-kitchen",
            "wardrobe",
            "open-wardrobe",
            "radiator",
            "boiler",
            "tank",
            "manifold",
            "cooler",
            "air-unit",
            "meter",
            "fuseboard",
        ]
        .contains(&self.shape)
    }
}

/// What `type piece … model "togo.glb" maker "…"` says about a product one can buy. The file is
/// the user's own; it is read where it lies and goes into no output but pictures.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Product {
    /// A glTF or GLB file, from where the model was started.
    pub model: Option<String>,
    pub maker: Option<String>,
    pub code: Option<String>,
    /// What its files may be used for, in the words of the author.
    pub licence: Option<String>,
    /// Of one, in the currency of the price book.
    pub price: Option<f64>,
    /// How far the file is turned to the left, in degrees, so that its front is in front.
    pub turn: u32,
    /// Metres to a unit of the file.
    pub scale: f64,
    /// Where the type is written: file, line and column.
    pub at: (String, u32, u32),
}

/// A duct, pipe or cable tray in section: `Rect` is width by height.
#[derive(Debug, Clone, PartialEq)]
pub struct RunType {
    pub section: Section,
    /// What is in it: air, water, power, …
    pub medium: String,
    pub material: String,
    /// What a hole in a wall is wider and higher on each side.
    pub sleeve: Mm,
}

impl RunType {
    /// Width and height of the box around it.
    pub fn size(&self) -> (Mm, Mm) {
        match self.section {
            Section::Rect { width, depth } => (width, depth),
            Section::Circle { diameter } => (diameter, diameter),
        }
    }

    /// Length of its outline in section.
    pub fn girth(&self) -> Mm {
        match self.section {
            Section::Rect { width, depth } => 2.0 * (width + depth),
            Section::Circle { diameter } => std::f64::consts::PI * diameter,
        }
    }
}

/// Patterns a look can have in a rendered picture.
pub const TEXTURES: [&str; 8] = [
    "brick", "concrete", "plaster", "wood", "grass", "asphalt", "paving", "earth",
];

/// Lines that divide a surface, from the origin of the grid and the level at 0: boards, panels, seams.
/// A side of 0 has none.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Joints {
    /// From one upright line to the next.
    pub wide: Mm,
    /// From one level line to the next.
    pub high: Mm,
}

impl std::fmt::Display for Joints {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match (self.wide, self.high) {
            (w, 0.0) => write!(f, "upright {w}"),
            (0.0, h) => write!(f, "lying {h}"),
            (w, h) => write!(f, "{w}x{h}"),
        }
    }
}

/// How a surface looks. Colour is sRGB; the numbers are 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Finish {
    pub colour: [u8; 3],
    pub rough: f64,
    pub metal: f64,
    pub opacity: f64,
    /// One of [`TEXTURES`]; it gives the pattern, `colour` stays the mean colour.
    pub texture: Option<&'static str>,
    pub joints: Option<Joints>,
}

impl Finish {
    /// The look of a material word nobody described.
    pub fn built_in(word: &str) -> Option<Finish> {
        let (colour, rough, metal, opacity) = match word {
            "concrete" => ([184, 184, 176], 0.9, 0.0, 1.0),
            "masonry" | "brick" => ([201, 127, 93], 0.9, 0.0, 1.0),
            "glass" => ([158, 201, 226], 0.05, 0.0, 0.45),
            "mirror" => ([206, 214, 218], 0.03, 1.0, 1.0),
            "gypsum" | "plaster" => ([238, 238, 234], 0.8, 0.0, 1.0),
            "wood" | "timber" => ([139, 90, 43], 0.6, 0.0, 1.0),
            "glulam" | "clt" | "lvl" | "spruce" | "fir" => ([214, 186, 142], 0.65, 0.0, 1.0),
            "larch" | "pine" => ([184, 132, 84], 0.7, 0.0, 1.0),
            // what floors are made of
            "oak" | "oakwood" | "parquet" | "laminate" => ([186, 150, 108], 0.55, 0.0, 1.0),
            "ash" | "beech" | "maple" => ([212, 184, 146], 0.55, 0.0, 1.0),
            "walnut" => ([98, 68, 46], 0.5, 0.0, 1.0),
            "marble" => ([232, 229, 222], 0.15, 0.0, 1.0),
            "limestone" => ([214, 200, 176], 0.5, 0.0, 1.0),
            "granite" | "slate" => ([104, 104, 106], 0.35, 0.0, 1.0),
            "terrazzo" => ([208, 204, 196], 0.25, 0.0, 1.0),
            "porcelain" => ([222, 219, 212], 0.25, 0.0, 1.0),
            "vinyl" | "linoleum" | "epoxy" => ([170, 168, 160], 0.45, 0.0, 1.0),
            "cork" => ([190, 146, 98], 0.85, 0.0, 1.0),
            "steel" => ([120, 130, 140], 0.4, 1.0, 1.0),
            "aluminium" | "aluminum" => ([176, 180, 184], 0.35, 1.0, 1.0),
            "grass" => ([118, 142, 88], 1.0, 0.0, 1.0),
            "hedge" => ([74, 104, 56], 1.0, 0.0, 1.0),
            "shrubs" => ([104, 128, 78], 1.0, 0.0, 1.0),
            "asphalt" => ([92, 94, 98], 0.95, 0.0, 1.0),
            "earth" => ([158, 156, 134], 1.0, 0.0, 1.0),
            "paving" => ([190, 184, 172], 0.9, 0.0, 1.0),
            "pool" => ([92, 158, 172], 0.04, 0.0, 1.0),
            // what one sees the floor of a pool through
            "pool-water" => ([66, 150, 172], 0.04, 0.0, 0.5),
            "leaves" => ([104, 128, 74], 1.0, 0.0, 1.0),
            "massing" => ([214, 222, 232], 0.9, 0.0, 1.0),
            "render" => ([226, 220, 206], 0.95, 0.0, 1.0),
            "paint" | "board" => ([242, 242, 240], 0.7, 0.0, 1.0),
            "stone" => ([206, 196, 176], 0.8, 0.0, 1.0),
            "tile" => ([214, 210, 202], 0.35, 0.0, 1.0),
            "screed" => ([168, 166, 160], 0.9, 0.0, 1.0),
            "carpet" => ([120, 124, 132], 1.0, 0.0, 1.0),
            "fabric" => ([150, 148, 142], 1.0, 0.0, 1.0),
            "linen" => ([236, 233, 226], 1.0, 0.0, 1.0),
            "sheer" => ([232, 226, 214], 1.0, 0.0, 1.0),
            "leaf" => ([62, 88, 52], 0.5, 0.0, 1.0),
            "paper" => ([240, 236, 226], 0.9, 0.0, 1.0),
            "clay" => ([172, 96, 66], 0.9, 0.0, 1.0),
            // both shine in pictures with lamps on
            "light" | "shade" => ([255, 222, 178], 0.8, 0.0, 1.0),
            "ceramic" => ([246, 246, 244], 0.15, 0.0, 1.0),
            "stud" => ([150, 156, 162], 0.5, 1.0, 1.0),
            "wool" => ([222, 206, 140], 1.0, 0.0, 1.0),
            "eps" | "xps" => ([232, 236, 240], 0.9, 0.0, 1.0),
            "membrane" => ([60, 62, 66], 0.8, 0.0, 1.0),
            // what runs in ducts, pipes and trays, told apart by colour
            "air" => ([86, 140, 196], 0.45, 0.3, 1.0),
            "water" => ([46, 150, 170], 0.4, 0.0, 1.0),
            "drain" => ([142, 104, 74], 0.5, 0.0, 1.0),
            "heating" => ([196, 74, 60], 0.4, 0.0, 1.0),
            "gas" => ([222, 190, 62], 0.4, 0.0, 1.0),
            "power" => ([222, 132, 48], 0.45, 0.3, 1.0),
            "data" => ([132, 96, 168], 0.45, 0.3, 1.0),
            _ => return None,
        };
        let pattern = match kin(word) {
            "masonry" => "brick",
            "gypsum" | "render" => "plaster",
            "timber" => "wood",
            "oak" | "oakwood" | "parquet" | "laminate" | "ash" | "beech" | "maple" | "walnut" => {
                "wood"
            }
            w => w,
        };
        Some(Finish {
            colour,
            rough,
            metal,
            opacity,
            texture: TEXTURES.into_iter().find(|t| *t == pattern),
            joints: None,
        })
    }
}

/// The looks a type asks for, by name: all over, and on the sides of a wall.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Worn {
    pub look: Option<String>,
    pub outside: Option<String>,
    pub inside: Option<String>,
}

/// All types of a project, by name. Sorted maps keep iteration deterministic (D-011).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Types {
    pub wall: BTreeMap<String, WallType>,
    pub slab: BTreeMap<String, SlabType>,
    pub column: BTreeMap<String, ColumnType>,
    pub beam: BTreeMap<String, BeamType>,
    pub door: BTreeMap<String, DoorType>,
    pub window: BTreeMap<String, WindowType>,
    pub railing: BTreeMap<String, RailingType>,
    pub stair: BTreeMap<String, StairType>,
    pub lift: BTreeMap<String, LiftType>,
    pub footing: BTreeMap<String, FootingType>,
    pub drain: BTreeMap<String, super::DrainType>,
    /// Ducts, pipes and trays.
    pub run: BTreeMap<(Kind, String), RunType>,
    /// Declared ones; see [`Types::piece`].
    pub pieces: BTreeMap<String, PieceType>,
    /// Pieces that are products, by the name of the type.
    pub products: BTreeMap<String, Product>,
    /// `look` statements; a material word or a type refers to them.
    pub looks: BTreeMap<String, Finish>,
    /// Types that ask for a look.
    pub worn: BTreeMap<(Kind, String), Worn>,
    /// Looks by the word of a `style`: `wood`, `sofa`, `cushion`.
    pub style: BTreeMap<String, String>,
    /// `finish` statements by the usage of the space.
    pub finishes: BTreeMap<String, RoomFinish>,
    /// What single rooms wear that differ from their use, whole, by id: `L00/space/hall`. See
    /// [`super::Project::worn`].
    pub rooms: BTreeMap<String, RoomFinish>,
    /// Types of walls that say whether they carry: `bears`, `bears no`.
    pub bears: BTreeMap<String, bool>,
    /// `density` of types that give one, in kg/m³; the others weigh what their material does.
    pub density: BTreeMap<(Kind, String), f64>,
    /// `u` of walls, slabs, doors and windows that give one, in W/m²K.
    pub u: BTreeMap<(Kind, String), f64>,
    /// Share of the sun that glass lets pass (`g 0.55`).
    pub passes: BTreeMap<(Kind, String), f64>,
    /// `fire` of walls, slabs, columns, beams, doors and windows that say one.
    pub fire: BTreeMap<(Kind, String), Fire>,
    /// `sound` of walls, slabs, doors and windows that say one.
    pub sound: BTreeMap<(Kind, String), Sound>,
    /// `conducts` lines: heat conductivity of a material word, in W/mK.
    pub conducts: BTreeMap<String, f64>,
    /// `vapour` lines: how hard it is for vapour to get through a material word.
    pub vapour: BTreeMap<String, Vapour>,
    /// `type lamp` lines. [`LIGHT`] is every light without a type, [`COVE`] a metre of the lit border.
    pub lamps: BTreeMap<String, Lamp>,
    /// Where their light goes, of those with a `file`.
    pub photos: BTreeMap<String, std::sync::Arc<bimowl_photo::Photo>>,
    /// `watts` of radiators and boilers that give them.
    pub watts: BTreeMap<String, f64>,
    /// Hot water a boiler keeps, or cold a tank, in litres.
    pub litres: BTreeMap<String, f64>,
    /// `cools` of units that do, in W.
    pub cools: BTreeMap<String, f64>,
    /// Of units for air: m³ an hour they move, and the share of heat they get back (0 to 1).
    pub moves: BTreeMap<String, f64>,
    pub recovers: BTreeMap<String, f64>,
}

/// What a lamp gives and takes; of [`COVE`] each metre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lamp {
    pub lumens: f64,
    pub watts: f64,
    /// What it looks like, one of [`LAMPS`], and how wide or long.
    pub shape: &'static str,
    pub size: Mm,
}

/// What a lamp can look like, with its usual size: a hole in the ceiling, a round and a square plate and a
/// line under it, a shade on a cable.
pub const LAMPS: [(&str, Mm); 5] = [
    ("spot", 90.0),
    ("ring", 600.0),
    ("panel", 600.0),
    ("line", 1200.0),
    ("pendant", 400.0),
];

/// The type of lamp that a light has which names none, and that of the line of light in a border.
pub const LIGHT: &str = "light";
pub const COVE: &str = "cove";

/// What a radiator of panels gives for each m³ of its box, in W, with water of 75 and 65 degrees: one of
/// 1000 x 600 x 100 mm (22/600/1000) has 1,672 W in the catalogue of its maker, by EN 442.
const PANELS: f64 = 27_000.0;
/// Share of its box a tank keeps: walls, air over the water and what stays under the tap are not of it.
const FULL: f64 = 0.8;
/// The usual small unit on a wall (9,000 BTU an hour), in W.
const UNIT: f64 = 2500.0;

impl Types {
    /// What a radiator gives, in W, and whether its type says so; `None` for other pieces.
    pub fn heats(&self, name: &str) -> Option<(f64, bool)> {
        let t = self.piece(name).filter(PieceType::heater)?;
        let usual = t.width * t.depth * t.height / 1e9 * PANELS;
        let own = self.watts.get(name).copied();
        Some((own.unwrap_or(usual), own.is_some()))
    }

    /// What a unit takes out of its room, in W, and whether its type says so; `None` for other pieces.
    pub fn cools(&self, name: &str) -> Option<(f64, bool)> {
        self.piece(name).filter(PieceType::cooler)?;
        let own = self.cools.get(name).copied();
        Some((own.unwrap_or(UNIT), own.is_some()))
    }

    /// Cold water a tank keeps, in litres, and whether its type says so; `None` for other pieces.
    pub fn keeps(&self, name: &str) -> Option<(f64, bool)> {
        let t = self.piece(name).filter(|t| t.shape == "tank")?;
        let usual = t.width * t.depth * t.height / 1e6 * FULL;
        let own = self.litres.get(name).copied();
        Some((own.unwrap_or((usual / 10.0).floor() * 10.0), own.is_some()))
    }

    /// A wall of blades, which stands free in front of a facade.
    pub fn screen(&self, e: &ElementData) -> bool {
        let ElementData::Wall(w) = e else {
            return false;
        };
        let curtain = self.wall.get(&w.wall_type).and_then(|t| t.curtain.as_ref());
        curtain.is_some_and(|c| c.blades.is_some())
    }

    /// A declared piece, or the usual one of its word.
    pub fn piece(&self, name: &str) -> Option<PieceType> {
        let own = self.pieces.get(name).copied();
        own.or_else(|| PieceType::built_in(name))
    }

    /// Whether a word has a look: declared or built in.
    pub fn shows(&self, word: &str) -> bool {
        self.looks.contains_key(word) || Finish::built_in(word).is_some()
    }

    /// Whether a panel of this look or material is glass: one sees through.
    pub fn glass(&self, word: &str) -> bool {
        match self.looks.get(word) {
            _ if word == "glass" => true,
            Some(look) => look.opacity < 1.0,
            None => Finish::built_in(word).is_some_and(|look| look.opacity < 1.0),
        }
    }
}

/// What a material word weighs, in kg/m³: usual values, a type's `density` says better.
pub fn density(material: &str) -> Option<f64> {
    Some(match kin(material) {
        "concrete" => 2500.0,
        "masonry" | "brick" => 1800.0,
        "gypsum" => 900.0,
        "plaster" => 1300.0,
        "glass" => 2500.0,
        "timber" => 500.0,
        "steel" => 7850.0,
        "aluminium" | "aluminum" => 2700.0,
        "render" => 1800.0,
        "screed" => 2000.0,
        "stone" => 2600.0,
        "tile" => 2200.0,
        "board" => 750.0,
        // steel studs and tracks spread over the whole layer
        "stud" => 40.0,
        "wool" => 60.0,
        "eps" => 20.0,
        "xps" => 35.0,
        "membrane" => 1100.0,
        "carpet" => 300.0,
        "air" => 0.0,
        _ => return None,
    })
}

impl Types {
    /// The look of a look name or material word; unknown words are light grey.
    pub fn finish(&self, word: &str) -> Finish {
        let known = self.looks.get(word).copied();
        known.or_else(|| Finish::built_in(word)).unwrap_or(Finish {
            colour: [200, 200, 200],
            rough: 0.9,
            metal: 0.0,
            opacity: 1.0,
            texture: None,
            joints: None,
        })
    }
}
