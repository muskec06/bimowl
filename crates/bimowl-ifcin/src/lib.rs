// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Reading IFC written by other tools (phase 6). [`step`] is the own minimal ISO 10303-21
//! reader: the fallback of any external reader adapter and the test oracle (D-046).

pub mod step;

pub use step::{Entity, StepFile, Value, parse};
