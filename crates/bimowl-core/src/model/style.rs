// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Styles: named sets of looks for rooms and what stands in them, written in the language itself
//! (assets/styles.bimowl).

use super::{Finish, PIECES, RoomFinish, Types};
use crate::lang::ast::{File, StmtKind};
use std::collections::BTreeMap;
use std::sync::OnceLock;

const FILE: &str = include_str!("../../../../assets/styles.bimowl");

/// A style that sets nothing by itself: `style own: wood walnut, sofa sage`.
pub const OWN: &str = "own";

/// Words a style may set besides the shapes of [`PIECES`]: surfaces, stuffs of pieces, and what
/// only pictures have. A lamp shade shines, so its look is not for a style.
pub const STYLED: [&str; 21] = [
    "floor",
    "walls",
    "skirting",
    "wet-floor",
    "wet-walls",
    "door", // surfaces
    "wood",
    "fabric",
    "linen",
    "stone",
    "steel",
    "carpet",
    "sheer",
    "clay",
    "ceramic",
    "paper",
    "membrane", // stuffs
    "cushion",
    "accent",
    "throw",
    "pottery", // pictures
];

/// Uses of rooms one lives or works in; the public ways of a building keep their own.
pub const DRY: [&str; 24] = [
    "living",
    "lounge",
    "dining",
    "day",
    "kitchen",
    "bed",
    "bedroom",
    "master",
    "child",
    "guest",
    "room",
    "study",
    "office",
    "meeting",
    "waiting",
    "reception",
    "hall",
    "entrance",
    "landing",
    "dressing",
    "cafe",
    "canteen",
    "restaurant",
    "library",
];
pub const WET: [&str; 4] = ["bath", "bathroom", "shower", "wc"];

/// One style of the list.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Style {
    pub name: String,
    /// Look by word.
    pub sets: Vec<(String, String)>,
    pub looks: BTreeMap<String, Finish>,
}

/// The styles bimowl brings, in the order of the file.
pub fn styles() -> &'static [Style] {
    static ALL: OnceLock<Vec<Style>> = OnceLock::new();
    ALL.get_or_init(|| read(&crate::lang::parse("styles.bimowl", FILE).0))
}

fn read(file: &File) -> Vec<Style> {
    let (mut known, mut out) = (BTreeMap::new(), Vec::new());
    for s in &file.stmts {
        match &s.kind {
            StmtKind::Look { name, finish } => {
                known.insert(name.text.clone(), *finish);
            }
            StmtKind::Style { name, sets } => {
                let sets = sets.iter().map(|(a, b)| (a.text.clone(), b.text.clone()));
                let sets: Vec<(String, String)> = sets.collect();
                let looks = sets.iter().filter_map(|(_, w)| {
                    let look = known.get(w)?;
                    Some((w.clone(), *look))
                });
                out.push(Style {
                    name: name.text.clone(),
                    looks: looks.collect(),
                    sets,
                });
            }
            _ => {}
        }
    }
    out
}

/// Whether a style may set the look of this word.
pub fn styled(word: &str) -> bool {
    let lamp = ["floor-lamp", "pendant"].contains(&word);
    STYLED.contains(&word) || !lamp && PIECES.iter().any(|p| p.0 == word)
}

impl Types {
    /// Takes the looks of a style where the author has said nothing, then the author's own
    /// words over it.
    pub fn wear(&mut self, style: &Style, own: &[(String, String)]) {
        for (w, look) in &style.looks {
            self.looks.entry(w.clone()).or_insert(*look);
        }
        self.style.extend(style.sets.iter().cloned());
        self.style.extend(own.iter().cloned());
    }

    /// The look the style gives a stuff in a piece of that shape: the word of the shape counts
    /// for what the piece is mostly made of, before the word of the stuff.
    pub fn stuff(&self, shape: &str, main: bool, material: &str) -> Option<&str> {
        // a piece of a kind goes with its kind
        let kind = match shape {
            "corner-sofa" => "sofa",
            "corner-kitchen" => "kitchen",
            "open-wardrobe" => "wardrobe",
            "office-chair" => "chair",
            x => x,
        };
        let of = self.style.get(shape).or_else(|| self.style.get(kind));
        let whole = of.filter(|_| main);
        let look = whole.or_else(|| self.style.get(material));
        look.filter(|_| material != "glass").map(String::as_str)
    }

    /// Floors and walls of a room with that use, unless the author has given them.
    pub fn wear_room(&mut self, usage: &str) {
        let [floor, walls, skirting] = match usage {
            u if DRY.contains(&u) => ["floor", "walls", "skirting"],
            u if WET.contains(&u) => ["wet-floor", "wet-walls", ""],
            _ => return,
        };
        let get = |w: &str| self.style.get(w).cloned();
        let (floor, walls, skirting) = (get(floor), get(walls), get(skirting));
        if floor.is_none() && walls.is_none() && skirting.is_none() {
            return;
        }
        let f: &mut RoomFinish = self.finishes.entry(usage.to_string()).or_default();
        // tiles go down to the floor
        let tiled = f.walls.as_deref().is_some_and(|w| w.contains("tile"));
        f.skirting = f.skirting.take().or(skirting.filter(|_| !tiled));
        f.floor = f.floor.take().or(floor);
        f.walls = f.walls.take().or(walls);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_style_is_whole_and_changes_nothing_it_is_not_asked_to() {
        let (_, diags) = crate::lang::parse("styles.bimowl", FILE);
        assert!(diags.is_empty(), "{diags:?}");
        let all = styles();
        assert_eq!(all.len(), 6);
        for s in all {
            for must in ["floor", "walls", "wet-floor", "wood", "fabric", "accent"] {
                assert!(s.sets.iter().any(|x| x.0 == must), "{} {must}", s.name);
            }
            for (_, look) in &s.sets {
                assert!(s.looks.contains_key(look), "{}: no look {look}", s.name);
                // a word of the materials would change facades and structure too
                assert!(Finish::built_in(look).is_none(), "{look}");
            }
        }
    }
}
