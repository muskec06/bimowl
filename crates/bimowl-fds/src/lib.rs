// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The shell of a model for the [Fire Dynamics Simulator](https://pages.nist.gov/fds-smv/) (FDS, public
//! domain): walls, floors, columns, beams and stairs as `OBST`, doors and openings as `HOLE`, one
//! `MESH` over all with open sides. Windows and hatches are shut. No fire, no material and no time is chosen: who
//! knows them adds them.

use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Mm, OpeningHost, Point2, Project};
use bimowl_geom::{Geometry, Profile};
use std::fmt::Write;

/// Air round the building in the mesh.
const ROUND: Mm = 1000.0;
/// A hole reaches past both faces of its wall.
const PAST: Mm = 20.0;

/// What was written.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Count {
    pub boxes: usize,
    pub holes: usize,
    pub cells: usize,
}

type Box2 = [Mm; 4];

/// `ring` with its holes as boxes along the axes: itself if it is one, else rows as high as a cell.
fn boxes(profile: &Profile, cell: Mm) -> Vec<Box2> {
    let rings: Vec<Vec<Point2>> = match profile {
        Profile::Polygon { outer, holes } => {
            let mut all = vec![outer.clone()];
            all.extend(holes.iter().cloned());
            all
        }
        Profile::Circle { center, radius } => {
            let at = |k: u32| {
                let (s, c) = (f64::from(k) * std::f64::consts::PI / 12.0).sine_cosine();
                Point2::new(center.x + radius * c, center.y + radius * s)
            };
            vec![(0..24).map(at).collect()]
        }
    };
    let ends = |f: fn(&Point2) -> Mm| {
        let v = rings[0].iter().map(f);
        v.fold((Mm::MAX, Mm::MIN), |m, x| (m.0.min(x), m.1.max(x)))
    };
    let ((x0, x1), (y0, y1)) = (ends(|q| q.x), ends(|q| q.y));
    let edges: Vec<(Point2, Point2)> = rings
        .iter()
        .flat_map(|r| (0..r.len()).map(|i| (r[i], r[(i + 1) % r.len()])))
        .collect();
    let square = |(a, b): &(Point2, Point2)| (a.x - b.x).abs() < 0.5 || (a.y - b.y).abs() < 0.5;
    // rows: between the corners where all edges run along the axes, else as high as a cell
    let mut cuts: Vec<Mm> = if edges.iter().all(square) {
        rings.iter().flatten().map(|q| q.y).collect()
    } else {
        let first = (y0 / cell).floor();
        let n = ((y1 / cell).ceil() - first) as usize;
        (0..=n).map(|k| (first + k as f64) * cell).collect()
    };
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() < 0.5);
    let mut out: Vec<Box2> = Vec::new();
    for w in cuts.windows(2) {
        let y = f64::midpoint(w[0], w[1]);
        let mut at: Vec<Mm> = edges
            .iter()
            .filter(|(a, b)| (a.y > y) != (b.y > y))
            .map(|(a, b)| a.x + (y - a.y) / (b.y - a.y) * (b.x - a.x))
            .collect();
        at.sort_by(f64::total_cmp);
        for [a, b] in at.as_chunks::<2>().0 {
            let row = [a.max(x0), w[0].max(y0), b.min(x1), w[1].min(y1)];
            // the row below goes on
            let same = |o: &&mut Box2| {
                (o[0] - row[0]).abs() < 0.5
                    && (o[2] - row[2]).abs() < 0.5
                    && (o[3] - row[1]).abs() < 0.5
            };
            match out.iter_mut().find(same) {
                Some(o) => o[3] = row[3],
                None => out.push(row),
            }
        }
    }
    out
}

/// The next number with no factor but 2, 3 and 5, as FDS asks for the cells of a mesh.
fn smooth(n: usize) -> usize {
    let is = |mut n: usize| {
        for f in [2, 3, 5] {
            while n.is_multiple_of(f) {
                n /= f;
            }
        }
        n == 1
    };
    (n.max(1)..).find(|n| is(*n)).unwrap_or(n)
}

fn metres(b: [Mm; 6]) -> String {
    let all: Vec<String> = b.iter().map(|v| format!("{:.3}", v / 1e3)).collect();
    all.join(",")
}

/// The input of `level` with the floor under it and the one over it, or of all; `None` without anything.
pub fn file(
    p: &Project,
    g: &Geometry,
    level: Option<&str>,
    cell: Mm,
    name: &str,
) -> Option<(String, Count)> {
    let (lo, hi) = match level.and_then(|l| p.levels.iter().find(|x| x.name == l)) {
        Some(l) => {
            let above = p.levels.iter().map(|x| x.elevation);
            let next = above
                .filter(|e| *e > l.elevation + 1.0)
                .fold(Mm::MAX, Mm::min);
            let under = (p.numbered_on(&l.name))
                .filter(|(_, e)| e.kind() == Kind::Slab)
                .flat_map(|(i, _)| &g.items[i].solids)
                .fold(l.elevation, |m, s| m.min(s.z0));
            (
                under,
                if next < Mm::MAX {
                    next
                } else {
                    l.elevation + 3000.0
                },
            )
        }
        None => (Mm::MIN, Mm::MAX),
    };
    let mut count = Count::default();
    let (mut solid, mut hole) = (String::new(), String::new());
    let mut all = [Mm::MAX, Mm::MIN, Mm::MAX, Mm::MIN, Mm::MAX, Mm::MIN];
    for (e, it) in p.elements.iter().zip(&g.items) {
        let cut = match &e.data {
            ElementData::Door(_) if p.hatch(e) => continue,
            ElementData::Door(_) => true,
            // a hole in a floor is in the outline of the floor
            ElementData::Opening(o) => match o.host {
                OpeningHost::Wall { .. } => true,
                OpeningHost::Slab { .. } => continue,
            },
            _ => match e.kind() {
                Kind::Wall | Kind::Slab | Kind::Column | Kind::Beam | Kind::Stair | Kind::Ramp => {
                    false
                }
                _ => continue,
            },
        };
        for s in &it.solids {
            let (z0, z1) = (s.z0.max(lo), s.z1.min(hi));
            if z1 - z0 < 1.0 {
                continue;
            }
            for [x0, y0, x1, y1] in boxes(&s.profile, cell) {
                if cut {
                    // through the wall, and no wider than the door
                    let (dx, dy) = match x1 - x0 < y1 - y0 {
                        true => (PAST, 0.0),
                        false => (0.0, PAST),
                    };
                    let b = [x0 - dx, x1 + dx, y0 - dy, y1 + dy, z0, z1];
                    let _ = writeln!(hole, "&HOLE ID='{}', XB={} /", e.id(), metres(b));
                    count.holes += 1;
                    continue;
                }
                let b = [x0, x1, y0, y1, z0, z1];
                for k in 0..3 {
                    all[2 * k] = all[2 * k].min(b[2 * k]);
                    all[2 * k + 1] = all[2 * k + 1].max(b[2 * k + 1]);
                }
                let _ = writeln!(solid, "&OBST ID='{}', XB={} /", e.id(), metres(b));
                count.boxes += 1;
            }
        }
    }
    if count.boxes == 0 {
        return None;
    }
    let mut ijk = [0usize; 3];
    for k in 0..3 {
        let round = if k < 2 { ROUND } else { 0.0 };
        let from = ((all[2 * k] - round) / cell).floor() * cell;
        ijk[k] = smooth(((all[2 * k + 1] + round - from) / cell).ceil() as usize);
        (all[2 * k], all[2 * k + 1]) = (from, from + ijk[k] as f64 * cell);
    }
    count.cells = ijk.iter().product();
    // the names of FDS go up to 40 letters without a space
    let id: String = (name.chars())
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .take(40)
        .collect();
    let mut out = format!(
        "&HEAD CHID='{id}', TITLE='{}' /\n\n\
The shell only, from a bimowl model: no fire, no material, no sprinkler. Doors are open, windows and hatches shut.\n\
Cells of {:.2} m: a study of a fire needs its own, by the size of the fire.\n\n\
&MESH IJK={},{},{}, XB={} /\n&TIME T_END=0.0 /  only sets up, to look at in Smokeview\n",
        p.name.replace('\'', " "),
        cell / 1e3,
        ijk[0],
        ijk[1],
        ijk[2],
        metres(all)
    );
    for side in ["XMIN", "XMAX", "YMIN", "YMAX", "ZMAX"] {
        let _ = writeln!(out, "&VENT MB='{side}', SURF_ID='OPEN' /");
    }
    let _ = write!(out, "\n{solid}\n{hole}\n&TAIL /\n");
    Some((out, count))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimowl_core::resolve::MemLoader;

    const MODEL: &str = "building \"Shell\"
grid x A B at 0 10000
grid y 1 2 at 0 8000
level L00 at 0 use low
level L01 at 3000 use high
type wall W20 thickness 200 material masonry
type slab S20 thickness 200 material concrete
type column R40 diameter 400 material concrete
type door D100 size 1000x2200
type window F10 size 1000x1000 sill 900
template low
  slab S20 within A/1 .. B/2
  wall W20 along 1, 2, A, B
  wall W20 from A/1+(2000,2000) to A/1+(7000,7000) as slant
  column R40 at A/1+(8000,3000) as post
  door D100 on A between 1 and 2 at 3000 as in
  window F10 on 1 between A and B at 4000 as w
template high
  slab S20 within A/1 .. B/2
  void within A/1+(1000,1000) .. A/1+(3000,4000) as hole
";

    /// The six numbers of each line of one kind.
    fn read(text: &str, of: &str) -> Vec<(String, [f64; 6])> {
        let lines = text.lines().filter(|l| l.starts_with(of));
        let one = |l: &str| {
            let id = l
                .split("ID='")
                .nth(1)
                .map_or("", |x| x.split('\'').next().unwrap());
            let xb = l.split("XB=").nth(1).unwrap().trim_end_matches(" /");
            let v: Vec<f64> = xb.split(',').map(|n| n.parse().unwrap()).collect();
            (id.to_string(), v.try_into().unwrap())
        };
        lines.map(one).collect()
    }

    fn volume(b: &[f64; 6]) -> f64 {
        (b[1] - b[0]) * (b[3] - b[2]) * (b[5] - b[4])
    }

    fn shell(level: Option<&str>) -> (String, Count, Project, Geometry) {
        let loader = MemLoader([("m.bimowl".to_string(), MODEL.to_string())].into());
        let (p, d) = bimowl_core::resolve::load("m.bimowl", &loader);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        let g = bimowl_geom::build(&p);
        let (text, n) = file(&p, &g, level, 100.0, "m l").unwrap();
        (text, n, p, g)
    }

    #[test]
    fn every_solid_is_there_with_its_volume() {
        let (text, n, p, g) = shell(None);
        let all = read(&text, "&OBST");
        assert_eq!(all.len(), n.boxes);
        for (e, it) in p.elements.iter().zip(&g.items) {
            if !matches!(e.kind(), Kind::Wall | Kind::Slab | Kind::Column) {
                continue;
            }
            let id = e.id().to_string();
            let own = all.iter().filter(|x| x.0 == id).map(|x| volume(&x.1));
            let (is, was) = (
                own.sum::<f64>(),
                it.solids.iter().map(|s| s.volume()).sum::<f64>(),
            );
            let was = was / 1e9;
            assert!((is - was).abs() < 0.03 * was + 1e-6, "{id}: {is} of {was}");
        }
    }

    #[test]
    fn doors_are_holes_through_their_wall_and_windows_are_not() {
        let (text, n, ..) = shell(None);
        assert!(text.starts_with("&HEAD CHID='m_l', TITLE='Shell' /"));
        assert!(text.ends_with("&TAIL /\n"));
        assert_eq!(n.holes, 1);
        let holes = read(&text, "&HOLE");
        assert_eq!(
            holes,
            [("L00/door/in".into(), [-0.12, 0.12, 3.0, 4.0, 0.0, 2.2])]
        );
        // the hole in the floor is left out of its boxes
        let slab = |x: f64, y: f64| {
            let all = read(&text, "&OBST");
            all.iter().any(|(id, b)| {
                id.starts_with("L01/slab") && b[0] < x && x < b[1] && b[2] < y && y < b[3]
            })
        };
        assert!(slab(0.5, 0.5) && !slab(2.0, 2.0) && slab(4.0, 2.0) && slab(2.0, 6.0));
    }

    #[test]
    fn the_mesh_holds_all_in_whole_cells() {
        for level in [None, Some("L00")] {
            let (text, n, ..) = shell(level);
            let mesh = read(&text, "&MESH")[0].1;
            for (_, b) in read(&text, "&OBST") {
                for k in 0..3 {
                    assert!(
                        mesh[2 * k] <= b[2 * k] + 1e-9 && b[2 * k + 1] <= mesh[2 * k + 1] + 1e-9
                    );
                }
            }
            let cells: f64 = (0..3)
                .map(|k| (mesh[2 * k + 1] - mesh[2 * k]) / 0.1)
                .product();
            assert!((cells - n.cells as f64).abs() < 1.0, "{cells} {n:?}");
        }
    }

    #[test]
    fn cells_have_small_factors() {
        assert_eq!([1, 7, 11, 121, 150].map(smooth), [1, 8, 12, 125, 150]);
    }
}
