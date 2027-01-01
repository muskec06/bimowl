// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! How bright it is, in colours on the floors: the building faint, and in each room with lamps a sheet in
//! steps of lux, as bright as it is over it at the height of a table.

use super::{Shape, Solid, solid};
use crate::glb::{Leaf, pack};
use crate::services::FAINT;
use bimowl_core::model::{Finish, Kind, Mm, Point2, Project};
use bimowl_geom::{Geometry, Prism, Profile};
use bimowl_lux::Net;

/// From so many lux on a step has its colour: from dark to light, told apart also by those who see no red
/// or no green (steps of viridis, by S. van der Walt and N. Smith, CC0).
pub const STEPS: [(f64, [u8; 3]); 8] = [
    (0.0, [0x44, 0x01, 0x54]),
    (50.0, [0x46, 0x32, 0x7e]),
    (100.0, [0x36, 0x5c, 0x8d]),
    (200.0, [0x27, 0x7f, 0x8e]),
    (300.0, [0x1f, 0xa1, 0x87]),
    (500.0, [0x4a, 0xc1, 0x6d]),
    (750.0, [0xa0, 0xda, 0x39]),
    (1000.0, [0xfd, 0xe7, 0x25]),
];
/// The same by day, from so many percent of the light outside on.
pub const BY_DAY: [f64; 8] = [0.0, 0.5, 1.0, 2.0, 3.0, 5.0, 7.5, 10.0];

/// What the colours tell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Of {
    Lamps,
    Day,
}

impl Of {
    fn from(self, k: usize) -> f64 {
        match self {
            Of::Lamps => STEPS[k].0,
            Of::Day => BY_DAY[k],
        }
    }

    /// `lux 300`, `daylight 2`
    fn look(self, k: usize) -> String {
        let word = match self {
            Of::Lamps => "lux",
            Of::Day => "daylight",
        };
        format!("{word} {}", self.from(k))
    }

    fn step(self, value: f64) -> usize {
        (0..STEPS.len())
            .rev()
            .find(|k| value >= self.from(*k))
            .unwrap_or(0)
    }
}

/// The sheet lies so high over the floor, over what covers it.
const OVER: Mm = 40.0;
/// Each cell of the net is cut in so many parts both ways.
const PARTS: usize = 2;

/// The step of each part of the cells, row by row; `None` where a corner of its cell is not known.
fn parts(of: Of, net: &Net) -> (usize, Vec<Option<usize>>) {
    let rows = net.lux.len() / net.across.max(1);
    let (nx, ny) = (net.across.saturating_sub(1), rows.saturating_sub(1));
    let wide = nx * PARTS;
    let one = |k: usize| {
        let (i, j) = (k % wide, k / wide);
        let at = |i: usize, j: usize| net.lux[j * net.across + i];
        let (a, b) = (i / PARTS, j / PARTS);
        let part = |i: usize| ((i % PARTS) as f64 + 0.5) / PARTS as f64;
        let (u, v) = (part(i), part(j));
        let low = at(a, b)? * (1.0 - u) + at(a + 1, b)? * u;
        let high = at(a, b + 1)? * (1.0 - u) + at(a + 1, b + 1)? * u;
        Some(of.step(low * (1.0 - v) + high * v))
    };
    (wide, (0..wide * ny * PARTS).map(one).collect())
}

/// The sheet of a room: for each step the strips that have it.
fn sheet(of: Of, net: &Net, floor: Mm) -> Vec<(String, Vec<Solid>)> {
    let (wide, cells) = parts(of, net);
    let (dx, dy) = (net.step.0 / PARTS as f64, net.step.1 / PARTS as f64);
    let mut out: Vec<Vec<Solid>> = STEPS.iter().map(|_| Vec::new()).collect();
    for (j, row) in cells.chunks(wide.max(1)).enumerate() {
        let mut i = 0;
        while i < row.len() {
            let n = row[i..].iter().take_while(|c| **c == row[i]).count();
            if let Some(k) = row[i] {
                let at = |i: usize, j: usize| {
                    let (x, y) = (i as f64 * dx, j as f64 * dy);
                    Point2::new(net.corner.x + x, net.corner.y + y)
                };
                let outer = vec![at(i, j), at(i + n, j), at(i + n, j + 1), at(i, j + 1)];
                out[k].push(solid(&Prism {
                    profile: Profile::Polygon {
                        outer,
                        holes: Vec::new(),
                    },
                    z0: floor + OVER,
                    z1: floor + OVER + 5.0,
                }));
            }
            i += n;
        }
    }
    let all = out.into_iter().enumerate();
    all.filter(|x| !x.1.is_empty())
        .map(|(k, s)| (of.look(k), s))
        .collect()
}

/// GLB bytes of the building without its site and coats, seen through, with the sheets in the nodes of
/// their levels, each named as its room.
pub fn write(p: &Project, g: &Geometry, of: Of) -> Vec<u8> {
    let mut shapes = super::shapes(g, None, true);
    shapes.retain(|s| s.kind != Kind::Space);
    let nets: Vec<(usize, Net)> = match of {
        Of::Lamps => {
            let all = bimowl_lux::nets(p, g, |_| true);
            all.into_iter().map(|(f, n)| (f.room, n)).collect()
        }
        Of::Day => {
            let all = bimowl_day::nets(p, g, |_| true);
            all.into_iter().map(|(d, n)| (d.room, n)).collect()
        }
    };
    for (room, net) in nets {
        let e = &p.elements[room];
        let base = g.items[room].solids.first().map(|s| s.z0);
        shapes.push(Shape {
            id: e.id().clone(),
            kind: Kind::Space,
            parts: sheet(of, &net, base.unwrap_or_default()),
        });
    }
    let leaves: Vec<Leaf> = shapes.into_iter().map(Leaf::from).collect();
    let heights: Vec<_> = (p.levels.iter())
        .map(|l| (l.name.clone(), l.elevation))
        .collect();
    let finish = |name: &str| match (0..STEPS.len()).find(|k| of.look(*k) == name) {
        Some(k) => Finish {
            colour: STEPS[k].1,
            opacity: 1.0,
            metal: 0.0,
            rough: 0.9,
            ..p.types.finish("concrete")
        },
        None => {
            let f = p.types.finish(name);
            Finish {
                opacity: f.opacity * FAINT,
                ..f
            }
        }
    };
    pack(p, &leaves, &heights, &finish)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_have_the_step_of_their_light() {
        assert_eq!(
            [0.0, 49.9, 50.0, 299.0, 5000.0].map(|v| Of::Lamps.step(v)),
            [0, 0, 1, 3, 7]
        );
        // dark in the west, bright in the east, a corner unknown
        let net = Net {
            corner: Point2::new(0.0, 0.0),
            step: (200.0, 200.0),
            across: 3,
            lux: [20.0, 80.0, 140.0, 20.0, 80.0, 140.0]
                .map(Some)
                .into_iter()
                .chain([Some(20.0), Some(80.0), None])
                .collect(),
        };
        let (wide, cells) = parts(Of::Lamps, &net);
        assert_eq!(wide, 4);
        assert_eq!(cells[..4], [Some(0), Some(1), Some(1), Some(2)]);
        assert_eq!(cells[8..12], [Some(0), Some(1), None, None]);
        let all = sheet(Of::Lamps, &net, 0.0);
        let count: Vec<(&str, usize)> = all.iter().map(|x| (x.0.as_str(), x.1.len())).collect();
        assert_eq!(count, [("lux 0", 4), ("lux 50", 4), ("lux 100", 2)]);
        // by day the same colours tell percent
        assert_eq!([0.4, 0.5, 2.9, 50.0].map(|v| Of::Day.step(v)), [0, 1, 3, 7]);
        assert_eq!(
            (Of::Day.look(3), Of::Day.look(6)),
            ("daylight 2".into(), "daylight 7.5".into())
        );
    }
}
