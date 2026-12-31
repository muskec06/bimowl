// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Rules that ask something of a wall, floor, door or window by the rooms it lies between: minutes of
//! fire, dB of sound.

use crate::{Names, Piece, Side};
use bimowl_core::model::{ElementData, Kind, PartRule, Project};
use bimowl_geom::Geometry;
use bimowl_qto::Takeoff;

/// Whether a piece lies between the two things a rule names.
pub fn lies(p: &Project, names: &Names, sides: [Side; 2], between: &[Vec<String>; 2]) -> bool {
    let [a, b] = between;
    let turned = [sides[1], sides[0]];
    a.iter()
        .flat_map(|a| b.iter().map(move |b| (a, b)))
        .any(|(a, b)| fits(p, names, sides, a, b) || fits(p, names, turned, a, b))
}

/// Whether the first of two rooms, which is above, is what the first of a rule names, and the other the other.
pub fn under(p: &Project, names: &Names, sides: [Side; 2], over: &[Vec<String>; 2]) -> bool {
    let [a, b] = over;
    let mut all = a.iter().flat_map(|a| b.iter().map(move |b| (a, b)));
    all.any(|(a, b)| fits(p, names, sides, a, b))
}

fn fits(p: &Project, names: &Names, [x, y]: [Side; 2], a: &str, b: &str) -> bool {
    let usage = |r: usize| match &p.elements[r].data {
        ElementData::Space(s) => s.usage.as_str(),
        _ => "",
    };
    let is = |side: Side, word: &str| match (side, word) {
        (Side::Out, "outside") => true,
        (Side::Room(r), "home") => names.home(r).is_some(),
        // of what comes below
        (Side::Room(_), "others") => true,
        (Side::Room(r), w) => usage(r) == w,
        _ => false,
    };
    if !is(x, a) || !is(y, b) {
        return false;
    }
    let (Side::Room(r), Side::Room(q)) = (x, y) else {
        return true;
    };
    match (a, b) {
        ("home", "home" | "others") | ("others", "home") => names.home(r) != names.home(q),
        ("others", _) | (_, "others") => usage(r) != usage(q),
        _ => r != q,
    }
}

/// What a rule finds: a type and the elements of it that say too little.
pub struct Fault<'a, T> {
    pub rule: &'a PartRule<T>,
    pub type_name: String,
    pub elements: Vec<usize>,
    /// What the first of them lies between, if the rule asks.
    pub sides: Option<[Side; 2]>,
}

impl<T> Fault<'_, T> {
    /// ` between home and others`, or nothing.
    pub fn place(&self) -> String {
        match &self.rule.between {
            Some([a, b]) => format!(" between {} and {}", a.join(", "), b.join(", ")),
            None => String::new(),
        }
    }

    /// `L00/door/d1`, or `3, first L00/door/d1`.
    pub fn which(&self, p: &Project) -> String {
        let first = p.elements[self.elements[0]].id();
        match self.elements.len() {
            1 => first.to_string(),
            n => format!("{n}, first {first}"),
        }
    }
}

/// Elements whose type does not meet what the rules ask of it where it stands.
pub fn faults<'a, T>(
    p: &'a Project,
    g: &Geometry,
    t: &Takeoff,
    rules: &'a [PartRule<T>],
    meets: impl Fn(&(Kind, String), &T) -> bool,
) -> Vec<Fault<'a, T>> {
    if rules.is_empty() {
        return Vec::new();
    }
    let pieces: Vec<Piece> = match rules.iter().any(|r| r.between.is_some()) {
        true => crate::pieces(p, g, t),
        false => Vec::new(),
    };
    let names = Names::of(p, g, &bimowl_homes::homes(p, g));
    let mut out: Vec<Fault<T>> = Vec::new();
    for rule in rules {
        let own = out.len();
        let mut say = |i: usize, sides: Option<[Side; 2]>| {
            let e = &p.elements[i];
            let Some(ty) = e.type_name().filter(|_| e.kind() == rule.kind) else {
                return;
            };
            if !rule.types.is_empty() && !rule.types.iter().any(|x| x == ty) {
                return;
            }
            if meets(&(rule.kind, ty.to_string()), &rule.least) {
                return;
            }
            match out[own..].iter_mut().find(|f| f.type_name == ty) {
                Some(f) if f.elements.contains(&i) => {}
                Some(f) => f.elements.push(i),
                None => out.push(Fault {
                    rule,
                    type_name: ty.to_string(),
                    elements: vec![i],
                    sides,
                }),
            }
        };
        match &rule.between {
            None => (0..p.elements.len()).for_each(|i| say(i, None)),
            Some(b) => {
                let there = pieces.iter().filter(|x| lies(p, &names, x.sides, b));
                there.for_each(|x| say(x.element, Some(x.sides)));
            }
        }
    }
    out
}
