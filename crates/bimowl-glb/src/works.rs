// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The shape of the works on a building that stands (D-194): what stands is grey, what comes down
//! yellow and seen through, what is new red, as on the drawings. The id of an element that goes ends
//! in ` (down)`, of a new one in ` (new)`; a wall that is cut into is there in both parts.

use crate::glb::{Leaf, pack, triangulate};
use bimowl_changes::works::{Bodied, Fate, Flat, bodies, pipes};
use bimowl_core::model::{Finish, Kind, Mm, Point2, Project};
use bimowl_geom::poly::{covers, inside, without};
use bimowl_geom::{Geometry, Item, Prism, Profile};

/// Names of the materials.
pub const STANDS: &str = "stands";
pub const DOWN: &str = "comes down";
pub const NEW: &str = "is new";

/// A void is cut through a wall this far to both sides, and past its ends.
const PAST: Mm = 2000.0;

/// What becomes of each pipe that was found, in a node of its own: a part that is cut into is there in
/// both parts, as a wall is.
fn piped(p: &Project, g: &Geometry) -> Vec<Leaf> {
    let mut out: Vec<(Fate, Leaf)> = Vec::new();
    for x in pipes(p, g).unwrap_or_default() {
        let [a, b] = x.line.map(|q| (Point2::new(q[0], q[1]), q[2]));
        let one = crate::services::body(&[a, b], 0.0, x.diameter / 2.0);
        if let Some((_, l)) = (out.iter_mut()).find(|(f, l)| *f == x.fate && l.shape.id == x.id) {
            l.shape.parts[0].1.push(one);
            continue;
        }
        let (look, end) = said(x.fate);
        let leaf = Leaf {
            level: crate::services::PIPES.into(),
            name: format!("{}{end}", x.id),
            shape: crate::Shape {
                id: x.id,
                kind: Kind::Pipe,
                parts: vec![(format!("{PIPE}{look}"), vec![one])],
            },
        };
        out.push((x.fate, leaf));
    }
    out.into_iter().map(|x| x.1).collect()
}

/// Before the look of a pipe, in a building that is faint.
const PIPE: &str = "pipe ";

/// The look of what stands, goes or is new, and how its id ends.
fn said(fate: Fate) -> (&'static str, &'static str) {
    match fate {
        Fate::Stands => (STANDS, ""),
        Fate::Down => (DOWN, " (down)"),
        Fate::New => (NEW, " (new)"),
    }
}

/// GLB bytes of the works; `None` if the model has none. With `services` the building is faint, and the
/// pipes that were found are in it.
pub fn write(p: &Project, g: &Geometry, services: bool) -> Option<Vec<u8>> {
    let (all, gone) = bodies(p, g)?;
    let (bimowl_core::model::Works::Before(other) | bimowl_core::model::Works::After(other)) =
        p.works.as_deref()?;
    let after = match p.works.as_deref()? {
        bimowl_core::model::Works::Before(_) => p,
        bimowl_core::model::Works::After(_) => other,
    };
    let mut leaves: Vec<Leaf> = all.into_iter().filter_map(|b| leaf(b, after)).collect();
    if services {
        leaves.extend(piped(p, g));
    } else {
        let h = bimowl_geom::build(after);
        leaves.extend(crate::site(after, &h).into_iter().map(Leaf::from));
    }
    let mut heights: Vec<(String, Mm)> = (after.levels.iter())
        .map(|l| (l.name.clone(), l.elevation))
        .collect();
    heights.extend(gone);
    let finish = |name: &str| {
        let plain = |colour, opacity| Finish {
            colour,
            opacity,
            metal: 0.0,
            rough: 1.0,
            ..after.types.finish("concrete")
        };
        let (name, pipe) = match name.strip_prefix(PIPE) {
            Some(n) if services => (n, true),
            _ => (name, false),
        };
        let f = match name {
            STANDS if pipe => plain([0x8a, 0x8a, 0x88], 1.0),
            DOWN if pipe => plain([0xff, 0xd0, 0x20], 1.0),
            STANDS => plain([0xcf, 0xcf, 0xcd], 1.0),
            DOWN => plain([0xff, 0xd0, 0x20], 0.4),
            NEW => plain([0xe8, 0x3a, 0x2e], 1.0),
            _ => after.types.finish(name),
        };
        match services && !pipe {
            true => Finish {
                opacity: f.opacity * crate::services::FAINT,
                ..f
            },
            false => f,
        }
    };
    Some(pack(after, &leaves, &heights, &finish))
}

fn leaf(b: Bodied, p: &Project) -> Option<Leaf> {
    let item = match &b.apart {
        Some((own, others)) => part(b.item, own, others, b.fate == Fate::Stands),
        None => b.item,
    };
    let mut shape = crate::shape(&item, true)?;
    let (look, end) = said(b.fate);
    let mut parts: Vec<(String, Vec<_>)> = Vec::new();
    for (name, solids) in shape.parts {
        // glass that stands stays glass
        let clear = b.fate == Fate::Stands && p.types.finish(&name).opacity < 1.0;
        let to = if clear { name.as_str() } else { look };
        match parts.iter_mut().find(|x| x.0 == to) {
            Some(x) => x.1.extend(solids),
            None => parts.push((to.to_string(), solids)),
        }
    }
    parts.retain(|x| !x.1.is_empty());
    shape.parts = parts;
    (!shape.parts.is_empty()).then(|| Leaf {
        level: b.level,
        name: format!("{}{end}", shape.id),
        shape,
    })
}

/// What of `item` is where the other state has it (`common`), or all the rest of it.
fn part(mut item: Item, own: &Flat, others: &[Flat], common: bool) -> Item {
    match own.way {
        Some((u, off)) => {
            let voids = cells(own, others, common);
            let n = Point2::new(-u.y, u.x);
            let at =
                |s: Mm, t: Mm| Point2::new(u.x * s + n.x * (off + t), u.y * s + n.y * (off + t));
            let hole = |&(s0, s1, z0, z1): &(Mm, Mm, Mm, Mm)| Prism {
                profile: Profile::poly(vec![
                    at(s0, -PAST),
                    at(s1, -PAST),
                    at(s1, PAST),
                    at(s0, PAST),
                ]),
                z0,
                z1,
            };
            // frames and panes of a curtain wall stay whole
            let along = |q: &Point2| q.x * u.x + q.y * u.y;
            let kept = |x: &Prism| {
                let Profile::Polygon { outer, .. } = &x.profile else {
                    return true;
                };
                let s = outer.iter().map(along).sum::<Mm>() / outer.len().max(1) as Mm;
                let z = (x.z0 + x.z1) / 2.0;
                !(voids.iter()).any(|v| v.0 < s && v.1 > s && v.2 < z && v.3 > z)
            };
            item.parts.iter_mut().for_each(|p| p.solids.retain(kept));
            if item.kind == Kind::Wall && !item.parts.is_empty() {
                item.parts.retain(|p| !p.solids.is_empty());
            }
            item.voids.extend(voids.iter().map(hole));
        }
        None => {
            let Some(one) = item.solids.first().cloned() else {
                return item;
            };
            let there: Vec<_> = (others.iter())
                .flat_map(|o| triangulate(&turned(&o.outer), &holes(o)))
                .collect();
            let whole = triangulate(&turned(&own.outer), &holes(own));
            let less = |all: Vec<Vec<Point2>>, of: &[[Point2; 3]]| {
                of.iter().fold(all, |rest, t| {
                    rest.iter().flat_map(|r| without(r, t)).collect::<Vec<_>>()
                })
            };
            let whole: Vec<Vec<Point2>> = whole.iter().map(|t| t.to_vec()).collect();
            let moved = less(whole.clone(), &there);
            let left = match common {
                false => moved,
                true => {
                    let moved: Vec<_> = (moved.iter()).flat_map(|r| triangulate(r, &[])).collect();
                    less(whole, &moved)
                }
            };
            item.solids = (left.into_iter())
                .map(|r| Prism {
                    profile: Profile::poly(r),
                    z0: one.z0,
                    z1: one.z1,
                })
                .collect();
        }
    }
    item
}

fn turned(ring: &[Point2]) -> Vec<Point2> {
    let n = ring.len();
    let next = |i: usize| ring[(i + 1) % n];
    let twice: f64 = (0..n)
        .map(|i| ring[i].x * next(i).y - next(i).x * ring[i].y)
        .sum();
    match twice < 0.0 {
        true => ring.iter().rev().copied().collect(),
        false => ring.to_vec(),
    }
}

/// The holes of a slab, each once.
fn holes(f: &Flat) -> Vec<Vec<Point2>> {
    let mut out: Vec<Vec<Point2>> = Vec::new();
    for h in &f.holes {
        if !out.iter().any(|o| covers(o, h)) && covers(&f.outer, h) {
            out.push(turned(h));
        }
    }
    out
}

/// Rectangles (along from, to; heights from, to) that take from a wall what is in the other
/// state, or with `common` what is not.
fn cells(own: &Flat, others: &[Flat], common: bool) -> Vec<(Mm, Mm, Mm, Mm)> {
    let all = || std::iter::once(own).chain(others);
    let points = || all().flat_map(|f| std::iter::once(&f.outer).chain(&f.holes).flatten());
    let stops = |v: &mut dyn Iterator<Item = Mm>| {
        let mut v: Vec<Mm> = v.collect();
        v.sort_by(f64::total_cmp);
        v.dedup_by(|a, b| (*a - *b).abs() < 1.0);
        v
    };
    let (ss, zs) = (
        stops(&mut points().map(|q| q.x)),
        stops(&mut points().map(|q| q.y)),
    );
    let within = |f: &Flat, q: Point2| inside(q, &f.outer) && !f.holes.iter().any(|h| inside(q, h));
    // past the ends of the wall a corner belongs to what is next to it
    let ends = own
        .outer
        .iter()
        .fold((Mm::MAX, Mm::MIN), |r, q| (r.0.min(q.x), r.1.max(q.x)));
    let mut out: Vec<(Mm, Mm, Mm, Mm)> = Vec::new();
    for z in zs.windows(2) {
        for s in ss.windows(2) {
            let q = Point2::new((s[0] + s[1]) / 2.0, (z[0] + z[1]) / 2.0);
            if !within(own, q) || others.iter().any(|o| within(o, q)) == common {
                continue;
            }
            let from = if s[0] <= ends.0 + 1.0 {
                s[0] - PAST
            } else {
                s[0]
            };
            let to = if s[1] >= ends.1 - 1.0 {
                s[1] + PAST
            } else {
                s[1]
            };
            match out.last_mut() {
                Some(l) if l.1 == from && l.2 == z[0] => l.1 = to,
                _ => out.push((from, to, z[0], z[1])),
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimowl_core::resolve::{MemLoader, load};

    fn project(src: &str) -> Project {
        let l = MemLoader([("t.bimowl".to_string(), src.to_string())].into());
        let (p, d) = load("t.bimowl", &l);
        p.unwrap_or_else(|| panic!("{d:?}"))
    }

    /// Cubic metres of an element by what becomes of it: name in the file, volume.
    fn volumes(p: &Project, id: &str) -> Vec<(String, f64)> {
        let (all, _) = bodies(p, &bimowl_geom::build(p)).expect("has works");
        let leaves = all.into_iter().filter_map(|b| leaf(b, p));
        let size = |s: &crate::Solid| {
            let t = triangulate(&s.outer, &s.holes);
            let area = |[a, b, c]: &[Point2; 3]| {
                ((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)).abs() / 2.0
            };
            t.iter().map(area).sum::<f64>() * (s.z1 - s.z0) / 1e9
        };
        leaves
            .filter(|l| l.shape.id.as_str() == id)
            .map(|l| {
                let all = l.shape.parts.iter().flat_map(|x| &x.1);
                (l.name, (all.map(size).sum::<f64>() * 1e4).round() / 1e4)
            })
            .collect()
    }

    #[test]
    fn a_wall_and_a_floor_cut_into_are_there_in_both_parts() {
        let src = "grid x A..B every 6000\ngrid y 1..2 every 5000\n\
                   level L at 0 use t\nlevel M at 3000 use u\n\
                   type wall W thickness 300 material masonry outside plaster inside timber\n\
                   type slab S thickness 200 material concrete\n\
                   type window F size 1200x1400 sill 900\n\
                   template t\n  wall W along 1..2\n  window F on 2 between A and B at 1000 as old\n\
                   template u\n  slab S within A/1 .. B/2 as floor\n\
                   works\noverride L\n  window F on 1 between A and B at 2400 as new\n  remove window old\n\
                   override M\n  void within A/1+(1000,1000) .. A/1+(2000,3000) as well\n";
        let p = project(src);
        let named = |v: &[(&str, f64)]| -> Vec<(String, f64)> {
            v.iter().map(|x| (x.0.to_string(), x.1)).collect()
        };
        // a hole of 1.2 x 1.4 in 6.0 x 3.0, 0.3 thick
        assert_eq!(
            volumes(&p, "L/wall/1.A-B"),
            named(&[("L/wall/1.A-B", 4.896), ("L/wall/1.A-B (down)", 0.504)])
        );
        // and one that is filled in
        assert_eq!(
            volumes(&p, "L/wall/2.A-B"),
            named(&[("L/wall/2.A-B", 4.896), ("L/wall/2.A-B (new)", 0.504)])
        );
        // a hole of 1 x 2 in 6 x 5, 0.2 thick
        assert_eq!(
            volumes(&p, "M/slab/floor"),
            named(&[("M/slab/floor", 5.6), ("M/slab/floor (down)", 0.4)])
        );
        let b = write(&p, &bimowl_geom::build(&p), false).expect("has works");
        let text = String::from_utf8_lossy(&b);
        for m in [STANDS, DOWN, NEW] {
            assert!(text.contains(&format!("{{\"name\":\"{m}\"")), "{m}");
        }
        assert!(
            text.contains("\"L/window/old (down)\"") && text.contains("\"L/window/new (new)\"")
        );
        assert_eq!(
            write(
                &project("grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0\n"),
                &Geometry::default(),
                false
            ),
            None
        );
    }

    /// A radiator more: its pipe is red, that of the one that goes yellow, the way they share grey.
    #[test]
    fn pipes_stand_go_and_are_new() {
        let src = "grid x A..C every 5000\ngrid y 1..2 every 5000\nlevel L at 0\nlevel M at 3000\n\
                   type wall W thickness 200 material masonry\ntype slab S thickness 200 material concrete\n\
                   type door D size 900x2100\n\
                   type piece R shape radiator size 1000x100 height 600 watts 1000\n\
                   override L\n  slab S within A/1 .. C/2\n  wall W loop A/1 C/1 C/2 A/2 as ring\n  \
                   wall W along B from 1 to 2 as mid\n  door D in mid at 2500 as d\n  \
                   space living within A/1 .. B/2 as a\n  space bedroom within B/1 .. C/2 as b\n  \
                   furnish a: boiler on west, R on south as low\n  furnish b: R on east as old\n\
                   works\noverride L\n  remove piece b.old\n  furnish b: R on north as fresh\n";
        let p = project(src);
        let g = bimowl_geom::build(&p);
        let all = piped(&p, &g);
        let some = |end: &str| all.iter().filter(|l| l.name.ends_with(end)).count();
        assert!(some(" (down)") > 0 && some(" (new)") > 0, "{}", all.len());
        assert!(all.iter().any(|l| !l.name.ends_with(')')));
        let mut names: Vec<&str> = all.iter().map(|l| l.name.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), all.len());
        let b = write(&p, &g, true).expect("has works");
        let text = String::from_utf8_lossy(&b);
        for m in [STANDS, DOWN, NEW] {
            assert!(text.contains(&format!("{{\"name\":\"{PIPE}{m}\"")), "{m}");
        }
    }

    #[test]
    fn a_house_that_loses_a_storey_has_a_shorter_shaft() {
        let src = "grid x A..B every 6000\ngrid y 1..2 every 5000\n\
                   levels L0..L2 from 0 step 3000 use t\n\
                   type slab S thickness 200 material concrete\n\
                   template t\n  slab S within A/1 .. B/2 as floor\n\
                   shaft air within A/1+(1000,1000) .. A/1+(2000,3000) levels L0..L2 for air\n\
                   works\nlevels L0..L1 from 0 step 3000 use t\n\
                   shaft air within A/1+(1000,1000) .. A/1+(2000,3000) levels L0..L1 for air\n";
        let p = project(src);
        assert_eq!(p.shafts.len(), 1);
        assert_eq!(p.shafts[0].levels, ["L0", "L1"]);
        assert_eq!(
            volumes(&p, "L2/slab/floor"),
            [("L2/slab/floor (down)".to_string(), 5.6)]
        );
        assert_eq!(
            volumes(&p, "L1/slab/floor"),
            [("L1/slab/floor".to_string(), 5.6)]
        );
    }
}
