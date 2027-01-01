// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Distances and overlaps computed by hand on small plans.

use super::*;
use bimowl_core::resolve::{MemLoader, load_sources};

/// Two storeys; the riser stands at x 0..500, y 0..500.
const HOUSE: &str = r#"building "Wet"
grid x A B C at 0 5000 10000
grid y 1 2 3 at 0 4000 8000
type slab S20 thickness 200 material concrete
levels L00..L01 from 0 step 3000 use typical
region riser within A/1 .. A/1+(500,500)
shaft riser within riser levels L00..L01 for water, drain
needs bath, wc water, drain
template typical
  slab S20 within A/1 .. C/3
"#;

fn load(src: &str) -> (Project, Geometry, Vec<(String, u32, u32)>) {
    let l = MemLoader([("m.bimowl".to_string(), src.to_string())].into());
    let loaded = load_sources("m.bimowl", &l);
    let p = loaded
        .project
        .unwrap_or_else(|| panic!("{:?}", loaded.diags));
    let g = bimowl_geom::build(&p);
    (p, g, loaded.origins)
}

fn found(rules: &str, l00: &str, l01: &str) -> Vec<String> {
    let src = format!("{rules}\n{HOUSE}override L00\n  {l00}\noverride L01\n  {l01}\n");
    let (p, g, o) = load(&src);
    let all = warnings(&p, &g, &o).into_iter();
    all.map(|d| format!("{} {}", d.code, d.message)).collect()
}

fn rect(x0: Mm, y0: Mm, x1: Mm, y1: Mm) -> Vec<Point2> {
    [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
        .map(|(x, y)| Point2::new(x, y))
        .to_vec()
}

#[test]
fn distances_by_hand() {
    let a = rect(0.0, 0.0, 500.0, 500.0);
    // beside, across a corner (3-4-5), touching, inside, crossing without a corner inside
    for (b, want) in [
        (rect(2500.0, 100.0, 3000.0, 400.0), 2000.0),
        (rect(3500.0, 4500.0, 4000.0, 5000.0), 5000.0),
        (rect(500.0, 0.0, 900.0, 500.0), 0.0),
        (rect(100.0, 100.0, 200.0, 200.0), 0.0),
        (rect(-100.0, 200.0, 900.0, 300.0), 0.0),
    ] {
        assert!((distance(&a, &b) - want).abs() < 1e-6, "{b:?}");
        assert!((distance(&b, &a) - want).abs() < 1e-6, "{b:?}");
    }
}

#[test]
fn shared_area_by_hand() {
    // an L of 3 m² and a square in its notch, then one over both legs
    let l: Vec<Point2> = [(0, 0), (2, 0), (2, 1), (1, 1), (1, 2), (0, 2)]
        .map(|(x, y)| Point2::new(f64::from(x) * 1000.0, f64::from(y) * 1000.0))
        .to_vec();
    let turned: Vec<Point2> = l.iter().rev().copied().collect();
    for l in [&l, &turned] {
        assert!(shared(l, &rect(1000.0, 1000.0, 2000.0, 2000.0)) < 1.0);
        assert!((shared(l, &rect(500.0, 500.0, 1500.0, 1500.0)) - 750_000.0).abs() < 1.0);
        assert!((shared(l, l) - 3_000_000.0).abs() < 1.0);
    }
}

#[test]
fn a_room_too_far_is_one_warning() {
    let far = "space bath within A/1+(3500,4500) .. C/3 as b";
    // no limit without the rule
    assert_eq!(found("", far, "space office within A/1 .. C/3"), [""; 0]);
    let limit = "rule room shaft max 4999";
    assert_eq!(
        found(limit, far, "space office within A/1 .. C/3"),
        ["W0530 L00/space/b is 5000 mm from riser, the nearest shaft for water, drain (max 4999)"]
    );
    let enough = "rule room shaft max 5000";
    assert_eq!(
        found(enough, far, "space office within A/1 .. C/3"),
        [""; 0]
    );
    // a line for one medium goes before the one for all
    let drain = "rule room shaft max 9000\nrule room shaft max 3000 for drain";
    assert_eq!(
        found(drain, far, "space office within A/1 .. C/3"),
        ["W0530 L00/space/b is 5000 mm from riser, the nearest shaft for drain (max 3000)"]
    );
}

#[test]
fn a_missing_medium_is_one_warning() {
    let bath = "space bath within A/1 .. B/2 as b";
    let gas = "needs kitchen gas";
    assert_eq!(
        found(
            gas,
            "space kitchen within B/1 .. C/2 as k",
            "space kitchen within B/1 .. C/2 as k"
        ),
        ["W0530 no shaft for gas: 2 rooms need it, first L00/space/k"]
    );
    let src = HOUSE.replace("levels L00..L01 for", "levels L01..L02 for");
    let src = src.replace("levels L00..L01 from", "levels L00..L02 from");
    let (p, g, o) = load(&format!("{src}override L00..L01\n  {bath}\n"));
    let all: Vec<String> = warnings(&p, &g, &o)
        .into_iter()
        .map(|d| d.message)
        .collect();
    assert_eq!(
        all,
        ["no shaft for water, drain on L00: L00/space/b needs it"]
    );
}

#[test]
fn wet_over_dry_and_beside_wet() {
    let rule = "rule wet over not bedroom, living";
    let bed = "space bedroom within A/1 .. B/2 as bed";
    assert_eq!(
        found(rule, bed, "space bath within A/1 .. B/2 as b"),
        ["W0531 wet room L01/space/b lies over L00/space/bed"]
    );
    // side by side, and over a use the rule does not name
    assert_eq!(
        found(rule, bed, "space bath within B/1 .. C/2 as b"),
        [""; 0]
    );
    let hall = "space hall within A/1 .. B/2 as hall";
    assert_eq!(
        found(rule, hall, "space bath within A/1 .. B/2 as b"),
        [""; 0]
    );
    let of = |up: &str| {
        let (l0, l1) = ("space bath within A/1 .. B/2 as b", up);
        let (p, g, _) = load(&format!(
            "{HOUSE}override L00\n  {l0}\noverride L01\n  {l1}\n"
        ));
        rooms(&p, &g)
            .iter()
            .map(|r| r.unstacked)
            .collect::<Vec<_>>()
    };
    assert_eq!(of("space wc within A/1 .. B/2 as w"), [false, false]);
    assert_eq!(of("space wc within B/1 .. C/2 as w"), [false, true]);
}

/// Floor to floor 3 m, a slab of 200 with a beam 500 deep across the middle.
const RUNS: &str = r#"building "Runs"
grid x A B at 0 10000
grid y 1 2 3 at 0 4000 8000
type slab S20 thickness 200 material concrete
type beam B30 section 300x500 material concrete
type duct SUP section 500x300 medium air
type pipe CW diameter 100 medium water
type tray T30 section 300x60 medium power
finish office ceiling board drop 400
level L00 at 0 use low
level L01 at 3000 use up
template low
  slab S20 within A/1 .. B/3
  space office within A/1 .. B/2
template up
  slab S20 within A/1 .. B/3
  beam B30 along 2
override L00
"#;

#[test]
fn heights_and_lengths_of_runs_by_hand() {
    // foot and top, length and surface
    for (line, z, length, surface) in [
        (
            "duct SUP along A offset 5000 under beams",
            (2150.0, 2450.0),
            8.0,
            12.8,
        ),
        (
            "duct SUP along A offset 5000 under slab",
            (2450.0, 2750.0),
            8.0,
            12.8,
        ),
        // short of the beam, and beside it
        (
            "duct SUP along A from 1 to 2 offset 5000 under slab gap 0",
            (2500.0, 2800.0),
            4.0,
            6.4,
        ),
        (
            "duct SUP along 2 offset 400 under beams",
            (2450.0, 2750.0),
            10.0,
            16.0,
        ),
        (
            "duct SUP along 2 offset 399 under beams",
            (2150.0, 2450.0),
            10.0,
            16.0,
        ),
        // the ceiling hangs 400 below the slab and is 12.5 thick
        (
            "tray T30 along A offset 5000 above ceiling",
            (2462.5, 2522.5),
            8.0,
            0.0,
        ),
        (
            "pipe CW along A offset 5000 under slab",
            (2650.0, 2750.0),
            8.0,
            2.513_274,
        ),
        (
            "duct SUP from A/1 to B/1 to B/3 under beams as bend",
            (2150.0, 2450.0),
            18.0,
            28.8,
        ),
    ] {
        let (p, g, o) = load(&format!("{RUNS}  {line}\n"));
        let i = p.elements.iter().position(|e| e.kind().is_run()).unwrap();
        for s in &g.items[i].solids {
            assert!(
                (s.z0 - z.0).abs() < 1e-6 && (s.z1 - z.1).abs() < 1e-6,
                "{line}: {s:?}"
            );
        }
        let ElementData::Run(r) = &p.elements[i].data else {
            panic!("{line}");
        };
        let of = &p.types.run[&(r.kind, r.run_type.clone())];
        let long: f64 = runs::lines(&p, r).iter().map(|l| l.length()).sum();
        assert!((long / 1000.0 - length).abs() < 1e-9, "{line}");
        if surface > 0.0 {
            assert!((long * of.girth() / 1e6 - surface).abs() < 1e-5, "{line}");
        }
        assert_eq!(loose_runs(&p, &g, &o).len(), 0, "{line}");
    }
    // the bend is filled once: 18 m by 0.5 m
    let (p, g, _) = load(&format!(
        "{RUNS}  duct SUP from A/1 to B/1 to B/3 under beams as bend\n"
    ));
    let i = p.elements.iter().position(|e| e.kind().is_run()).unwrap();
    assert!((g.items[i].net_volume() / 1e9 - 18.0 * 0.5 * 0.3).abs() < 1e-9);
}

#[test]
fn a_run_with_nothing_over_it() {
    let of = |l: &str| {
        let (p, g, o) = load(&format!("{RUNS}{l}\n"));
        let all = warnings(&p, &g, &o).into_iter();
        all.map(|d| format!("{} {}", d.code, d.message))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        of("  tray T30 along B from 2 to 3 offset -1000 above ceiling as t"),
        ["W0532 L00/tray/t has no ceiling over its way"]
    );
    assert_eq!(
        of("override L01\n  duct SUP along A offset 5000 under beams as top"),
        ["W0532 L01/duct/top has no slab over its way"]
    );
}

fn of_run<'a>(p: &'a Project, g: &'a Geometry, name: &str) -> (&'a bimowl_geom::Item, f64) {
    let i = p.elements.iter().position(|e| e.id().as_str() == name);
    let i = i.unwrap_or_else(|| panic!("{name}"));
    let ElementData::Run(r) = &p.elements[i].data else {
        panic!("{name}");
    };
    let long: f64 = runs::lines(p, r).iter().map(|l| l.length()).sum();
    (&g.items[i], long)
}

#[test]
fn routes_of_the_office_by_hand() {
    let (p, g, o) = load(include_str!("../../../examples/office/main.bimowl"));
    // x: the riser ends at 17.0, the corridor at 6.0; its middle line is y 6.15. From the left
    // (south) lie the tray, supply and extract, 50 apart: y 5.75, 6.10 and 6.50. The branches
    // stand at x 11.45 (office), 8.825 and 9.225 (meeting) and 14.45 (wc)
    let supply = (17.0 - 8.825) + (6.10 - 2.7) + (8.85 - 6.10);
    let extract = (17.0 - 9.225) + 2.0 * (8.85 - 6.50);
    for (name, metres) in [
        ("L00/duct/supply", supply),
        ("L00/duct/extract", extract),
        ("L00/tray/power", 17.0 - 6.0),
    ] {
        let (_, long) = of_run(&p, &g, name);
        assert!((long / 1000.0 - metres).abs() < 1e-9, "{name}: {long}");
    }
    assert!(loose_runs(&p, &g, &o).is_empty());
    // nothing runs through anything else over the ceilings, nor twice through itself
    let names = ["L00/duct/supply", "L00/duct/extract", "L00/tray/power"];
    let all: Vec<_> = names
        .iter()
        .flat_map(|n| of_run(&p, &g, n).0.solids.iter())
        .collect();
    for (k, a) in all.iter().enumerate() {
        for b in &all[k + 1..] {
            let (Profile::Polygon { outer: u, .. }, Profile::Polygon { outer: v, .. }) =
                (&a.profile, &b.profile)
            else {
                panic!();
            };
            let high = a.z1.min(b.z1) - a.z0.max(b.z0);
            assert!(high <= 1e-6 || shared(u, v) < 1.0, "{a:?} {b:?}");
        }
    }
}

#[test]
fn routes_round_a_corner_do_not_cross() {
    let (p, g, _) = load(include_str!("../../../tests/golden/resolve/routes.bimowl"));
    // the shaft ends at x 1.2; hall-1 has its middle at y 7.0, hall-2 at x 13.0. Supply on the
    // left, 400 and 300 wide, 50 apart: 0.175 to the left of the middle, extract 0.225 right
    let (_, sup) = of_run(&p, &g, "L00/duct/sup");
    // hall-1, hall-2, then the branches: south, west, east
    let want = (12.825 - 1.2) + (13.325 - 7.175);
    let want = want + (7.175 - 3.0) + (12.825 - 9.0) + (16.0 - 12.825);
    assert!((sup / 1000.0 - want).abs() < 1e-9, "{sup} {want}");
    let (_, ext) = of_run(&p, &g, "L00/duct/ext");
    let want = (13.225 - 1.2) + (13.725 - 6.775) + (13.225 - 9.0);
    assert!((ext / 1000.0 - want).abs() < 1e-9, "{ext} {want}");
}

/// The branch to a room with a column in its middle stands
/// beside it, and what leaves the shaft by another side takes no place from the others.
#[test]
fn branches_stand_beside_columns() {
    let text = |column: &str| {
        format!(
            "building \"B\"\ngrid x A B C at 0 6000 12000\ngrid y 1 2 3 at 0 5000 7000\n\
            type slab S20 thickness 200 material concrete\n\
            type column C40 section 400x400 material concrete\n\
            type duct SUP section 400x200 medium air\ntype pipe WW diameter 100 medium drain\n\
            shaft r within C/2 .. C/3+(1000,0) levels L00..L01 for air, drain\n\
            level L00 at 0 use low\nlevel L01 at 3000 use up\n\
            template up\n  slab S20 within A/1 .. C/3+(2000,0)\n\
            template low\n  slab S20 within A/1 .. C/3+(2000,0)\n  column C40 at {column}\n  \
            space office within A/1 .. C/2 as o\n  space corridor within A/2 .. C/3 as h\n  \
            space wc within C/2+(1000,0) .. C/3+(2000,0) as w\n  \
            duct SUP from shaft r through h to o under slab as s\n  \
            pipe WW from shaft r to w under slab as p\n"
        )
    };
    let branch = |column: &str| {
        let (p, g, _) = load(&text(column));
        let bodies = g.items[p.elements.iter().position(|e| e.name == "s").unwrap()]
            .solids
            .iter()
            .filter_map(|s| match &s.profile {
                Profile::Polygon { outer, .. } => Some(outer),
                _ => None,
            });
        // the leg south ends in the middle of the office, y 2.5
        let leg = bodies.filter(|o| o.iter().any(|q| (q.y - 2500.0).abs() < 1.0));
        let xs: Vec<f64> = leg.flatten().map(|q| q.x).collect();
        let lo = xs.iter().copied().fold(f64::MAX, f64::min);
        let hi = xs.iter().copied().fold(f64::MIN, f64::max);
        // the pipe leaves east, alone, in the middle of the shaft
        let (item, _) = of_run(&p, &g, "L00/pipe/p");
        let t = &item.tubes[0];
        assert!((t.from.y - 6000.0).abs() < 1e-6, "{t:?}");
        (lo + hi) / 2.0
    };
    // out of the way: the middle; on it: half a column, 50, half a duct aside
    assert!((branch("A/1") - 6000.0).abs() < 1.0);
    assert!((branch("B/2") - 5550.0).abs() < 1.0);
    // no matter how it stands beside the way
    assert!((branch("B/2+(300,0)") - 5850.0).abs() < 1.0);
}

/// Wall, runs and area in m2 (seen from the side) of every hole.
fn cut(p: &Project, g: &Geometry) -> Vec<(String, usize, f64)> {
    let one = |x: &bimowl_geom::passes::Pass| {
        let e = &p.elements[x.wall];
        let th = p.types.wall[e.type_name().unwrap()].thickness;
        let v: Mm = x.bodies.iter().map(bimowl_geom::Prism::volume).sum();
        let name = format!("{} {}", e.level, e.name);
        (name, x.runs.len(), (v / th / 1e3).round() / 1e3)
    };
    g.passes.iter().map(one).collect()
}

#[test]
fn holes_of_the_office_by_hand() {
    let (p, g, _) = load(include_str!("../../../examples/office/main.bimowl"));
    let mut all = cut(&p, &g);
    all.sort_by(|a, b| a.partial_cmp(b).unwrap());
    // supply 400x150, extract 300x150, tray 200x60
    let of = |name: &str| -> Vec<f64> {
        let on = all.iter().filter(|x| x.0 == name);
        on.map(|x| x.2).collect()
    };
    assert_eq!(of("L00 corridor-wall"), [0.045, 0.045, 0.06]);
    assert_eq!(of("L00 riser-wall"), [0.012, 0.045, 0.06]);
    // upstairs the two ducts leave the riser north, into the plant room, and go on to two rooms
    assert_eq!(all.len(), 7 + 4);
    let sum = holes(&p, &g);
    let sum: Vec<_> = sum
        .iter()
        .map(|h| (&*h.wall_type, h.bearing, h.count))
        .collect();
    assert_eq!(sum, [("P10", false, 10), ("P15", false, 1)]);
}

#[test]
fn holes_with_sleeves_doors_and_ends() {
    let base = "grid x A B at 0 8000\ngrid y 1 2 at 0 6000\n\
        type slab S20 thickness 200 material concrete\ntype wall W10 thickness 100 material gypsum\n\
        type door D90 size 900x2900\ntype duct A section 400x200 medium air\n\
        type duct B section 400x200 medium air sleeve 25\n\
        level L00 at 0 use low\nlevel L01 at 3200 use up\n\
        template up\n  slab S20 within A/1 .. B/2\n\
        template low\n  slab S20 within A/1 .. B/2\n  wall W10 from A/1+(4000,0) to A/2+(4000,0) as w\n";
    let cut = |more: &str| {
        let (p, g, _) = load(&format!("{base}{more}"));
        cut(&p, &g)
    };
    let hole = |n: usize, area: f64| vec![("L00 w".to_string(), n, area)];
    assert_eq!(
        cut("  duct A along 1 offset 2000 under slab\n"),
        hole(1, 0.08)
    );
    // 450 x 250
    let b = "  duct B along 1 offset 2000 under slab gap 50\n";
    assert_eq!(cut(b), hole(1, 0.113));
    // two side by side, 20 apart: the sleeves meet, 870 x 250
    let two = format!("{b}  duct B along 1 offset 2420 under slab gap 50 as second\n");
    assert_eq!(cut(&two), hole(2, 0.218));
    // it ends inside the wall, or at its face
    assert_eq!(
        cut("  duct A from A/1+(0,2000) to A/1+(4000,2000) under slab as d\n"),
        []
    );
    assert_eq!(
        cut("  duct A from A/1+(0,2000) to A/1+(3950,2000) under slab as d\n"),
        []
    );
    // along the wall, inside it
    assert_eq!(
        cut("  duct A from A/1+(4000,500) to A/1+(4000,5000) under slab as d\n"),
        []
    );
    // at 45 degrees: the duct is 566 wide there and 100 longer over the depth of the wall
    let askew = "  duct A from A/1+(2000,1000) to A/1+(6000,5000) under slab as d\n";
    assert_eq!(cut(askew), hole(1, 0.133));
    // a duct hangs 50 below its slab, 2750 to 2950; a door to 2900 leaves 400 x 50
    let door = "  door D90 in w at 1600 as gate\n  duct A along 1 offset 2000 under slab\n";
    assert_eq!(cut(door), hole(1, 0.02));
}

/// Two offices of 24 and 36 m2 on one duct: 10 m2 for each person and 36 m3/h for each.
#[test]
fn loads_of_shafts_and_runs_by_hand() {
    let src = r#"building "Air"
grid x A B C at 0 4000 10000
grid y 1 2 3 at 0 6000 8000
type slab S20 thickness 200 material concrete
type duct SUP section 200x100 medium air
type duct EXH diameter 200 medium air
type desk-type
people 10 m2 for office
demand office air 36 per person
demand office air 1 per m2
demand office power 25 per m2
demand office socket 0.25 per m2
rule duct speed max 3
rule duct speed max 9 for EXH
region riser within A/2+(-500,0) .. A/3
region own within A/1 .. B/2
shaft riser within riser levels L00..L01 for air, power
levels L00..L01 from 0 step 3000 use typical
template typical
  slab S20 within A/1 .. C/3
override L00
  space office within A/1 .. B/2 as west
  space office within B/1 .. C/2 as east
  duct SUP along 1 from A to C offset 3000 under slab as sup
  duct EXH along 1 from A to B offset 4000 under slab as exh
"#
    .replace("type desk-type\n", "");
    let (p, g, o) = load(&src);
    let rooms = rooms(&p, &g);
    let t = takes(&p, &g);
    let of = |name: &str, medium: &str| {
        let is = |t: &&Take| p.elements[t.room].name == name && t.of == medium;
        t.iter().find(is).map_or(-1.0, |t| t.amount)
    };
    // 2.4 persons and 24 m2; 3.6 persons and 36 m2
    assert!((of("west", "air") - 110.4).abs() < 1e-6);
    assert!((of("east", "air") - 165.6).abs() < 1e-6);
    assert!((of("east", "power") - 900.0).abs() < 1e-6);
    assert_eq!(of("east", "socket"), 9.0);
    // a demand is a need, of what has a shaft
    let needs: Vec<&str> = rooms[0].links.iter().map(|l| l.medium.as_str()).collect();
    assert_eq!(needs, ["air", "power"]);
    let c = carried(&p, &rooms, &t);
    assert_eq!(c.len(), 2);
    assert!((c[0].2[0].1 - 276.0).abs() < 1e-6, "{c:?}");
    // 276 / 3600 / 0.02 m2; 110.4 / 3600 / (pi 0.1^2)
    let f = flows(&p, &g, &t);
    assert!((f[0].speed.unwrap() - 3.8333).abs() < 1e-3, "{f:?}");
    assert!((f[1].speed.unwrap() - 0.9762).abs() < 1e-3, "{f:?}");
    assert_eq!((f[0].max, f[1].max), (Some(3.0), Some(9.0)));
    let d = flow_warnings(&p, &f, &o);
    assert_eq!(d.len(), 1);
    assert_eq!(
        (d[0].code, d[0].message.as_str()),
        (
            "W0552",
            "air goes at 3.8 m/s in L00/duct/sup (duct SUP, max 3): 276 m3/h"
        )
    );
}

/// Of 120 m3/h brought a quarter of the heat is left; 80 more go out through a fan: 30 + 80 m3/h.
#[test]
fn a_unit_gets_heat_back() {
    let src = |wc: u32, unit: &str| {
        format!(
            r#"building "Unit"
grid x A B C D at 0 4000 10000 14000
grid y 1 2 at 0 6000
type piece AHU shape air-unit size 1200x600 height 1500 {unit}
demand office air 2 per m2
demand wc air {wc} per room
region riser within A/2+(-500,0) .. A/2+(0,500)
shaft riser within riser levels L00..L01 for air
levels L00..L01 from 0 step 3000
override L00
  space office within A/1 .. C/2 as office
  space wc within C/1 .. D/2 as wc
  furnish wc: AHU on east as unit
"#
        )
    };
    let of = |wc: u32, unit: &str| {
        let (p, g, o) = load(&src(wc, unit));
        let f = fresh(&p, &g, &rooms(&p, &g), &takes(&p, &g)).unwrap();
        let w = fresh_warnings(&p, &f, &o);
        (f, w)
    };
    let (f, w) = of(50, "air 120 recovers 75 percent");
    assert!(
        (f.watts(0.0, 20.0) - 30.0 * 0.34 * 20.0).abs() < 1e-6,
        "{f:?}"
    );
    assert!(w.is_empty(), "{w:?}");
    let (f, _) = of(200, "recovers 75");
    assert!(
        (f.watts(0.0, 20.0) - 110.0 * 0.34 * 20.0).abs() < 1e-6,
        "{f:?}"
    );
    let (f, w) = of(50, "air 100");
    assert!(
        (f.watts(0.0, 20.0) - 120.0 * 0.34 * 20.0).abs() < 1e-6,
        "{f:?}"
    );
    assert_eq!(w[0].code, "W0624");
    assert_eq!(
        w[0].hint.as_deref(),
        Some("`air 150` on its type, or one more")
    );
}

/// Two rooms of 24 and 36 m2 with 2 m3/h each m2, a wc with 50; 1 m3 takes 0.34 Wh a degree.
#[test]
fn what_air_from_outside_takes() {
    let src = |wc: u32, shaft: &str| {
        format!(
            r#"building "Fresh"
grid x A B C D at 0 4000 10000 12000
grid y 1 2 at 0 6000
type slab S20 thickness 200 material concrete
type duct SUP section 200x100 medium air
demand office air 2 per m2
demand wc air {wc} per room
region riser within A/2+(-500,0) .. A/2+(0,500)
{shaft}
levels L00..L01 from 0 step 3000
override L00
  slab S20 within A/1 .. D/2
  space office within A/1 .. B/2 as west
  space office within B/1 .. C/2 as east
  space wc within C/1 .. D/2 as wc
"#
        )
    };
    let of = |src: &str| {
        let (p, g, _) = load(src);
        fresh(&p, &g, &rooms(&p, &g), &takes(&p, &g))
    };
    let riser = "shaft riser within riser levels L00..L01 for air";
    let f = of(&src(50, riser)).unwrap();
    assert!((f.outside() - 120.0).abs() < 1e-6, "{f:?}");
    assert!((f.watts(-10.0, 20.0) - 120.0 * 0.34 * 30.0).abs() < 1e-6);
    assert!((f.share(|r| r == f.rooms[0].0) - 0.4).abs() < 1e-9);
    // more goes out than is brought: it comes from outside too
    assert!((of(&src(200, riser)).unwrap().outside() - 200.0).abs() < 1e-6);
    // nothing brings any: the windows do
    assert_eq!(of(&src(50, "")), None);
    // one duct into one room
    let duct = src(50, "") + "  duct SUP along 1 from A to B offset 3000 under slab as sup\n";
    let f = of(&duct).unwrap();
    assert!((f.outside() - 48.0).abs() < 1e-6, "{f:?}");
}
