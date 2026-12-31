// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A building as programs that reckon heat want it: each room a zone, its walls, floors and roofs as flat
//! faces with what is beyond them, windows and doors in them, layers and usual loads. `idf` writes it for
//! EnergyPlus, which reckons hour by hour what `bimowl heat --year` guesses by months (docs/HEAT.md).

pub mod gbxml;
pub mod idf;
#[cfg(test)]
mod tests;
mod zones;

pub use zones::{Beyond, Hole, Layer, Make, Model, Surface, Zone, model};
