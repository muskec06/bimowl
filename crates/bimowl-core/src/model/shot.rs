// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Cameras named by where they stand: around the building, in a room or at a grid point.

use super::{Anchor, Mm, Point2};
use crate::math::Exact;
use std::fmt;

/// One of eight directions in plan; north is +y.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Compass(u8);

impl Compass {
    /// Clockwise from north.
    pub const NAMES: [&'static str; 8] = ["n", "ne", "e", "se", "s", "sw", "w", "nw"];

    /// `sw`; the four sides may be written out (`south`).
    pub fn parse(s: &str) -> Option<Self> {
        let s = match s {
            "north" => "n",
            "east" => "e",
            "south" => "s",
            "west" => "w",
            _ => s,
        };
        let i = Self::NAMES.iter().position(|n| *n == s)?;
        Some(Compass(i as u8))
    }

    /// Steps east and north, each -1, 0 or 1.
    pub fn steps(self) -> (f64, f64) {
        const E: [f64; 8] = [0.0, 1.0, 1.0, 1.0, 0.0, -1.0, -1.0, -1.0];
        let i = self.0 as usize;
        (E[i], E[(i + 2) % 8])
    }

    /// Unit vector in plan.
    pub fn dir(self) -> Point2 {
        let (x, y) = self.steps();
        let l = x.hypotenuse(y);
        Point2::new(x / l, y / l)
    }
}

impl fmt::Display for Compass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(Self::NAMES[self.0 as usize])
    }
}

/// Where a camera stands and what it looks at.
#[derive(Debug, Clone, PartialEq)]
pub enum Stand {
    /// Outside, looking at the building; `None`: as near as the whole building fits.
    Around { from: Compass, distance: Option<Mm> },
    /// At the far side of a room (element id of the space).
    Room { space: String, look: Compass },
    /// In a door of a room (element ids), looking across it.
    Door { space: String, door: String },
    /// At a grid point on a level.
    Grid {
        at: Anchor,
        level: String,
        look: Compass,
    },
}

/// Date and clock time at the site, without a year.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SunTime {
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
}

impl fmt::Display for SunTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            month,
            day,
            hour,
            minute,
        } = self;
        write!(f, "{month:02}-{day:02} {hour:02}:{minute:02}")
    }
}

/// The light of a photorealistic picture.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Mood {
    /// A clear sky with the sun of the shot.
    #[default]
    Day,
    /// After sunset: lamps are on and the ground is wet in places.
    Dusk,
    /// A grey sky without shadows.
    Overcast,
}

impl Mood {
    pub const ALL: [Mood; 3] = [Mood::Day, Mood::Dusk, Mood::Overcast];

    pub fn as_str(self) -> &'static str {
        match self {
            Mood::Day => "day",
            Mood::Dusk => "dusk",
            Mood::Overcast => "overcast",
        }
    }

    pub fn parse(s: &str) -> Option<Mood> {
        Self::ALL.into_iter().find(|m| m.as_str() == s)
    }
}

impl fmt::Display for Mood {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// What every shot has, wherever it stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lens {
    /// Above the ground outside, above the floor inside.
    pub eye: Mm,
    /// Focal length for a picture 36 mm wide; `None`: what suits the size of the room.
    pub focal: Option<Mm>,
    pub sun: Option<SunTime>,
    pub mood: Mood,
    /// Pixels.
    pub size: (u32, u32),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Shot {
    pub name: String,
    pub stand: Stand,
    pub lens: Lens,
}

/// As its line in a model.
impl fmt::Display for Shot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "shot {}", self.name)?;
        let (eye, focal) = match &self.stand {
            Stand::Around { from, distance } => {
                write!(f, " from {from}")?;
                if let Some(d) = distance {
                    write!(f, " distance {d}")?;
                }
                (1700.0, Some(28.0))
            }
            Stand::Room { space, look } => {
                write!(f, " in {space} look {look}")?;
                (1200.0, None)
            }
            Stand::Door { space, door } => {
                let door = door.rsplit('/').next().unwrap_or(door);
                write!(f, " in {space} from {door}")?;
                (1200.0, None)
            }
            Stand::Grid { at, level, look } => {
                write!(f, " at {}", at.grid)?;
                if (at.dx, at.dy) != (0.0, 0.0) {
                    write!(f, "+({},{})", at.dx, at.dy)?;
                }
                write!(f, " level {level} look {look}")?;
                (1500.0, Some(18.0))
            }
        };
        let l = &self.lens;
        if l.eye != eye {
            write!(f, " eye {}", l.eye)?;
        }
        if let Some(v) = l.focal.filter(|v| Some(*v) != focal) {
            write!(f, " lens {v}")?;
        }
        if let Some(t) = l.sun {
            write!(f, " sun {t}")?;
        }
        if l.mood != Mood::Day {
            write!(f, " mood {}", l.mood)?;
        }
        if l.size != (1920, 1080) {
            write!(f, " size {}x{}", l.size.0, l.size.1)?;
        }
        Ok(())
    }
}

/// A walk from shot to shot.
#[derive(Debug, Clone, PartialEq)]
pub struct Tour {
    pub name: String,
    pub shots: Vec<String>,
    pub seconds: f64,
}
