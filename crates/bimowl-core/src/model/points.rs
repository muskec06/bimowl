// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `points bath: socket on east from south 300 height 1100, no socket of basin`: what the plumber and
//! the electrician bring to a room, beside what its pieces ask for by themselves. Where that is,
//! `bimowl-points` works out.

use super::{Look, Mm};

/// What a point can be: cold and hot water, a drain, a fixed connection, a socket, a switch, a light
/// and a socket for data.
pub const POINTS: [&str; 8] = [
    "water", "hot", "waste", "power", "socket", "switch", "light", "data",
];

/// A `points` line.
#[derive(Debug, Clone, PartialEq)]
pub struct Points {
    /// The rooms it is for, by the numbers of their elements.
    pub rooms: Vec<usize>,
    pub items: Vec<PointItem>,
    /// File, line and column.
    pub at: (String, u32, u32),
}

#[derive(Debug, Clone, PartialEq)]
pub enum PointItem {
    /// `socket x2 on east from south 300 height 1100 as name`
    On {
        sort: &'static str,
        count: u32,
        side: Look,
        from: Option<(Look, Mm)>,
        height: Option<Mm>,
        name: Option<String>,
    },
    /// `light centre`, `light over table`
    Ceiling {
        sort: &'static str,
        over: Option<String>,
        name: Option<String>,
    },
    /// `water of basin height 600`
    Change {
        sort: &'static str,
        of: String,
        height: Mm,
    },
    /// `no socket of basin`; without a piece those that belong to none.
    No {
        sort: &'static str,
        of: Option<String>,
    },
}

impl PointItem {
    /// The piece it goes by, as the line calls it.
    pub fn of(&self) -> Option<&str> {
        match self {
            PointItem::On { .. } => None,
            PointItem::Ceiling { over: of, .. } | PointItem::No { of, .. } => of.as_deref(),
            PointItem::Change { of, .. } => Some(of),
        }
    }
}

impl std::fmt::Display for PointItem {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let named = |f: &mut std::fmt::Formatter, n: &Option<String>| match n {
            Some(n) => write!(f, " as {n}"),
            None => Ok(()),
        };
        match self {
            PointItem::On {
                sort,
                count,
                side,
                from,
                height,
                name,
            } => {
                f.write_str(sort)?;
                if *count > 1 {
                    write!(f, " x{count}")?;
                }
                write!(f, " on {}", side.name())?;
                if let Some((end, d)) = from {
                    write!(f, " from {} {d}", end.name())?;
                }
                if let Some(h) = height {
                    write!(f, " height {h}")?;
                }
                named(f, name)
            }
            PointItem::Ceiling { sort, over, name } => {
                match over {
                    Some(x) => write!(f, "{sort} over {x}")?,
                    None => write!(f, "{sort} centre")?,
                }
                named(f, name)
            }
            PointItem::Change { sort, of, height } => write!(f, "{sort} of {of} height {height}"),
            PointItem::No { sort, of: Some(of) } => write!(f, "no {sort} of {of}"),
            PointItem::No { sort, of: None } => write!(f, "no {sort}"),
        }
    }
}
