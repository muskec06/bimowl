// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Import: our own IFC comes back as the same elements and volumes; a hand-made file in the
//! style of other tools comes back with the volumes worked out by hand.

use bimowl_core::math::Exact;
use bimowl_core::model::{ElementData, Kind, Project};
use bimowl_core::resolve::{FsLoader, load_sources};
use bimowl_geom::doors::{Leaf, leaves};
use bimowl_geom::{Geometry, Item, Profile};
use bimowl_ifcin::{Import, import};
use std::collections::BTreeMap;

fn root() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
}

fn round_trip(ex: &str) -> (Project, Geometry, Import) {
    let mut p = load_sources(&format!("{}/examples/{ex}/main.bimowl", root()), &FsLoader)
        .project
        .expect("example resolves");
    // the way of the roof water is not read back (cli/tests/drains.rs has what is said of it)
    p.elements
        .retain(|e| !matches!(e.data, ElementData::Drain(_)));
    let g = bimowl_geom::build(&p);
    let ifc = bimowl_ifc::write(&p, "x.ifc");
    let m = import("x.ifc", &ifc).unwrap_or_else(|d| panic!("{d}"));
    (p, g, m)
}

fn check(ex: &str) {
    let (p, g, m) = round_trip(ex);
    assert!(m.diags.is_empty(), "{ex}: {:?}", m.diags);
    assert_eq!(m.project.name, p.name);
    assert_eq!(m.project.levels, p.levels, "{ex}");
    assert_eq!(m.project.count_by_kind(), p.count_by_kind(), "{ex}");
    let back: BTreeMap<String, &Item> = m
        .geometry
        .items
        .iter()
        .map(|i| (i.id.to_string(), i))
        .collect();
    assert_eq!(back.len(), g.items.len());
    for (it, e) in g.items.iter().zip(&p.elements) {
        let id = it.id.to_string();
        let b = back
            .get(&id)
            .unwrap_or_else(|| panic!("{ex}: {id} is lost"));
        let (v, w) = (it.net_volume(), b.net_volume());
        assert!((v - w).abs() <= v.abs() * 0.001, "{ex}: {id} {v} → {w}");
        // a ramp and a leaning column come back in other slices
        if it.slope.is_none() && it.rake.is_none() && it.pitched.is_none() {
            assert_eq!(b.solids.len(), it.solids.len(), "{ex}: {id}");
        }
        // the holes of a pitched slab are cut in its faces, in the file in each of its layers
        if !(it.kind == Kind::Slab && it.pitched.is_some()) {
            assert_eq!(b.voids.len(), it.voids.len(), "{ex}: {id}");
        }
        assert_eq!(b.material, it.material, "{ex}: {id}");
        let el = m.project.element(&it.id);
        if let (ElementData::Door(x), Some(ElementData::Door(y))) = (&e.data, el.map(|e| &e.data))
            && it.arcs.is_empty()
        {
            let (a, b) = (leaves(&p.types, x, it), leaves(&m.project.types, y, b));
            // one in a curved wall comes back as chords
            assert_eq!(a.len(), b.len(), "{ex}: {id}");
            let same = |k: &Leaf, l: &Leaf| {
                let (u, v) = (k.hinge, l.hinge);
                (u.x - v.x).abs() + (u.y - v.y).abs() < 1.0
                    && k.open.x * l.open.x + k.open.y * l.open.y > 0.99
            };
            let all = a.iter().all(|k| b.iter().any(|l| same(k, l)));
            assert!(all, "{ex}: {id} {a:?} {b:?}");
            let slides = |p: &Project, d: &str| p.types.door[d].slides;
            let (u, v) = (slides(&p, &x.door_type), slides(&m.project, &y.door_type));
            assert_eq!(u, v, "{ex}: {id}");
        }
        if ex == "house" {
            assert_eq!(el.unwrap().type_name(), e.type_name(), "{id}");
        }
    }
}

#[test]
fn house_round_trip() {
    check("house");
}

#[test]
fn residential_round_trip() {
    check("residential-6");
}

#[test]
fn tower_round_trip() {
    check("tower-30");
}

fn foreign() -> (String, Import) {
    let text =
        std::fs::read_to_string(format!("{}/tests/golden/ifcin/foreign.ifc", root())).unwrap();
    let m = import("foreign.ifc", &text).unwrap_or_else(|d| panic!("{d}"));
    (text, m)
}

#[test]
fn foreign_file_has_the_hand_computed_volumes() {
    let (_, m) = foreign();
    let ids: Vec<String> = m.geometry.items.iter().map(|i| i.id.to_string()).collect();
    assert_eq!(
        ids,
        [
            "Ground/wall/Basic_Wall",
            "Ground/door/Door",
            "First/beam/Beam",
            "Ground/column/C",
            "Ground/column/C.2",
            "First/slab/Floor",
            "First/opening/Shaft"
        ]
    );
    let m3 = |i: usize| m.geometry.items[i].net_volume() / 1e9;
    let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-6, "{a} is not {b}");
    // wall 5 × 0.2 × 3 less the opening, cut back to the wall thickness: 1 × 0.2 × 2.1
    near(m3(0), 3.0 - 0.42);
    // the door has the shape of its opening inside the wall
    near(m3(1), 0.42);
    near(m3(2), 0.3 * 0.5 * 4.0);
    near(m3(3), std::f64::consts::PI * 0.25 * 0.25 * 3.0);
    // the raking column: 0.3 × 0.3 level section, 3 along its axis (1 : 2)
    near(m3(4), 0.3 * 0.3 * 3.0 * (0.8_f64).sqrt());
    near(m3(5), (5.0 * 4.0 - 1.0) * 0.2);
    assert_eq!(m.geometry.items[0].material, "Brick", "the thickest layer");
    // the site is turned by 90°: the wall along local x runs along world y from (10, 20)
    let Profile::Polygon { outer, .. } = &m.geometry.items[0].solids[0].profile else {
        panic!("wall is a polygon");
    };
    let ys: Vec<f64> = outer.iter().map(|q| q.y).collect();
    near(ys.iter().copied().fold(f64::MAX, f64::min), 20_000.0);
    near(ys.iter().copied().fold(f64::MIN, f64::max), 25_000.0);
    // the beam lies below its level, 500 deep
    let b = &m.geometry.items[2].solids[0];
    near(b.z0, 2500.0);
    near(b.z1, 3000.0);
    assert_eq!(m.project.elements_of(Kind::Column).count(), 2);
}

#[test]
fn foreign_file_reports_what_it_leaves_out() {
    let (text, _) = foreign();
    let m = import(
        "f.ifc",
        &text.replace("IFCCIRCLEPROFILEDEF", "IFCELLIPSEPROFILEDEF"),
    )
    .unwrap();
    let mut got: Vec<String> = m
        .diags
        .iter()
        .map(|d| format!("{} {}", d.code, d.message))
        .collect();
    got.sort();
    assert_eq!(
        got,
        [
            "W0601 1 IFCCOLUMN skipped: IFCELLIPSEPROFILEDEF (#79)",
            "W0602 1 IFCFURNITURE ignored: furniture is not read, write it with `furnish` (#116)",
        ]
    );
}

#[test]
fn unusable_files_give_one_error() {
    let (text, _) = foreign();
    for (from, to, code) in [
        ("'IFC4'", "'IFC2X3'", "E0605"),
        ("IFCBUILDINGSTOREY(", "IFCZONE(", "E0606"),
        (".LENGTHUNIT.", ".AREAUNIT.", "E0607"),
    ] {
        let d = import("f.ifc", &text.replace(from, to)).expect_err(code);
        assert_eq!(d.code, code);
    }
}

/// Every quantity of every element comes back from our own IFC, except how a curtain wall is
/// divided: there it is one glass wall.
fn same_takeoff(ex: &str) {
    let (p, g, m) = round_trip(ex);
    let a = bimowl_qto::takeoff(&p, &g);
    let b = bimowl_qto::takeoff(&m.project, &m.geometry);
    let back: BTreeMap<String, &bimowl_qto::Row> =
        b.rows.iter().map(|r| (r.id.to_string(), r)).collect();
    let mut bad = Vec::new();
    for r in &a.rows {
        let id = r.id.to_string();
        let o = back[&id];
        let q: Vec<_> =
            r.q.iter()
                .filter(|(m, _)| {
                    use bimowl_qto::Measure::{GlassArea, MullionLength};
                    r.kind != Kind::Wall || ![GlassArea, MullionLength].contains(m)
                })
                .collect();
        if o.type_name != r.type_name || o.q.len() != q.len() {
            bad.push(format!("{id}: {} → {}", r.type_name, o.type_name));
        }
        for ((n, v), (_, w)) in q.into_iter().zip(&o.q) {
            if (v - w).abs() > 0.005 * v.abs() {
                bad.push(format!("{id} {}: {v} → {w}", n.name()));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{ex}: {} differ, {:#?}",
        bad.len(),
        &bad[..bad.len().min(12)]
    );
    let clash = |p: &Project, g: &Geometry| {
        let c = bimowl_lint::clashes(p, g);
        let id = |i: usize| p.elements[i].id().to_string();
        c.iter()
            .map(|c| format!("{} x {}", id(c.a), id(c.b)))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        clash(&m.project, &m.geometry),
        clash(&p, &g),
        "{ex} clashes"
    );
    let codes = |d: Vec<bimowl_core::diag::Diagnostic>| {
        let v: Vec<String> = d
            .iter()
            .map(|d| format!("{} {}", d.code, d.message))
            .collect();
        v
    };
    assert_eq!(
        codes(bimowl_lint::lint(&m.project, &m.geometry, &[])),
        codes(bimowl_lint::lint(&p, &g, &[])),
        "{ex} lint"
    );
}

/// The leaning body of a ramp is one extrusion across; reading it back finds its two ends.
#[test]
fn ramp_round_trip() {
    check("../tests/fixtures/ramp");
    same_takeoff("../tests/fixtures/ramp");
    let (p, _, m) = round_trip("../tests/fixtures/ramp");
    let ramp = |p: &Project| {
        let of = |e: &bimowl_core::model::Element| match &e.data {
            ElementData::Ramp(r) => Some(r.clone()),
            _ => None,
        };
        let r = p.elements.iter().find_map(of).expect("a ramp");
        let at = |a| {
            let q = p.grid.resolve(a).unwrap();
            [q.x.round(), q.y.round()]
        };
        let size = [r.width, r.thickness].map(f64::round);
        (at(&r.start), at(&r.end), size, r.to_level.clone())
    };
    assert_eq!(ramp(&m.project), ramp(&p));
    assert_eq!(ramp(&p).0, [32000.0, 14000.0]);
}

#[test]
fn house_takeoff() {
    same_takeoff("house");
}

#[test]
fn residential_takeoff() {
    same_takeoff("residential-6");
}

#[test]
fn tower_takeoff() {
    same_takeoff("tower-30");
}

/// Round outlines are written as true arcs and come back with the same area.
#[test]
fn round_floors_round_trip() {
    check("../tests/fixtures/round");
    same_takeoff("../tests/fixtures/round");
}

/// The two sides of a wide round beam may be written with an unlike number of points.
#[test]
fn half_rings_round_trip() {
    same_takeoff("round-tower");
}

/// Leaning columns are written as one body each and come back with foot, head and section.
#[test]
fn leaning_columns_round_trip() {
    let ex = "../tests/fixtures/raking";
    check(ex);
    same_takeoff(ex);
    let (p, _, m) = round_trip(ex);
    for e in &p.elements {
        let ElementData::Column(c) = &e.data else {
            continue;
        };
        let back = m.project.element(&e.id()).map(|b| &b.data);
        let Some(ElementData::Column(b)) = back else {
            panic!("{} is lost", e.id())
        };
        assert_eq!(b.lean, c.lean, "{}", e.id());
        let (q, r) = (p.grid.resolve(&c.at), m.project.grid.resolve(&b.at));
        let (q, r) = (q.unwrap(), r.unwrap());
        assert!((q.x - r.x).hypotenuse(q.y - r.y) < 1.0, "{}", e.id());
        let sort = std::mem::discriminant;
        let here = &p.types.column[&c.column_type].section;
        let there = &m.project.types.column[&b.column_type].section;
        assert_eq!(sort(here), sort(there), "{}", e.id());
    }
}

/// Roof faces and gable walls come back with their areas and volumes.
#[test]
fn roofs_round_trip() {
    check("../tests/fixtures/roofs");
    check("../tests/fixtures/skylights");
    same_takeoff("../tests/fixtures/roofs");
}

/// A ramp along an arc comes back as one.
#[test]
fn a_winding_ramp_round_trips() {
    check("../tests/fixtures/winding");
    check("../tests/fixtures/wing");
    same_takeoff("../tests/fixtures/wing");
    same_takeoff("../tests/fixtures/winding");
}

/// Holes for ducts are openings in the file; back here they are cut, but no elements.
#[test]
fn holes_for_runs_round_trip() {
    let (p, g, m) = round_trip("office");
    assert_eq!(g.passes.len(), 11);
    let count = |p: &Project| {
        p.elements
            .iter()
            .filter(|e| e.kind() == Kind::Opening)
            .count()
    };
    assert_eq!(count(&p), count(&m.project));
    for name in ["corridor-wall", "riser-wall"] {
        let id = bimowl_core::model::ElementId::new("L00", Kind::Wall, name);
        let (a, b) = (g.get(&id).unwrap(), m.geometry.get(&id).unwrap());
        let (full, a, b) = (
            a.solids.iter().map(|s| s.volume()).sum::<f64>(),
            a.net_volume(),
            b.net_volume(),
        );
        assert!(
            full - a > 1e6 && (a - b).abs() < 1e3,
            "{name}: {full} {a} {b}"
        );
    }
}

/// Ducts, pipes and trays come back by their axis, section and medium.
#[test]
fn runs_round_trip() {
    same_takeoff("office");
    same_takeoff("../tests/fixtures/runs");
    let (p, g, m) = round_trip("../tests/fixtures/runs");
    for (i, e) in p
        .elements
        .iter()
        .enumerate()
        .filter(|(_, e)| e.kind().is_run())
    {
        let k = m.project.elements.iter().position(|x| x.id() == e.id());
        let (a, b) = (&g.items[i].solids, &m.geometry.items[k.unwrap()].solids);
        assert_eq!(a.len(), b.len(), "{}", e.id());
        for (a, b) in a.iter().zip(b) {
            assert!((a.z0 - b.z0).abs() < 0.01 && (a.z1 - b.z1).abs() < 0.01);
            assert!((a.volume() - b.volume()).abs() < 1.0, "{}", e.id());
        }
    }
    let of = |p: &Project| -> Vec<_> {
        let all = p.types.run.iter();
        all.map(|(k, t)| (k.clone(), t.section, t.medium.clone(), t.material.clone()))
            .collect()
    };
    assert_eq!(of(&p), of(&m.project));
}

/// A stair with a landing comes back with both flights.
#[test]
fn turning_stairs_round_trip() {
    let (p, _, m) = round_trip("courtyard");
    let mut n = 0;
    for e in &p.elements {
        let ElementData::Stair(s) = &e.data else {
            continue;
        };
        let there = m.project.element(&e.id()).map(|b| &b.data);
        let Some(ElementData::Stair(t)) = there else {
            panic!("{} is lost", e.id())
        };
        let (b, c) = (s.back.unwrap(), t.back.unwrap());
        assert!((b.beside - c.beside).abs() < 1.0, "{}", e.id());
        assert!((b.landing - c.landing).abs() < 1.0, "{}", e.id());
        assert!((s.width - t.width).abs() < 1.0, "{}", e.id());
        let (one, two) = (p.climb(&e.level, s), m.project.climb(&e.level, t));
        let (one, two) = (one.unwrap(), two.unwrap());
        assert_eq!(one.risers, two.risers);
        assert!((one.length() - two.length()).abs() < 1.0, "{}", e.id());
        n += 1;
    }
    assert_eq!(n, 8);
}

/// A wing at an angle, and a thin rail along a circle whose sides have unlike numbers of points.
#[test]
fn school_round_trip() {
    check("school");
    same_takeoff("school");
}

/// A stair with steps lower than bimowl's own keeps their number, with a landing and without.
#[test]
fn low_steps_round_trip() {
    let src = "building \"Low steps\"\ngrid x A..C every 6000\ngrid y 1..2 every 6000\n\
        level L00 at 0 use t\nlevel L01 at 3000\n\
        type slab S20 thickness 200 material concrete\n\
        region well within A/1 .. B/2 west 2400\n\
        template t\n  slab S20 within A/1 .. C/2\n\
        \x20 stair within well from south turn right riser 160 tread 290 as a\n\
        \x20 stair from B/1+(1000,200) to B/1+(1000,5700) riser 155 as b\n\
        \x20 stair from B/1+(3000,200) to B/1+(3000,5700) as c\n";
    let l = bimowl_core::resolve::MemLoader([("m.bimowl".to_string(), src.to_string())].into());
    let p = bimowl_core::resolve::load_sources("m.bimowl", &l)
        .project
        .expect("resolves");
    let m = import("m.ifc", &bimowl_ifc::write(&p, "m.ifc")).expect("reads back");
    for (name, n) in [("a", 19), ("b", 20), ("c", 18)] {
        let id = format!("L00/stair/{name}");
        let e = m.project.elements.iter().find(|e| e.id().to_string() == id);
        let ElementData::Stair(s) = &e.expect("is there").data else {
            panic!("{id}")
        };
        assert_eq!(m.project.climb("L00", s).unwrap().risers, n, "{id}");
    }
}

/// Doors of two leaves, doors that slide and a door in a wall that leans come back as they are.
#[test]
fn doors_round_trip() {
    for ex in ["hall", "savoye"] {
        check(&format!("../tests/fixtures/{ex}"));
    }
    let (p, _, m) = round_trip("../tests/fixtures/leaning");
    let hung = |p: &Project, g: &Geometry| -> Vec<_> {
        let doors = p.elements.iter().zip(&g.items);
        let swing = |(e, it): (&bimowl_core::model::Element, &Item)| match &e.data {
            ElementData::Door(d) => bimowl_geom::doors::swing(&p.types, d, it).map(|s| s.hung),
            _ => None,
        };
        doors.filter_map(swing).collect()
    };
    let g = bimowl_geom::build(&p);
    assert_eq!(hung(&p, &g).len(), 1);
    assert_eq!(hung(&p, &g), hung(&m.project, &m.geometry));
}

/// The walls, guards, steps and drives of terraces have the bodies they were written with, those
/// under a slope too; a picture shows them.
#[test]
fn terraces_come_back_with_their_bodies() {
    let mut leaning = 0;
    for ex in ["slope", "stops"] {
        let (_, g, m) = round_trip(&format!("../tests/fixtures/{ex}"));
        let stands = g.site.iter().filter(|x| !x.pieces.is_empty());
        let stands: Vec<_> = stands.collect();
        assert!(!stands.is_empty());
        for x in &stands {
            let y = m.geometry.site.iter().find(|y| y.name == x.name);
            let y = y.unwrap_or_else(|| panic!("{} is lost", x.name));
            assert_eq!(x.pieces.len(), y.pieces.len(), "{}", x.name);
            for (a, b) in x.pieces.iter().zip(&y.pieces) {
                leaning += usize::from(a.lean.is_some());
                let Profile::Polygon { outer, .. } = &a.solid.profile else {
                    panic!("round")
                };
                for q in outer {
                    let off = (a.top(*q) - b.top(*q)).abs() + (a.foot(*q) - b.foot(*q)).abs();
                    assert!(off < 0.5, "{}: {off}", x.name);
                }
            }
        }
        let shown = bimowl_geom::site::site(&m.project, &m.geometry);
        let ground = m.geometry.land.len();
        assert!(ground > 1, "{ex}");
        assert_eq!(shown.len(), stands.len() + ground, "{ex}");
    }
    assert!(leaning > 0);
}

/// Ground, street, pool and paving come back as they are, on ground that falls and with holes; so does
/// what one sees of doors and windows.
#[test]
fn the_ground_and_the_look_of_doors_come_back() {
    use bimowl_geom::{Prism, site};
    for name in ["../tests/fixtures/slope", "villa"] {
        let (p, g, back) = round_trip(name);
        let ours = site::land(&p, &g);
        let read = site::land(&back.project, &back.geometry);
        let names = |v: &[site::Body]| {
            let all = v.iter().map(|b| (b.name.clone(), b.look.clone()));
            all.collect::<Vec<_>>()
        };
        assert!(ours.len() > 3, "{name}");
        assert_eq!(names(&ours), names(&read), "{name}");
        for (a, b) in ours.iter().zip(&read) {
            let volume = |x: &site::Body| x.slices().iter().map(Prism::volume).sum::<f64>();
            let (v, w) = (volume(a), volume(b));
            assert!((v - w).abs() < 1e-3 * v, "{name} {}: {v} {w}", a.name);
            assert!((a.solid.z1 - b.solid.z1).abs() < 0.1, "{name} {}", a.name);
        }
        for (t, d) in &p.types.door {
            let Some(got) = back.project.types.door.get(t) else {
                continue;
            };
            assert_eq!(d.frame.material, got.frame.material, "{name} {t}");
            let look = |p: &bimowl_core::model::Project| {
                let of = p.types.worn.get(&(Kind::Door, t.clone()));
                of.and_then(|w| w.look.clone())
            };
            assert_eq!(look(&p), look(&back.project), "{name} {t}");
        }
    }
}

/// Every element of the villa looks the same from its IFC: outside, inside, top and what is under it.
#[test]
fn looks_come_back() {
    for name in ["villa", "bend"] {
        let (p, g, back) = round_trip(name);
        assert!(!p.types.worn.is_empty(), "{name}");
        let looks = |p: &bimowl_core::model::Project, g: &bimowl_geom::Geometry| {
            let mut all = std::collections::BTreeMap::new();
            for (e, it) in p.elements.iter().zip(&g.items) {
                if matches!(e.kind(), Kind::Space | Kind::Opening | Kind::Piece) {
                    continue;
                }
                let shown = |w: &str| (w.to_string(), p.types.finish(w).colour);
                let own = it.worn.look.clone();
                let side = |w: &Option<String>| {
                    let w = w.clone().or(own.clone());
                    shown(&w.unwrap_or_else(|| it.material.clone()))
                };
                let sides = it.sides.as_ref().map(|s| !s.inside.is_empty());
                let ends = [it.layers.first(), it.layers.last()];
                let ends = ends.map(|l| l.map(|l| shown(&l.material)));
                let seen = (side(&it.worn.outside), side(&it.worn.inside), sides, ends);
                all.insert(it.id.to_string(), seen);
            }
            all
        };
        let (ours, read) = (looks(&p, &g), looks(&back.project, &back.geometry));
        let both = ours.keys().filter(|id| read.contains_key(*id)).count();
        assert!(both > 30, "{name}: {both} of {}", ours.len());
        let sided = back.geometry.items.iter().filter(|it| it.sides.is_some());
        assert!(sided.count() > 3, "{name}");
        let mut off = Vec::new();
        for (id, a) in &ours {
            if read.get(id).is_some_and(|b| a != b) {
                off.push(format!("{id}: {a:?}\n  {:?}", read[id]));
            }
        }
        assert!(off.is_empty(), "{name}:\n{}", off.join("\n"));
    }
}
