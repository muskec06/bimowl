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
    let p = load_sources(&format!("{}/examples/{ex}/main.bimowl", root()), &FsLoader)
        .project
        .expect("example resolves");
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
            "W0601 1 IFCFURNITURE skipped: no body geometry (#116)",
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
        (at(&r.start), at(&r.end), size, r.ease, r.to_level.clone())
    };
    assert_eq!(ramp(&m.project), ramp(&p));
    let (q, _, n) = round_trip("../tests/fixtures/eased");
    assert_eq!(ramp(&n.project), ramp(&q));
    assert_eq!(ramp(&q).3, 3000.0);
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
    check("../tests/fixtures/eased");
    same_takeoff("../tests/fixtures/eased");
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

/// Pieces by their IDs: type, bodies and parts, to a tenth of a millimetre.
fn pieces(p: &Project, g: &Geometry, kind: Kind) -> BTreeMap<String, String> {
    let all = p.elements.iter().zip(&g.items);
    let body = |s: &bimowl_geom::Prism| {
        let tenth = |v: f64| (v * 10.0).round() as i64;
        let ring = match &s.profile {
            Profile::Polygon { outer, .. } => {
                let mut all: Vec<_> = outer.iter().map(|q| (tenth(q.x), tenth(q.y))).collect();
                all.sort_unstable();
                all
            }
            Profile::Circle { center, radius } => {
                vec![(tenth(center.x), tenth(center.y)), (tenth(*radius), 0)]
            }
        };
        format!("{ring:?} {} {}", tenth(s.z0), tenth(s.z1))
    };
    let all = all.filter(|(_, it)| it.kind == kind && !it.solids.is_empty());
    all.map(|(e, it)| {
        let bodies: Vec<String> = it.solids.iter().map(body).collect();
        let parts = it.parts.iter().map(|x| {
            let all: Vec<String> = x.solids.iter().map(body).collect();
            format!("{} {all:?}", x.material)
        });
        let parts: Vec<String> = parts.collect();
        let ty = e.type_name().unwrap_or_default();
        let room = match &e.data {
            ElementData::Piece(x) => x.room.as_str(),
            _ => "",
        };
        let text = format!("{ty} in {room} of {}: {bodies:?} {parts:?}", it.material);
        (it.id.to_string(), text)
    })
    .collect()
}

fn same_pieces(a: &BTreeMap<String, String>, b: &BTreeMap<String, String>, what: &str) {
    let off: Vec<_> = (a.iter())
        .filter(|(id, x)| b.get(*id) != Some(x))
        .map(|(id, x)| format!("{id}: {x}\n  {:?}", b.get(id)))
        .collect();
    assert!(
        off.is_empty(),
        "{what}: {} differ\n{}",
        off.len(),
        off[..off.len().min(3)].join("\n")
    );
    assert_eq!(a.len(), b.len(), "{what}");
}

/// The villa written, read and written again has the same furniture and radiators.
#[test]
fn furniture_comes_back() {
    for (name, count) in [
        ("villa", 87),
        ("../gallery/attic", 17),
        ("../gallery/villa", 38),
    ] {
        let (p, g, back) = round_trip(name);
        // a room under a slope is read as high as it is on the average: so is the cord of its lamp
        let pieces = |p: &Project, g: &Geometry, kind| {
            let mut all = pieces(p, g, kind);
            all.retain(|id, _| !name.ends_with("attic") || !id.ends_with(".pendant"));
            all
        };
        let mut ours = pieces(&p, &g, Kind::Piece);
        assert_eq!(ours.len(), count, "{name}");
        same_pieces(
            &ours,
            &pieces(&back.project, &back.geometry, Kind::Piece),
            name,
        );
        for (t, w) in &p.types.watts {
            assert_eq!(back.project.types.watts.get(t), Some(w), "{name} {t}");
        }
        assert_eq!(back.project.types.cools, p.types.cools, "{name}");
        assert_eq!(back.project.types.litres, p.types.litres, "{name}");
        let again = import("again.ifc", &bimowl_ifc::write(&back.project, "again.ifc"));
        let again = again.unwrap_or_else(|d| panic!("{d}"));
        let mut last = pieces(&again.project, &again.geometry, Kind::Piece);
        // paving is not read back: what stood on it stands on its level
        let garden = bimowl_geom::furniture::garden(&p, &g.items);
        for i in garden {
            let id = g.items[i].id.to_string();
            ours.remove(&id);
            last.remove(&id);
        }
        same_pieces(&ours, &last, &format!("{name} again"));
    }
}

/// Gutters, downpipes, outlets and overflows: sides, ends, sizes and bodies.
#[test]
fn the_way_of_the_rain_comes_back() {
    for name in ["villa", "../tests/fixtures/drains"] {
        let (p, g, back) = round_trip(name);
        let ours = pieces(&p, &g, Kind::Drain);
        assert!(ours.len() > 2, "{name}");
        same_pieces(
            &ours,
            &pieces(&back.project, &back.geometry, Kind::Drain),
            name,
        );
        assert_eq!(p.types.drain, back.project.types.drain, "{name}");
        let pt = |p: &Project, a| p.grid.resolve(a).unwrap();
        for e in p.elements_of(Kind::Drain) {
            let other = back.project.element(&e.id()).unwrap();
            let (ElementData::Drain(a), ElementData::Drain(b)) = (&e.data, &other.data) else {
                panic!("{}", e.id());
            };
            assert_eq!(
                (a.part, a.side, &a.roof),
                (b.part, b.side, &b.roof),
                "{}",
                e.id()
            );
            for i in 0..2 {
                let (u, v) = (pt(&p, &a.ends[i]), pt(&back.project, &b.ends[i]));
                let off = (u.x - v.x).hypotenuse(u.y - v.y);
                // a pipe under its gutter has one line only, down
                let single = a.part == bimowl_core::model::DrainPart::Pipe
                    && i == 1
                    && g.items
                        .iter()
                        .any(|it| it.id == e.id() && it.solids.len() == 1);
                assert!(off < 0.1 || single, "{} end {i}: {off}", e.id());
            }
        }
    }
}

/// Furniture of other tools is a box with its name, as large as the piece and turned as it is.
#[test]
fn foreign_furniture_is_a_box() {
    let (text, _) = foreign();
    // a chair of a seat and a leg nobody can read, used twice, turned by 30 degrees and hung 400 up; a basin of
    // triangles without a type
    let more = "#200=IFCCARTESIANPOINT((0.,0.));
#201=IFCAXIS2PLACEMENT2D(#200,$);
#202=IFCRECTANGLEPROFILEDEF(.AREA.,$,#201,0.5,0.6);
#203=IFCDIRECTION((0.,0.,1.));
#204=IFCEXTRUDEDAREASOLID(#202,#24,#203,0.9);
#205=IFCSWEPTDISKSOLID(#204,0.01,$,$,$);
#206=IFCSHAPEREPRESENTATION(#3,'Body','SolidModel',(#204,#205));
#207=IFCREPRESENTATIONMAP(#24,#206);
#208=IFCCARTESIANPOINT((0.,0.,0.));
#209=IFCCARTESIANTRANSFORMATIONOPERATOR3D($,$,#208,1.,$);
#210=IFCMAPPEDITEM(#207,#209);
#211=IFCSHAPEREPRESENTATION(#3,'Body','MappedRepresentation',(#210));
#212=IFCPRODUCTDEFINITIONSHAPE($,$,(#211));
#213=IFCCARTESIANPOINT((2.,2.,0.4));
#214=IFCDIRECTION((0.8660254037844386,0.5,0.));
#215=IFCAXIS2PLACEMENT3D(#213,#203,#214);
#216=IFCLOCALPLACEMENT($,#215);
#217=IFCFURNITURE('0000000000000000000030',$,'Chair',$,$,#216,#212,$,$);
#218=IFCFURNITURETYPE('0000000000000000000031',$,'Eames 1:1',$,$,$,(#207),$,$,.NOTDEFINED.,.CHAIR.);
#219=IFCRELDEFINESBYTYPE('0000000000000000000032',$,$,$,(#217),#218);
#220=IFCCARTESIANPOINTLIST3D(((1.,1.,0.8),(1.6,1.,0.8),(1.,1.4,0.8),(1.,1.,1.)));
#221=IFCTRIANGULATEDFACESET(#220,$,.T.,((1,3,2),(1,2,4),(1,4,3),(2,3,4)),$);
#222=IFCSHAPEREPRESENTATION(#3,'Body','Tessellation',(#221));
#223=IFCPRODUCTDEFINITIONSHAPE($,$,(#222));
#224=IFCLOCALPLACEMENT($,#24);
#225=IFCSANITARYTERMINAL('0000000000000000000033',$,'Basin',$,$,#224,#223,$,$);
ENDSEC;
END-ISO-10303-21;";
    let cut = text.rfind("ENDSEC;").unwrap();
    let m = import("f.ifc", &format!("{}{more}\n", &text[..cut])).unwrap();
    let of = |name: &str| {
        let i = m.project.elements.iter().position(|e| e.name == name);
        let i = i.unwrap_or_else(|| panic!("{name}: {:?}", m.diags));
        let ty = m.project.elements[i].type_name().unwrap();
        (
            ty.to_string(),
            m.project.types.piece(ty).unwrap(),
            &m.geometry.items[i],
        )
    };
    let near = |a: f64, b: f64| assert!((a - b).abs() < 0.01, "{a} is not {b}");
    let (ty, t, it) = of("Chair");
    assert_eq!((ty.as_str(), t.shape), ("Eames 1:1", "box"));
    near(t.width, 500.0);
    near(t.depth, 600.0);
    let s = &it.solids[0];
    near(s.z0, 400.0);
    near(s.z1, 1300.0);
    near(s.profile.area(), 500.0 * 600.0);
    let Profile::Polygon { outer, .. } = &s.profile else {
        panic!("a box");
    };
    let east = outer.iter().map(|q| q.x).fold(f64::MIN, f64::max);
    near(east, 2000.0 + 250.0 * 0.866_025_4 + 300.0 * 0.5);
    let (_, t, it) = of("Basin");
    assert_eq!(
        [t.width, t.depth, t.height].map(f64::round),
        [600.0, 400.0, 200.0]
    );
    near(it.solids[0].z0, 800.0);
    // counted, by the name of the type
    let q = bimowl_qto::takeoff(&m.project, &m.geometry);
    assert_eq!(q.rows.iter().filter(|r| r.kind == Kind::Piece).count(), 2);
}

/// Nobody writes the pipes of radiators, so an IFC of ours has them once and its import finds the same.
#[test]
fn pipes_of_radiators_are_found_again() {
    let (p, g, back) = round_trip("villa");
    let pipes = |p: &Project, g: &Geometry| -> Vec<(String, String)> {
        let t = bimowl_qto::takeoff(p, g);
        let of = t.rows.iter().filter(|r| r.kind == Kind::Pipe);
        of.map(|r| (r.id.to_string(), format!("{:.2}", r.q[0].1)))
            .collect()
    };
    let ours = pipes(&p, &g);
    // one more for the loops of the living room
    assert_eq!(ours.len(), 39);
    // what goes to a shaft too: its holes say which one they are of
    let shafts = |p: &Project| -> Vec<_> {
        let all = p.shafts.iter().filter(|s| !s.media.is_empty());
        all.map(|s| {
            let at = s.outline(p)[0];
            (
                s.name.clone(),
                s.levels.clone(),
                s.media.clone(),
                at.x.round(),
                at.y.round(),
            )
        })
        .collect()
    };
    assert_eq!(shafts(&p).len(), 2);
    assert_eq!(shafts(&p), shafts(&back.project));
    assert_eq!(ours, pipes(&back.project, &back.geometry));
}

/// Sockets, switches and all the other points are where they were, at the same heights and with the same
/// names, and nothing is there twice.
#[test]
fn points_come_back() {
    let (p, g, back) = round_trip("villa");
    let all = |p: &Project, g: &Geometry| -> Vec<String> {
        let all = bimowl_points::points(p, g).points.into_iter();
        let mut all: Vec<String> = all
            .map(|x| {
                let (a, b, z) = (x.at.x.round(), x.at.y.round(), x.z.round());
                format!("{} {} x{} at {a:.0},{b:.0} {z:.0}", x.id, x.sort, x.count)
            })
            .collect();
        all.sort();
        all
    };
    let (ours, read) = (all(&p, &g), all(&back.project, &back.geometry));
    assert!(ours.len() == 118, "{}", ours.len());
    let off: Vec<_> = ours.iter().filter(|x| !read.contains(x)).collect();
    let more: Vec<_> = read.iter().filter(|x| !ours.contains(x)).collect();
    assert!(off.is_empty() && more.is_empty(), "{off:#?}\n{more:#?}");
    assert!(back.diags.is_empty(), "{:?}", back.diags);
    // as few words as the model has for it
    assert!(back.project.points.len() < 9, "{:?}", back.project.points);
}

/// Every kind of line: moved, taken away, over a table, in the middle, named, two in one place.
#[test]
fn lines_for_points_are_found_again() {
    let src = "building \"P\"
grid x A B at 0 6000
grid y 1 2 at 0 5000
level L00 at 0
level RF at 3000
type wall W20 thickness 200 material masonry
type slab S20 thickness 200 material concrete
type door D90 size 900x2100
finish bath ceiling board drop 300
override L00
  slab S20 within A/1 .. B/2
  wall W20 along 1, 2
  wall W20 along A, B
  door D90 on 1 between A and B at 400
  space bath within A/1 .. B/2 as bath
  furnish bath: basin on north, toilet on east, table on south from east 1200
points bath: water of basin height 700, no light of basin, light over table, socket x2 on west from north 700 height 1200 as razor, light centre, power on south from east 500
override RF
  slab S20 within A/1 .. B/2
";
    // the same with lamps: one for all, one of a line, one on the wall, one of a piece where it is and one higher
    let lamps = src
        .replace(
            "finish bath",
            "type lamp light lumens 900 watts 8\ntype lamp SPOT lumens 600.5 watts 7\ntype lamp RING lumens 2000 watts 18 shape ring size 450\nfinish bath",
        )
        .replace(
            "no light of basin, light over table,",
            "SPOT of basin, RING over table, light on west from south 900,",
        )
        .replace("light centre,", "SPOT x2 on west from south 2000 height 2000 as pair, light centre,");
    let higher = lamps.replace("SPOT of basin", "SPOT of basin height 2100");
    // rows, one beside the light over the table; a guess by lux comes back as the count it gave
    let rows = lamps.replace("light centre,", "RING for 400 lux,").replace(
        "light on west from south 900,",
        "SPOT x6 as row, light on west from south 900,",
    );
    for src in [src, &lamps, &higher, &rows] {
        found_again(src);
    }
}

fn found_again(src: &str) {
    struct One(String);
    impl bimowl_core::resolve::Loader for One {
        fn read(&self, _: &str) -> Result<String, String> {
            Ok(self.0.clone())
        }
    }
    let l = load_sources("m.bimowl", &One(src.into()));
    let p = l.project.unwrap_or_else(|| panic!("{:?}", l.diags));
    let g = bimowl_geom::build(&p);
    let back = import("x.ifc", &bimowl_ifc::write(&p, "x.ifc")).expect("reads");
    let all = |p: &Project, g: &Geometry| -> Vec<String> {
        let all = bimowl_points::points(p, g).points.into_iter();
        let all = all.map(|x| format!("{} {} x{} {:.0} {:?}", x.id, x.sort, x.count, x.z, x.lamp));
        let mut all: Vec<String> = all.collect();
        all.sort();
        all
    };
    assert_eq!(
        all(&p, &g),
        all(&back.project, &back.geometry),
        "{:?}",
        back.project.points
    );
    assert_eq!(p.types.lamps, back.project.types.lamps);
}

/// Who makes a piece, what they call it and what it costs.
#[test]
fn products_come_back() {
    let (p, _, back) = round_trip("../tests/fixtures/catalogue");
    let said = |p: &Project| -> Vec<_> {
        let all = p.types.products.iter().filter(|x| x.0 != "UNUSED");
        all.map(|(n, x)| (n.clone(), x.maker.clone(), x.code.clone(), x.price))
            .collect()
    };
    assert_eq!(said(&p).len(), 2);
    assert_eq!(said(&p), said(&back.project));
}

/// Floors, walls, ceilings and skirting of rooms come back as what a use wears, with the same amounts.
#[test]
fn rooms_wear_what_they_wore() {
    for ex in ["villa", "office"] {
        let (p, g, back) = round_trip(ex);
        assert!(back.diags.is_empty(), "{ex}: {:?}", back.diags);
        let mut ours = p.types.finishes.clone();
        let used = |u: &str| {
            let of = |e: &bimowl_core::model::Element| matches!(&e.data, ElementData::Space(s) if s.usage == u && !s.massing);
            p.elements.iter().any(of)
        };
        ours.retain(|u, f| used(u) && *f != Default::default());
        assert!(ours.len() > 3);
        assert_eq!(back.project.types.finishes, ours, "{ex}");
        let worn = |p: &Project, g: &Geometry| -> Vec<String> {
            let all = bimowl_qto::takeoff(p, g).layers.into_iter();
            let all = all.filter(|(_, r)| r.kind == Kind::Space);
            all.map(|(face, r)| format!("{face:?} {} {} {:.1}", r.id, r.material, r.q[0].1))
                .collect()
        };
        assert!(worn(&p, &g).len() > 15, "{ex}: {:?}", worn(&p, &g));
        assert_eq!(worn(&back.project, &back.geometry), worn(&p, &g), "{ex}");
    }
}

/// Coverings that only lie in the space are read too; a room unlike most of its use has a finish of its own.
#[test]
fn most_rooms_of_a_use_say_what_it_wears() {
    let src = "building \"x\"\ngrid x A..D every 4000\ngrid y 1 2 at 0 4000\nlevel L00 at 0\nlevel L01 at 3000
type wall W20 thickness 200 material masonry\ntype slab S20 thickness 200 material concrete
finish bedroom floor oak walls paint ceiling board drop 300 skirting oak
template t\n  slab S20 within A/1 .. D/2\n  wall W20 loop A/1 D/1 D/2 A/2 as ring\n  wall W20 along B, C from 1 to 2 as mid
override L00
  space bedroom within A/1 .. B/2 as one\n  space bedroom within B/1 .. C/2 as two\n  space bedroom within C/1 .. D/2 as three\n";
    let src = src
        .replace("L00 at 0\n", "L00 at 0 use t\n")
        .replace("L01 at 3000", "L01 at 3000 use t");
    // one with a floor and a ceiling of its own goes there and comes back
    let own = format!(
        "{src}finish two levels L00 floor tile ceiling board drop 450 border 500 drop 600 cove\n"
    );
    let of = bimowl_core::resolve::MemLoader([("m.bimowl".to_string(), own)].into());
    let p = load_sources("m.bimowl", &of).project.expect("resolves");
    let back = import("x.ifc", &bimowl_ifc::write(&p, "x.ifc")).unwrap();
    assert_eq!(back.project.types.finishes, p.types.finishes);
    assert_eq!(back.project.types.rooms, p.types.rooms);
    assert_eq!(back.project.types.rooms["L00/space/two"].drop, 450.0);
    assert!(
        back.project.types.rooms["L00/space/two"]
            .border
            .is_some_and(|b| b.cove)
    );
    // strips along one wall too
    let own = format!(
        "{src}finish one levels L00 ceiling board border north 500 drop 300\n\
         finish three levels L00 ceiling board drop 100 border west 700 drop 400 cove\n"
    );
    let of = bimowl_core::resolve::MemLoader([("m.bimowl".to_string(), own)].into());
    let p = load_sources("m.bimowl", &of).project.expect("resolves");
    let back = import("x.ifc", &bimowl_ifc::write(&p, "x.ifc"))
        .unwrap()
        .project;
    let worn = |p: &Project| -> Vec<_> {
        let rooms = p.elements.iter().filter(|e| e.kind() == Kind::Space);
        rooms
            .map(|e| (e.id().to_string(), p.worn(e).cloned()))
            .collect()
    };
    assert_eq!(worn(&back), worn(&p));
    let of = bimowl_core::resolve::MemLoader([("m.bimowl".to_string(), src)].into());
    let r = load_sources("m.bimowl", &of);
    let p = r.project.unwrap_or_else(|| panic!("{:?}", r.diags));
    let ifc = bimowl_ifc::write(&p, "x.ifc");
    let lines = || ifc.lines().filter(|l| !l.contains("IFCRELCOVERSSPACES"));
    let all = lines().collect::<Vec<_>>().join("\n");
    let back = import("x.ifc", &all).unwrap();
    assert!(back.diags.is_empty(), "{:?}", back.diags);
    assert_eq!(back.project.types.finishes, p.types.finishes);
    // one of them has its board on the walls
    let other = lines().map(|l| match l.contains("L00/space/one/ceiling") {
        true => l.replace(".CEILING.", ".CLADDING."),
        false => l.to_string(),
    });
    let back = import("x.ifc", &other.collect::<Vec<_>>().join("\n")).unwrap();
    assert_eq!(back.project.types.finishes, p.types.finishes);
    assert!(back.diags.is_empty(), "{:?}", back.diags);
    let own = &back.project.types.rooms;
    assert_eq!(own.len(), 1);
    let f = &own["L00/space/one"];
    assert!(f.ceiling.is_none() && f.walls.as_deref() == Some("board"));
}

/// Water a boiler and a tank keep, and what a boiler gives.
#[test]
fn litres_come_back() {
    let own = "building \"T\"\ngrid x A B at 0 6000\ngrid y 1 2 at 0 4000\nlevel L00 at 0\nlevel L01 at 3000\n\
        type piece K shape boiler size 600x650 height 1900 watts 24000 litres 150\n\
        type piece T shape tank size 1200x1200 height 1700 litres 2000\n\
        type piece A shape air-unit size 1800x900 height 1500 air 1400 recovers 75 percent\n\
        override L00\n  space plant within A/1 .. B/2 as plant\n  furnish plant: K on north, T on south, A on west\n";
    let of = bimowl_core::resolve::MemLoader([("m.bimowl".to_string(), own.to_string())].into());
    let p = load_sources("m.bimowl", &of).project.expect("resolves");
    let back = import("x.ifc", &bimowl_ifc::write(&p, "x.ifc")).unwrap();
    let t = &back.project.types;
    assert_eq!((t.litres["K"], t.litres["T"]), (150.0, 2000.0));
    assert_eq!(
        (t.watts["K"], t.keeps("T")),
        (24000.0, Some((2000.0, true)))
    );
    assert_eq!((t.moves["A"], t.recovers["A"]), (1400.0, 0.75));
    assert!(back.project.types.piece("A").unwrap().shape == "air-unit");
}
