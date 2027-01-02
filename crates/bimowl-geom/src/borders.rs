// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli

//! Hedges, fences and beds: rows along a side of the plot or of the building, open where paving,
//! a pool or a way goes through and at their gates.

use bimowl_core::model::{Edging, EdgingKind, ElementData, Kind, Look, Mm, Point2, Project};

use crate::site::{Body, PROUD, Piece, ends, outer, rect};
use crate::terraces::{Part, Sort};
use crate::{Prism, Profile};

/// No piece of a row is shorter.
const LEAST: Mm = 200.0;
/// From post to post of a fence, and their side.
const EVERY: Mm = 2000.0;
const POST: Mm = 80.0;
/// Its boards: how high, how far from each other, how thick.
const BOARD: (Mm, Mm, Mm) = (120.0, 20.0, 22.0);

/// A row: where it stands across its side, and its pieces along it.
struct Row {
    /// Its side runs to the east, not to the north.
    flat: bool,
    across: (Mm, Mm),
    /// All of it, gates too.
    whole: (Mm, Mm),
    runs: Vec<(Mm, Mm)>,
    /// The gates it says, where nothing of the row stands.
    gates: Vec<(Mm, Mm)>,
}

impl Row {
    fn ring(&self, along: (Mm, Mm), across: (Mm, Mm)) -> Vec<Point2> {
        let at = |u: Mm, v: Mm| match self.flat {
            true => Point2::new(u, v),
            false => Point2::new(v, u),
        };
        rect(at(along.0, across.0), at(along.1, across.1))
    }
}

/// A row nearer to the house than this stands before its doors.
const BEFORE: Mm = 1200.0;
/// A floor at most this far from the ground has doors one enters from the garden.
const STOREY: Mm = 1600.0;

fn row(p: &Project, x: &Edging) -> Option<Row> {
    let (a, b) = match x.by_house {
        true => p.axes()?,
        false => p.plot()?,
    };
    let flat = matches!(x.side, Look::South | Look::North);
    let ((lo, hi), (near, far)) = match flat {
        true => ((a.x, b.x), (a.y, b.y)),
        false => ((a.y, b.y), (a.x, b.x)),
    };
    let low = matches!(x.side, Look::South | Look::West);
    // inwards from the edge of the plot, outwards from the building
    let across = match low != x.by_house {
        true if low => (near + x.gap, near + x.gap + x.thick),
        true => (far + x.gap, far + x.gap + x.thick),
        false if low => (near - x.gap - x.thick, near - x.gap),
        false => (far - x.gap - x.thick, far - x.gap),
    };
    // rows of two sides meet at the corner
    let inset = if x.by_house { 0.0 } else { x.gap };
    let (lo, hi) = match (x.at, x.length) {
        (Some(at), Some(l)) => (lo + at, lo + at + l),
        (Some(at), None) => (lo + at, hi - inset),
        (None, Some(l)) => ((lo + hi - l) / 2.0, (lo + hi + l) / 2.0),
        (None, None) => (lo + inset, hi - inset),
    };
    let start = if flat { a.x } else { a.y };
    let gate = |(w, at): &(Mm, Option<Mm>)| {
        let from = at.map_or((lo + hi - w) / 2.0, |at| start + at);
        (from, from + w)
    };
    let (mut cuts, mut doors) = (Vec::new(), Vec::new());
    let mut through = |ring: &[Point2]| {
        let (w, e) = ends(ring.iter().map(|q| q.x));
        let (s, n) = ends(ring.iter().map(|q| q.y));
        let (on, by) = if flat {
            ((w, e), (s, n))
        } else {
            ((s, n), (w, e))
        };
        if by.0 < across.1 - 1.0 && by.1 > across.0 + 1.0 {
            cuts.push(on);
        }
    };
    for x in &p.site.patches {
        if let Some(ring) = outer(p, x) {
            through(&ring);
        }
        for (.., way) in crate::terraces::paths(p, x) {
            through(&way.ring((0.0, way.width), (0.0, way.reach())));
        }
    }
    // beds and hedges by the house leave its doors free
    if x.by_house && x.gap < BEFORE {
        for e in &p.elements {
            let (Kind::Door, Some((at, side))) = (e.kind(), p.leads_out(e)) else {
                continue;
            };
            let floor = p.level(&e.level).map_or(0.0, |l| l.elevation);
            let ElementData::Door(d) = &e.data else {
                continue;
            };
            let wide = p.types.door.get(&d.door_type).map_or(0.0, |t| t.width);
            if side == x.side && (floor - p.earth(at)).abs() < STOREY {
                let v = if flat { at.x } else { at.y };
                doors.push((v - wide / 2.0, v + wide / 2.0));
            }
        }
    }
    // a gate that says no place hangs where a path goes through, as wide as that at least
    let mut ways = cuts.clone();
    let gates = x.gates.iter().map(|one| {
        let near = |w: &(Mm, Mm)| (w.1 - w.0 - one.0).abs();
        let on = (0..ways.len()).min_by(|a, b| near(&ways[*a]).total_cmp(&near(&ways[*b])));
        match on.filter(|_| one.1.is_none()) {
            Some(k) => {
                let (s, e) = ways.swap_remove(k);
                let more = (one.0 - (e - s)).max(0.0) / 2.0;
                (s - more, e + more)
            }
            None => gate(one),
        }
    });
    let gates: Vec<(Mm, Mm)> = gates.collect();
    cuts.extend(&gates);
    cuts.extend(doors);
    cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut runs, mut from) = (Vec::new(), lo);
    for (s, e) in cuts {
        runs.push((from, s.min(hi)));
        from = from.max(e);
    }
    runs.push((from, hi));
    runs.retain(|(s, e)| e - s > LEAST);
    Some(Row {
        flat,
        across,
        whole: (lo, hi),
        runs,
        gates,
    })
}

/// A box that follows the ground from `z0` to `z1` above it.
fn on_ground(p: &Project, ring: Vec<Point2>, z0: Mm, z1: Mm) -> Piece {
    let at = p.lie().map_or(ring[0], |l| l.0);
    let z = p.earth(at);
    Piece {
        solid: Prism {
            profile: Profile::poly(ring),
            z0: z + z0,
            z1: z + z1,
        },
        lean: p.lie(),
        band: true,
    }
}

/// The leaves of the gates of a fence, shut: boards as those of the fence on two stiles, two leaves over
/// this width.
const LEAF: Mm = 1600.0;

fn gates(p: &Project, x: &Edging, r: &Row) -> Vec<Piece> {
    let mut out = Vec::new();
    if x.kind != EdgingKind::Fence {
        return out;
    }
    let mid = f64::midpoint(r.across.0, r.across.1);
    let (high, slit, thick) = BOARD;
    let out_of = match x.side {
        Look::South | Look::West => (mid - POST / 2.0 - thick, mid - POST / 2.0),
        Look::North | Look::East => (mid + POST / 2.0, mid + POST / 2.0 + thick),
    };
    for &(s, e) in &r.gates {
        let n = if e - s > LEAF { 2 } else { 1 };
        let wide = (e - s) / f64::from(n);
        for k in 0..n {
            let a = s + wide * f64::from(k) + AJAR;
            let b = a + wide - 2.0 * AJAR;
            for u in [a, b - POST] {
                let ring = r.ring((u, u + POST), (mid - POST / 4.0, mid + POST / 2.0));
                out.push(on_ground(p, ring, 2.0 * slit, x.height));
            }
            let mut z = 2.0 * slit;
            while z + high <= x.height {
                out.push(on_ground(p, r.ring((a, b), out_of), z, z + high));
                z += high + slit;
            }
        }
    }
    out
}

/// A leaf of a gate as a plan shows it: where it hangs, where its end is when it is shut, and when it
/// stands open into the plot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swing {
    pub hinge: Point2,
    pub shut: Point2,
    pub open: Point2,
}

impl Swing {
    /// Whether an outline belongs to the leaf where it is shut.
    pub fn has(&self, ring: &[Point2]) -> bool {
        let on = |a: Mm, b: Mm, v: Mm| v > a.min(b) - POST && v < a.max(b) + POST;
        let (h, s) = (self.hinge, self.shut);
        ring.iter().all(|q| on(h.x, s.x, q.x) && on(h.y, s.y, q.y))
    }
}

/// The leaves of all gates in fences.
pub fn swings(p: &Project) -> Vec<Swing> {
    let mut out = Vec::new();
    for x in p.site.edgings.iter() {
        let Some(r) = row(p, x).filter(|_| x.kind == EdgingKind::Fence) else {
            continue;
        };
        let mid = f64::midpoint(r.across.0, r.across.1);
        let into = match x.side {
            Look::South | Look::West => 1.0,
            Look::North | Look::East => -1.0,
        };
        let at = |u: Mm, v: Mm| match r.flat {
            true => Point2::new(u, v),
            false => Point2::new(v, u),
        };
        for &(s, e) in &r.gates {
            let half = f64::midpoint(s, e);
            let leaves = match e - s > LEAF {
                true => vec![(s, half), (e, half)],
                false => vec![(s, e)],
            };
            out.extend(leaves.into_iter().map(|(a, b)| Swing {
                hinge: at(a, mid),
                shut: at(b, mid),
                open: at(a, mid + into * (b - a).abs()),
            }));
        }
    }
    out
}

/// Beside and between the leaves of a gate.
const AJAR: Mm = 10.0;

fn pieces(p: &Project, x: &Edging, r: &Row) -> Vec<Piece> {
    let mut out = gates(p, x, r);
    for &(s, e) in &r.runs {
        match x.kind {
            EdgingKind::Hedge => out.push(on_ground(p, r.ring((s, e), r.across), 0.0, x.height)),
            EdgingKind::Bed => out.push(on_ground(p, r.ring((s, e), r.across), 0.0, 2.0 * PROUD)),
            EdgingKind::Fence => {
                let mid = f64::midpoint(r.across.0, r.across.1);
                let n = ((e - s - POST) / EVERY).ceil().max(1.0);
                for i in 0..=n as usize {
                    let u = s + (e - s - POST) * i as Mm / n;
                    let ring = r.ring((u, u + POST), (mid - POST / 2.0, mid + POST / 2.0));
                    out.push(on_ground(p, ring, 0.0, x.height));
                }
                let (high, slit, thick) = BOARD;
                let mut z = 2.0 * slit;
                while z + high <= x.height {
                    // outside of the posts
                    let v = match x.side {
                        Look::South | Look::West => mid - POST / 2.0 - thick,
                        Look::North | Look::East => mid + POST / 2.0,
                    };
                    out.push(on_ground(p, r.ring((s, e), (v, v + thick)), z, z + high));
                    z += high + slit;
                }
            }
        }
    }
    out
}

/// Every row as something that is built or planted: `hedge.1`, `fence.1`, `bed.1`.
pub fn parts(p: &Project) -> Vec<Part> {
    let mut count = [0; 3];
    let mut out = Vec::new();
    for x in &p.site.edgings {
        count[x.kind as usize] += 1;
        let Some(r) = row(p, x) else { continue };
        // a gate of a fence has leaves of the same boards
        let leaves = r.gates.iter().filter(|_| x.kind == EdgingKind::Fence);
        let length = r.runs.iter().chain(leaves).map(|(s, e)| e - s).sum::<Mm>() / 1000.0;
        let area = match x.kind {
            EdgingKind::Bed => length * x.thick / 1000.0,
            _ => 0.0,
        };
        let (sort, look) = match x.kind {
            EdgingKind::Hedge => (Sort::Hedge, x.look.as_str()),
            EdgingKind::Fence => (Sort::Fence, x.look.as_str()),
            EdgingKind::Bed => (Sort::Bed, "earth"),
        };
        out.push(Part {
            name: format!("{}.{}", x.kind.name(), count[x.kind as usize]),
            sort,
            look: look.to_string(),
            strip: r.ring(r.whole, r.across),
            pieces: pieces(p, x, &r),
            length,
            area,
            volume: 0.0,
            risers: 0,
            plants: crate::plants::total(x, length, area),
        });
    }
    out.retain(|x| !x.pieces.is_empty());
    out
}

/// What of them one sees: the rows, and the plants in the beds.
pub fn bodies(p: &Project) -> Vec<Body> {
    let mut out = crate::terraces::standing(parts(p));
    let mut plants = Vec::new();
    let beds = p.site.edgings.iter().filter(|x| x.kind == EdgingKind::Bed);
    for (i, x) in beds.enumerate() {
        let Some(r) = row(p, x) else { continue };
        // the plants stand a little inside their bed
        let by = (x.thick / 8.0).min(100.0);
        let across = (r.across.0 + by, r.across.1 - by);
        let runs = r.runs.iter().filter(|(s, e)| e - s > 4.0 * by);
        let all = runs.map(|(s, e)| {
            let ring = r.ring((s + by, e - by), across);
            on_ground(p, ring, 2.0 * PROUD, x.height)
        });
        plants.push(Part {
            name: format!("plants.{}", i + 1),
            sort: Sort::Bed,
            look: x.look.clone(),
            strip: r.ring(r.whole, across),
            pieces: all.collect(),
            length: 0.0,
            area: 0.0,
            volume: 0.0,
            risers: 0,
            plants: 0,
        });
    }
    out.extend(crate::terraces::standing(plants));
    out
}

/// The narrowest way in.
const WAY: Mm = 900.0;

/// The first hedge or fence of a plot that one cannot enter from any of its streets, by its place
/// among `site.edgings`.
pub fn shut(p: &Project) -> Option<usize> {
    let (a, b) = p.plot()?;
    let mut first = None;
    for s in &p.site.streets {
        let (from, to) = match s.side {
            Look::South | Look::North => (a.x, b.x),
            Look::West | Look::East => (a.y, b.y),
        };
        let rows = p.site.edgings.iter().enumerate();
        let rows = rows.filter(|(_, x)| {
            x.side == s.side && !x.by_house && x.kind != EdgingKind::Bed && x.height > 300.0
        });
        let mut runs: Vec<(Mm, Mm)> = Vec::new();
        for (i, x) in rows {
            first.get_or_insert(i);
            runs.extend(row(p, x)?.runs);
        }
        runs.sort_by(|x, y| x.0.total_cmp(&y.0));
        let mut at = from;
        for (s, e) in runs {
            if s - at >= WAY {
                return None;
            }
            at = at.max(e);
        }
        if to - at >= WAY {
            return None;
        }
    }
    first
}

/// The boxes hedges and fences fill: south-west corner below, north-east above.
pub fn blocks(p: &Project) -> Vec<([Mm; 3], [Mm; 3])> {
    boxes(p, &[EdgingKind::Hedge, EdgingKind::Fence])
}

/// As [`blocks`], of hedges alone.
pub fn hedges(p: &Project) -> Vec<([Mm; 3], [Mm; 3])> {
    boxes(p, &[EdgingKind::Hedge])
}

fn boxes(p: &Project, kinds: &[EdgingKind]) -> Vec<([Mm; 3], [Mm; 3])> {
    let rows = p.site.edgings.iter().filter(|x| kinds.contains(&x.kind));
    let all = rows.filter_map(|x| {
        let r = row(p, x)?;
        let of = |run: &(Mm, Mm)| {
            let ring = r.ring(*run, r.across);
            let (a, b) = (ring[0], ring[2]);
            let z = p.earth(Point2::new(
                f64::midpoint(a.x, b.x),
                f64::midpoint(a.y, b.y),
            ));
            ([a.x, a.y, z], [b.x, b.y, z + x.height])
        };
        Some(r.runs.iter().map(of).collect::<Vec<_>>())
    });
    all.flatten().collect()
}

/// About a metre of a hedge or of the plants in a bed, as a picture shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct Sprig {
    /// Its middle on the ground.
    pub at: Point2,
    pub z: Mm,
    /// It runs to the east, not to the north.
    pub flat: bool,
    pub size: (Mm, Mm, Mm),
    pub hedge: bool,
}

/// Hedges and beds by the metre, those with a look of their own left out.
pub fn sprigs(p: &Project) -> Vec<Sprig> {
    let mut out = Vec::new();
    for x in &p.site.edgings {
        let hedge = x.kind == EdgingKind::Hedge;
        if x.look != "hedge" && x.look != "shrubs" || x.kind == EdgingKind::Fence {
            continue;
        }
        let Some(r) = row(p, x) else { continue };
        for &(s, e) in &r.runs {
            let n = ((e - s) / 1000.0).round().max(1.0);
            let one = (e - s) / n;
            for i in 0..n as usize {
                let (u, v) = (
                    s + (i as Mm + 0.5) * one,
                    f64::midpoint(r.across.0, r.across.1),
                );
                let at = match r.flat {
                    true => Point2::new(u, v),
                    false => Point2::new(v, u),
                };
                out.push(Sprig {
                    at,
                    z: p.earth(at),
                    flat: r.flat,
                    size: (one, x.thick, x.height),
                    hedge,
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimowl_core::resolve::{MemLoader, load};

    /// A plot from -4000 to 10000 and from -4000 to 9000.
    fn rows(lines: &str) -> (Project, Vec<Part>) {
        let src = format!(
            "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\n{lines}\n\
             type slab S thickness 200 material concrete\ntemplate t\n  slab S within A/1 .. B/2\n"
        );
        let l = MemLoader([("t.bimowl".to_string(), src)].into());
        let (p, d) = load("t.bimowl", &l);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        let all = parts(&p);
        (p, all)
    }

    #[test]
    fn a_row_is_open_at_gates_and_where_paving_goes_through() {
        let (_, all) = rows(
            "site ground 4000 at -100\nsite hedge west gate 1200 at 2000\n\
             site paving north size 1500x4000\nsite fence north height 1000\n\
             site bed south gap 300 from house thick 1000 length 4000",
        );
        let told: Vec<_> = (all.iter())
            .map(|x| (x.name.as_str(), (x.length * 1000.0).round()))
            .collect();
        // 13 m less 300 at both ends and the gate; 14 m less 50 at both ends and the path
        let asked = [
            ("hedge.1", 11200.0),
            ("fence.1", 12400.0),
            ("bed.1", 4000.0),
        ];
        assert_eq!(told, asked);
        assert!((all[2].area - 4.0).abs() < 1e-9);
        // the gate is measured from the corner of the plot
        let first = crate::site::ends(match &all[0].pieces[0].solid.profile {
            Profile::Polygon { outer, .. } => outer.iter().map(|q| q.y),
            Profile::Circle { .. } => panic!(),
        });
        assert_eq!(first, (-3700.0, -2000.0));
        // the bed lies before the house, in its middle
        let bed = crate::site::ends(all[2].strip.iter().map(|q| q.y));
        let wide = crate::site::ends(all[2].strip.iter().map(|q| q.x));
        assert_eq!((bed, wide), ((-1300.0, -300.0), (1000.0, 5000.0)));
    }

    #[test]
    fn the_gate_of_a_fence_has_leaves() {
        let bodies = |gate: &str| {
            let (p, all) = rows(&format!(
                "site ground 4000 at -100\nsite street north width 7000\nsite fence north height 1000{gate}"
            ));
            assert_eq!(shut(&p), if gate.is_empty() { Some(0) } else { None });
            (all[0].pieces.len(), (all[0].length * 1000.0).round())
        };
        let (bare, whole) = bodies("");
        let (one, same) = bodies(" gate 1200");
        let (two, _) = bodies(" gate 3000");
        // it is as long with its gate; the leaf has two stiles and the boards of the fence, the fence is in two
        assert_eq!(same, whole);
        assert!(one > bare && two > one, "{bare} {one} {two}");
    }

    #[test]
    fn a_gate_opens_into_the_plot() {
        for side in ["north", "south", "west", "east"] {
            for (gate, n) in [(1200, 1), (3000, 2)] {
                let (p, all) = rows(&format!(
                    "site ground 4000 at -100\nsite fence {side} height 1000 gate {gate}"
                ));
                let swings = swings(&p);
                assert_eq!(swings.len(), n);
                let (a, b) = p.plot().unwrap();
                let inside = |q: Point2| q.x > a.x && q.x < b.x && q.y > a.y && q.y < b.y;
                assert!(swings.iter().all(|s| inside(s.open)), "{side}");
                // what a plan leaves out of the fence: two stiles and seven boards of each leaf
                let rings = all[0].pieces.iter().filter(|x| match &x.solid.profile {
                    Profile::Polygon { outer, .. } => swings.iter().any(|s| s.has(outer)),
                    Profile::Circle { .. } => false,
                });
                assert_eq!(rings.count(), n * 9, "{side}");
            }
        }
    }

    #[test]
    fn a_gate_hangs_on_the_path() {
        let of = |gate: &str| {
            let (p, _) = rows(&format!(
                "site ground 4000 at -100\nsite paving north size 1600x4000 at 500\nsite fence north height 1000 gate {gate}"
            ));
            let r = row(&p, &p.site.edgings[0]).unwrap();
            (r.gates, r.runs.len())
        };
        // as wide as the path, or as said if that is more; one opening
        assert_eq!(of("1200"), (vec![(500.0, 2100.0)], 2));
        assert_eq!(of("2000"), (vec![(300.0, 2300.0)], 2));
        // one with a place of its own stays there, and the path keeps its hole
        assert_eq!(of("1200 at 8000"), (vec![(4000.0, 5200.0)], 3));
    }

    #[test]
    fn trees_and_beds_leave_the_ways_free() {
        // four trees 3 m apart round the middle of 14 m; paving and a pool take those they lie on
        let trees = |more: &str| {
            let (p, _) = rows(&format!(
                "site ground 4000 at 0\nsite trees north every 3000 gap 2000{more}"
            ));
            crate::site::trees(&p).len()
        };
        assert_eq!(trees(""), 4);
        assert_eq!(trees("\nsite paving north size 1500x4000 at 4000"), 3);
        assert_eq!(trees("\nsite paving north size 9000x1000"), 4);
        // a door 1 m wide, its middle 3 m from the west
        let bed = |gap: &str| {
            let door = "type wall W thickness 200 material masonry\ntype door D size 1000x2200";
            let (p, d) = load(
                "t.bimowl",
                &MemLoader([(
                    "t.bimowl".to_string(),
                    format!(
                        "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\n{door}\n\
                         site ground 4000 at 0\nsite bed north gap {gap} from house\ntype slab S thickness 200 material concrete\n\
                         template t\n  slab S within A/1 .. B/2\n  wall W along *\n  door D on 2 between A and B at 2500 as entry\n  space living within A/1 .. B/2 as all\n"
                    ),
                )].into()),
            );
            let p = p.unwrap_or_else(|| panic!("{d:?}"));
            row(&p, &p.site.edgings[0]).unwrap().runs
        };
        assert_eq!(bed("200"), [(0.0, 2500.0), (3500.0, 6000.0)]);
        assert_eq!(bed("2000"), [(0.0, 6000.0)]);
    }

    #[test]
    fn a_row_follows_ground_that_falls() {
        let (p, all) = rows("site ground 4000 at 0 falls 1400 east\nsite hedge south height 1500");
        let x = &all[0].pieces[0];
        for q in &all[0].strip {
            assert!((x.foot(*q) - p.earth(*q)).abs() < 1e-6);
            assert!((x.top(*q) - p.earth(*q) - 1500.0).abs() < 1e-6);
        }
    }
}
