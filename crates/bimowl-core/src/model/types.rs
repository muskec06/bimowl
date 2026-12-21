// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Element types: named, reusable definitions that elements refer to by name.

use super::Mm;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct WallType {
    pub thickness: Mm,
    pub material: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SlabType {
    pub thickness: Mm,
    pub material: String,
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

#[derive(Debug, Clone, PartialEq)]
pub struct DoorType {
    pub width: Mm,
    pub height: Mm,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WindowType {
    pub width: Mm,
    pub height: Mm,
    /// Default sill height above the level; a window may override it.
    pub sill: Mm,
}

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
}
