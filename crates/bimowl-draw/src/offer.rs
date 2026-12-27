// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What a buyer asks after the size of a home: its price, and the sun in its living room. Both come
//! from elsewhere (a price book, `bimowl_homes::sun`); here they are put into words.

use crate::colour::called_in;
use bimowl_core::model::Project;
use bimowl_core::resolve::thousands;

/// Sun and price of the homes of a building, each list in the order of `bimowl_homes::homes`.
#[derive(Debug, Clone, Default)]
pub struct Offer {
    /// Hours on `bimowl_homes::sun::DAYS`; `None` for a home without a living room.
    pub sun: Option<Vec<Option<[f64; 3]>>>,
    /// The currency, and hundredths of it; `None` for a home no line gives a price.
    pub prices: Option<(String, Vec<Option<i64>>)>,
}

/// The first two of `bimowl_homes::sun::DAYS` as every language here writes them. In June a south
/// room can have none by that measure, with the sun on its floor: on paper nobody can say so.
pub(crate) const PRINTED: [&str; 2] = ["21.12.", "21.3."];

fn range<T: PartialOrd + Copy>(v: impl Iterator<Item = T>) -> Option<(T, T)> {
    v.fold(None, |e, x| match e {
        None => Some((x, x)),
        Some((a, b)) => Some((if x < a { x } else { a }, if x > b { x } else { b })),
    })
}

/// `5,200,000`, or `5,200,000 – 6,100,000`.
fn whole(v: i64) -> String {
    thousands(usize::try_from((v + 50) / 100).unwrap_or(0))
}

impl Offer {
    /// `TRY 5,200,000 – 6,100,000` for these homes, by their places among all.
    pub fn price(&self, of: &[usize]) -> Option<String> {
        let (currency, all) = self.prices.as_ref()?;
        let (a, b) = range(of.iter().filter_map(|i| *all.get(*i)?))?;
        Some(match a == b {
            true => format!("{currency} {}", whole(a)),
            false => format!("{currency} {} – {}", whole(a), whole(b)),
        })
    }

    /// Hours of sun on one of `PRINTED`: `3.5 h`, `3.5 – 6.0 h`.
    pub fn hours(&self, of: &[usize], day: usize) -> Option<String> {
        let all = self.sun.as_ref()?;
        let (a, b) = range(of.iter().filter_map(|i| Some((*all.get(*i)?)?[day])))?;
        let (a, b) = (format!("{a:.1}"), format!("{b:.1}"));
        Some(match a == b {
            true => format!("{a} h"),
            false => format!("{a} – {b} h"),
        })
    }

    /// A line for a home on a board: its price, and its sun on the shortest day.
    pub fn line(&self, p: &Project, home: usize) -> Vec<String> {
        let sun = self.hours(&[home], 0);
        let sun = sun.map(|h| format!("{} {}: {h}", called_in(p, "@sun"), PRINTED[0]));
        self.price(&[home]).into_iter().chain(sun).collect()
    }

    /// `5,200,000` and `3.5` for a table.
    pub(crate) fn cells(&self, home: usize) -> [Option<String>; 2] {
        let price = self.prices.as_ref().and_then(|x| *x.1.get(home)?);
        let sun = self.sun.as_ref().and_then(|x| *x.get(home)?);
        [price.map(whole), sun.map(|s| format!("{:.1}", s[0]))]
    }
}
