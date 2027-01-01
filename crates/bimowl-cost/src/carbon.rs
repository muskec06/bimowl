// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Kilograms of CO2 of what is built: quantities times what the book says of each item (`carbon 250 from
//! "EPD …"`). The values are the user's, as prices are (D-015); what has none is told and never guessed.

use crate::{Book, Cost, cost};
use bimowl_qto::Takeoff;

/// What the book says of a building. In `Cost` a price is hundredths of a kg per unit, an amount hundredths of
/// a kg, and `unpriced` is what no item with a value takes.
#[derive(Debug, Clone, PartialEq)]
pub struct Carbon {
    pub of: Cost,
    /// Items that count something and have no value, and how much they count in thousandths of their unit.
    pub silent: Vec<(String, String, i64, &'static str)>,
}

/// Counts `t` by the items of the book that have a value.
pub fn carbon(book: &Book, t: &Takeoff) -> Carbon {
    let with = |own: bool| {
        let mut b = book.clone();
        b.items.retain(|i| i.carbon.is_some() == own);
        for i in &mut b.items {
            i.price = Some(i.carbon.unwrap_or(0));
        }
        let (items, maps) = (&b.items, &mut b.maps);
        maps.retain(|m| items.iter().any(|i| i.code == m.code));
        cost(&b, t).0
    };
    let silent = with(false).lines.into_iter();
    Carbon {
        of: with(true),
        silent: silent
            .map(|l| (l.code, l.description, l.quantity, l.unit))
            .collect(),
    }
}
