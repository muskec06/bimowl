// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What makers of lamps say about their light: files IES LM-63 (1986 to 2019) and EULUMDAT, read into one
//! table of candela over all directions. The files come from outside: no count or number in them is trusted,
//! and an error names its line.
//!
//! Read up in the format pages of the Photometric Toolbox (docs.agi32.com), the DIAL support page on
//! EULUMDAT (evo.support-en.dial.de) and the description of IES files in the help of AutoCAD (help.autodesk.com).

mod curve;

pub use curve::svg;

mod eulumdat;
mod ies;
#[cfg(test)]
mod tests;

use bimowl_math::Exact;
use std::fmt;

/// The largest file, and the most angles one way.
pub const LARGEST: usize = 4 << 20;
const ANGLES: usize = 1500;
/// Brighter than any lamp there is, cd and lm.
const BRIGHTEST: f64 = 1e9;
/// Larger than any lamp there is, mm.
const LONGEST: f64 = 100_000.0;

/// What is wrong with a file, and on which line (from 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bad {
    pub line: usize,
    pub what: String,
}

impl fmt::Display for Bad {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.what)
    }
}

type Res<T> = Result<T, Bad>;

fn bad<T>(line: usize, what: impl Into<String>) -> Res<T> {
    Err(Bad {
        line,
        what: what.into(),
    })
}

/// Which of the two formats a file is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Ies,
    Eulumdat,
}

impl Format {
    pub fn name(self) -> &'static str {
        match self {
            Format::Ies => "IES LM-63",
            Format::Eulumdat => "EULUMDAT",
        }
    }
}

/// The opening the light comes out of, mm; of a round one `long` is its diameter and `wide` is 0.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Opening {
    pub long: f64,
    pub wide: f64,
    pub high: f64,
}

impl Opening {
    /// m² of it from straight below and from the side, that as the mean of all sides.
    pub fn seen(&self) -> [f64; 2] {
        let round = std::f64::consts::PI / 4.0;
        let (under, side) = match self.wide > 0.0 {
            true => (self.long * self.wide, (self.long + self.wide) / 2.0),
            false => (round * self.long * self.long, self.long),
        };
        [under / 1e6, side * self.high / 1e6]
    }
}

/// The light of a lamp in all directions.
#[derive(Debug, Clone, PartialEq)]
pub struct Photo {
    pub format: Format,
    /// What the file calls it, if it does.
    pub name: String,
    /// Lumens that leave it: as the file has them, else the sum over its candela.
    pub lumens: f64,
    /// That sum.
    pub summed: f64,
    /// Of what is in it; `None` where that is not known.
    pub bare: Option<f64>,
    pub watts: Option<f64>,
    pub opening: Opening,
    /// Angles round the axis down, from the length of the lamp, 0 to 360, both ends there.
    around: Vec<f64>,
    /// Angles from straight down (0) to straight up (180).
    up: Vec<f64>,
    /// Candela, for each angle around those of all angles up.
    candela: Vec<Vec<f64>>,
}

/// Reads a file by what is in it, whatever it is called.
pub fn read(bytes: &[u8]) -> Res<Photo> {
    if bytes.len() > LARGEST {
        return bad(1, format!("larger than {} MB", LARGEST >> 20));
    }
    // both formats are older than UTF-8; what names have beyond ASCII is most often Latin-1
    let text = match std::str::from_utf8(bytes) {
        Ok(t) => t.trim_start_matches('\u{feff}').to_string(),
        Err(_) => bytes.iter().map(|b| char::from(*b)).collect(),
    };
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    if lines.iter().all(|l| l.is_empty()) {
        return bad(1, "the file is empty");
    }
    match lines.iter().any(|l| l.starts_with("TILT=")) || lines[0].starts_with("IES") {
        true => ies::read(&lines),
        false => eulumdat::read(&lines),
    }
}

/// A number, with a decimal point or comma.
fn number(s: &str, line: usize, what: &str) -> Res<f64> {
    let v = s.trim().replace(',', ".").parse::<f64>().ok();
    match v.filter(|v| v.is_finite()) {
        Some(v) => Ok(v),
        None => bad(
            line,
            format!("{what}: a number is due, not \"{}\"", short(s)),
        ),
    }
}

fn between(v: f64, (least, most): (f64, f64), line: usize, what: &str) -> Res<f64> {
    match (least..=most).contains(&v) {
        true => Ok(v),
        false => bad(
            line,
            format!("{what}: {v} is not between {least} and {most}"),
        ),
    }
}

/// How many there are of something.
fn count(v: f64, most: usize, line: usize, what: &str) -> Res<usize> {
    between(v, (1.0, most as f64), line, what)?;
    match v.fract() == 0.0 {
        true => Ok(v as usize),
        false => bad(line, format!("{what}: {v} is no whole number")),
    }
}

fn short(s: &str) -> String {
    s.trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(40)
        .collect()
}

/// Angles that grow from one to the next.
fn grow(all: &[(f64, usize)], what: &str) -> Res<()> {
    match all.windows(2).find(|w| w[1].0 <= w[0].0) {
        Some(w) => bad(w[1].1, format!("{what}: {} after {}", w[1].0, w[0].0)),
        None => Ok(()),
    }
}

/// What a reader found.
struct Found {
    format: Format,
    name: String,
    /// Lumens that leave the lamp, and those of what is in it.
    lumens: Option<f64>,
    bare: Option<f64>,
    watts: Option<f64>,
    opening: Opening,
    /// Angle around and the place of its candela, unordered, some twice.
    around: Vec<(f64, usize)>,
    up: Vec<f64>,
    candela: Vec<Vec<f64>>,
}

impl Found {
    fn done(mut self) -> Photo {
        for a in &mut self.around {
            a.0 = (a.0 % 360.0 + 360.0) % 360.0;
        }
        self.around.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.around.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-6);
        // all the way round, whichever angle is the first
        let first = self.around[0];
        let last = self.around[self.around.len() - 1];
        if first.0 > 0.0 {
            // no plane at 0: what lies between the last and the first
            let far = first.0 + 360.0 - last.0;
            let part = (360.0 - last.0) / far;
            let mix = (self.candela[last.1].iter()).zip(&self.candela[first.1]);
            let mixed = mix.map(|(a, b)| a + (b - a) * part).collect();
            self.candela.push(mixed);
            self.around.insert(0, (0.0, self.candela.len() - 1));
        }
        self.around.push((360.0, self.around[0].1));
        let candela = self.around.iter().map(|a| self.candela[a.1].clone());
        let mut p = Photo {
            format: self.format,
            name: self.name,
            lumens: 0.0,
            summed: 0.0,
            bare: self.bare,
            watts: self.watts,
            opening: self.opening,
            candela: candela.collect(),
            around: self.around.iter().map(|a| a.0).collect(),
            up: self.up,
        };
        p.summed = p.sum();
        p.lumens = self.lumens.unwrap_or(p.summed);
        p
    }
}

/// The two places in `all` around `v` and how far it is from the first to the second.
fn place(all: &[f64], v: f64) -> (usize, usize, f64) {
    let k = all.partition_point(|a| *a <= v);
    if k == 0 {
        return (0, 0, 0.0);
    }
    if k == all.len() {
        return (k - 1, k - 1, 0.0);
    }
    (k - 1, k, (v - all[k - 1]) / (all[k] - all[k - 1]))
}

impl Photo {
    /// Candela in a direction: `around` from the length of the lamp, `up` from straight down, in degrees.
    pub fn candela(&self, around: f64, up: f64) -> f64 {
        let (first, last) = (self.up[0], self.up[self.up.len() - 1]);
        // nothing goes where the file has no angles
        if up < first - 1e-9 || up > last + 1e-9 {
            return 0.0;
        }
        let (a, b, s) = place(&self.around, (around % 360.0 + 360.0) % 360.0);
        let (c, d, t) = place(&self.up, up);
        let on = |k: usize| {
            let v = &self.candela[k];
            v[c] + (v[d] - v[c]) * t
        };
        on(a) + (on(b) - on(a)) * s
    }

    /// Lumens of all directions, exact for candela that change evenly from angle to angle.
    fn sum(&self) -> f64 {
        let one = |v: &[f64]| -> f64 {
            let steps = self.up.windows(2).zip(v.windows(2));
            let steps = steps.map(|(a, i)| {
                let (a, b) = (a[0].to_radians(), a[1].to_radians());
                let k = (i[1] - i[0]) / (b - a);
                // the integral of (i + k (x - a)) sin x
                i[0] * a.cosine() - i[1] * b.cosine() + k * (b.sine() - a.sine())
            });
            steps.sum()
        };
        let all: Vec<f64> = self.candela.iter().map(|v| one(v)).collect();
        let wide = self.around.windows(2).zip(all.windows(2));
        let wide = wide.map(|(a, v)| (a[1] - a[0]).to_radians() * (v[0] + v[1]) / 2.0);
        wide.sum()
    }

    pub fn brightest(&self) -> f64 {
        self.candela.iter().flatten().copied().fold(0.0, f64::max)
    }

    /// Share of the light that goes down.
    pub fn down(&self) -> f64 {
        let k = self.up.partition_point(|a| *a <= 90.0);
        if k == 0 || self.summed <= 0.0 {
            return 0.0;
        }
        let mut p = self.clone();
        p.up.truncate(k);
        p.candela.iter_mut().for_each(|v| v.truncate(k));
        if p.up[k - 1] < 90.0 && k < self.up.len() {
            p.up.push(90.0);
            let at = |a: &f64| self.candela(*a, 90.0);
            let edge: Vec<f64> = self.around.iter().map(at).collect();
            p.candela.iter_mut().zip(edge).for_each(|(v, e)| v.push(e));
        }
        (p.sum() / self.summed).clamp(0.0, 1.0)
    }

    /// The angle between both sides where half the brightest is left, along the lamp and across it;
    /// `None` where that is nowhere, or the brightest does not lie near the middle.
    pub fn beam(&self) -> [Option<f64>; 2] {
        [0.0, 90.0].map(|a| {
            let half = self.brightest() / 2.0;
            let side = |a: f64| {
                let mut before = (0.0, self.candela(a, 0.0));
                if before.1 < half {
                    return None;
                }
                for k in 1..=180 {
                    let now = (f64::from(k), self.candela(a, f64::from(k)));
                    if now.1 < half {
                        let part = (before.1 - half) / (before.1 - now.1);
                        return Some(before.0 + (now.0 - before.0) * part);
                    }
                    before = now;
                }
                None
            };
            Some(side(a)? + side(a + 180.0)?)
        })
    }

    /// The same all round.
    pub fn even(&self) -> bool {
        let first = &self.candela[0];
        let near = |v: &Vec<f64>| {
            v.iter()
                .zip(first)
                .all(|(a, b)| (a - b).abs() <= 0.01 * b.max(1.0))
        };
        self.candela.iter().all(near)
    }
}
