// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Reading IFC written by other tools (phase 6). [`step`] is the own minimal ISO 10303-21
//! reader: the fallback of any external reader adapter and the test oracle (D-046).
//! [`import`] turns an IFC4 file into the elements and prism geometry our compiler makes.

mod fitted;
mod ground;
pub mod import;
mod looks;
mod mesh;
mod recover;
mod solid;
pub mod step;
mod worn;

pub use import::{Import, import};
pub use step::{Entity, StepFile, Value, parse};
