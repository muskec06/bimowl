// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The semantic building model (docs/PROJECT.md §3).
//!
//! Elements refer to levels, grid references and types by name, never by raw coordinates.
//! Lengths are millimetres ([`Mm`], D-005). Element IDs come from the element's path (D-011).

mod arc;
mod builder;
pub mod dormer;
pub mod drain;
mod element;
mod grid;
mod id;
mod pack;
mod points;
pub(crate) mod project;
mod shot;
mod site;
pub mod style;
mod types;
mod words;
pub use pack::{PACKS, Pack};
pub use points::{POINTS, PointItem, Points, Rows};
pub use project::{
    AIR_RULES, Board, Climb, CompartmentRule, Demand, ExitRule, FIRE_KINDS, HEAT_PARTS, HeatRule,
    HomeLine, LANGUAGES, Load, Most, Office, OnBoard, Origin, PartRule, People, Per, Quota,
    QuotaOf, Rule, SOUND_KINDS, Services, Shaft, ShareBy, TITLE_WORDS, Uncounted, UnitLine, Works,
    room_group, rule_measures, unit,
};
pub(crate) use project::{height, storeys};
pub use style::{OWN, STYLED, Style, styled, styles};
pub use types::{
    Along, Ask, Asked, Border, COVE, Calm, LAMPS, LIGHT, Lamp, Layer, Quiet, RoomFinish, Sound,
    Strip, core, density, kin,
};

pub use arc::{Arc, ArcEdge, Edge, Track};
pub use builder::ProjectBuilder;
pub use drain::{Drain, DrainPart, DrainType};
pub use element::{
    Back, Base, Beam, Column, Curve, Door, Element, ElementData, Footing, Grade, Hang, Kind, Legs,
    Lies, Lift, Opening, OpeningHost, Parking, Piece, Pitch, Place as PiecePlace, Railing, Ramp,
    Run, Slab, Space, Spot, Stair, Wall, WallPath, Window,
};
pub use grid::{Anchor, Axis, AxisDir, Grid, GridRef, Turned};
pub use id::{ElementId, ifc_global_id, ifc_global_id_path};
pub use project::{Level, Look, MARCH, Project, SectionCut, Stage};
pub use shot::{Compass, Lens, Mood, Shot, Stand, SunTime, Tour};
pub use site::{
    Approach, Beacon, Beside, CHAIRS, Descent, Edging, EdgingKind, FALL, Fall, Ground, LEG, Lights,
    Neighbour, Outdoors, PEOPLE, Patch, Path, Pit, Place, Plant, REST, Site, Street, Tread, Trees,
    WALKED, Way,
};
pub use types::{
    BeamType, Blades, ColumnType, Curtain, DoorType, Finish, Fire, FootingType, Frame, Infill,
    Joints, LiftType, MINUTES, PIECES, PieceType, Product, RailingType, RunType, Section, SlabType,
    StairType, TEXTURES, Types, Vapour, WINDOW_OPENS, WallType, WindowType, Worn,
};
pub use words::{part, usual};

/// A length in millimetres (D-005, D-018).
pub type Mm = f64;

/// A point in plan, millimetres.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point2 {
    pub x: Mm,
    pub y: Mm,
}

impl Point2 {
    pub const fn new(x: Mm, y: Mm) -> Self {
        Self { x, y }
    }
}
