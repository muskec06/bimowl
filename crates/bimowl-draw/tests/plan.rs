// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Plan cuts of the examples: a golden dump of the house ground floor, primitive counts of a
//! tower floor, and every wall crossing the cut drawn exactly once. `BLESS=1` regenerates.

use bimowl_core::model::{Kind, Look, Project};
use bimowl_core::resolve::{FsLoader, MemLoader, load_sources};
use bimowl_draw::section::{elevation, section};
use bimowl_draw::{CUT, Shape, dump, plan};
use std::collections::BTreeSet;

fn root() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
}

fn load(ex: &str) -> (Project, bimowl_geom::Geometry) {
    let p = load_sources(&format!("{}/examples/{ex}/main.bimowl", root()), &FsLoader)
        .project
        .expect("example resolves");
    let g = bimowl_geom::build(&p);
    (p, g)
}

fn golden(name: &str, got: &str) {
    let path = format!("{}/tests/golden/draw/{name}", root());
    if std::env::var_os("BLESS").is_some() {
        std::fs::write(&path, got).unwrap();
    }
    assert_eq!(
        std::fs::read_to_string(&path).unwrap_or_default(),
        got,
        "BLESS=1 to update tests/golden/draw/{name}"
    );
}

#[test]
fn house_ground_floor() {
    let (p, g) = load("house");
    let d = plan(&p, &g, "L00", CUT).unwrap();
    golden("house-L00.txt", &dump(&d));
    assert!(plan(&p, &g, "L99", CUT).is_none());
}

#[test]
fn tower_floor_counts() {
    let (p, g) = load("tower-30");
    let d = plan(&p, &g, "L05", CUT).unwrap();
    let counts: Vec<String> = d.counts().iter().map(|(l, n)| format!("{l} {n}")).collect();
    golden("tower-L05.counts", &(counts.join("\n") + "\n"));
}

#[test]
fn every_cut_wall_once() {
    for ex in ["house", "podium-tower", "residential-6", "tower-30"] {
        let (p, g) = load(ex);
        for lv in &p.levels {
            let z = lv.elevation + CUT;
            let want: BTreeSet<String> = g
                .items
                .iter()
                .enumerate()
                .filter(|(i, it)| {
                    it.kind == Kind::Wall
                        && p.elements[*i].level == lv.name
                        && it.solids.iter().any(|s| s.z0 <= z && s.z1 > z)
                })
                .map(|(_, it)| it.id.to_string())
                .collect();
            let d = plan(&p, &g, &lv.name, CUT).unwrap();
            let hatched: Vec<&String> = d
                .prims
                .iter()
                .filter(|pr| pr.layer == "A-WALL-HATCH")
                .filter_map(|pr| pr.id.as_ref())
                .collect();
            let got: BTreeSet<String> = hatched.iter().map(|s| s.to_string()).collect();
            assert_eq!(got, want, "{ex} {}", lv.name);
            // every hatch is a closed region with an outline line on each free edge
            assert!(d.prims.iter().all(|pr| match &pr.shape {
                Shape::Hatch(v, _) => v.len() >= 3,
                _ => true,
            }));
        }
    }
}

/// Rows of horizontal dimensions keyed by the paper offset line (y of the dim line).
fn rows(d: &bimowl_draw::Drawing) -> std::collections::BTreeMap<i64, Vec<f64>> {
    let mut r = std::collections::BTreeMap::<i64, Vec<f64>>::new();
    for p in d.prims.iter().filter(|p| p.layer == "A-DIMS") {
        if let Shape::Dim(a, b, off, _) = &p.shape
            && (a.y - b.y).abs() < 1e-6
        {
            r.entry((a.y + off).round() as i64)
                .or_default()
                .push((b.x - a.x).abs());
        }
    }
    r
}

#[test]
fn house_dimensions_match_grid_and_quantities() {
    let (p, g) = load("house");
    let d = plan(&p, &g, "L00", CUT).unwrap();
    let r = rows(&d);
    // lowest three rows: overall, grid, south facade (row keys are the dim line y)
    let keys: Vec<i64> = r.keys().copied().collect();
    assert!(keys.len() >= 4, "{keys:?}");
    let overall = &r[&keys[0]];
    let grid = &r[&keys[1]];
    let facade = &r[&keys[2]];
    let axes: Vec<f64> = p.grid.x.iter().map(|a| a.position).collect();
    let spacing: Vec<f64> = axes.windows(2).map(|w| w[1] - w[0]).collect();
    assert_eq!(grid, &spacing);
    assert_eq!(overall, &vec![axes[axes.len() - 1] - axes[0]]);
    let q = bimowl_qto::takeoff(&p, &g);
    let wall = q
        .rows
        .iter()
        .find(|row| row.id.to_string() == "L00/wall/1.A-C")
        .expect("south wall");
    let length = wall.get(bimowl_qto::Measure::Length).unwrap() * 1000.0; // qto is in m
    let sum: f64 = facade.iter().sum();
    assert!(
        (sum - length).abs() < 1.0,
        "facade chain {sum} vs wall {length}"
    );
    // the facade chain stops at the jambs of the entrance door and of the window
    assert!(
        facade.contains(&1000.0) && facade.contains(&1200.0),
        "{facade:?}"
    );
    let text = dump(&d);
    assert!(text.contains("text") && text.contains("L00 +0.000"));
    assert!(text.contains(" D100") && text.contains(" F12"));
}

#[test]
fn house_section_golden() {
    let (p, g) = load("house");
    let d = bimowl_draw::section::section(&p, &g, "S1").expect("house declares S1");
    golden("house-S1.txt", &dump(&d));
    assert!(bimowl_draw::section::section(&p, &g, "S9").is_none());
    // the cut slabs: three levels, each one hatched piece or more
    let slabs: BTreeSet<&str> = d
        .prims
        .iter()
        .filter(|p| p.layer == "S-SLAB-HATCH")
        .filter_map(|p| p.id.as_deref())
        .collect();
    assert_eq!(slabs.len(), 3, "{slabs:?}");
}

#[test]
fn tower_section_has_every_level() {
    let (p, g) = load("tower-30");
    let d = bimowl_draw::section::section(&p, &g, "S1").expect("tower declares S1");
    let lines = d
        .prims
        .iter()
        .filter(|p| p.layer == "A-LEVEL" && matches!(p.shape, Shape::Line(..)))
        .count();
    assert_eq!(lines, 32);
    assert_eq!(lines, p.levels.len());
    // walls of the west core are cut on every floor
    let cut_walls = d
        .prims
        .iter()
        .filter(|p| p.layer == "A-WALL-HATCH")
        .filter_map(|p| p.id.as_deref())
        .filter(|id| id.contains("/wall/core-w"))
        .count();
    assert!(cut_walls >= 30, "{cut_walls}");
}

#[test]
fn house_north_elevation_golden() {
    let (p, g) = load("house");
    let d = bimowl_draw::section::elevation(&p, &g, bimowl_core::model::Look::North).unwrap();
    golden("house-north.txt", &dump(&d));
    // windows of the north wall on both storeys, nothing from the south side
    let ids: BTreeSet<&str> = d.prims.iter().filter_map(|p| p.id.as_deref()).collect();
    assert!(ids.contains("L00/window/3.A-B") && ids.contains("L01/window/3.B-C"));
    assert!(!ids.iter().any(|i| i.contains("window/1.")), "{ids:?}");
}

#[test]
fn tower_elevation_shows_every_level_and_the_curtain_wall() {
    let (p, g) = load("tower-30");
    let d = bimowl_draw::section::elevation(&p, &g, bimowl_core::model::Look::South).unwrap();
    let lines = d
        .prims
        .iter()
        .filter(|p| p.layer == "A-LEVEL" && matches!(p.shape, Shape::Line(..)))
        .count();
    assert_eq!(lines, 32);
    // 7 bays of 6 panels, each glass and spandrel; the first and the last of a bay go behind a column, which
    // leaves three lines of each
    let on =
        |p: &&bimowl_draw::Prim| p.layer == "A-GLAZ" && p.id.as_deref() == Some("L05/wall/1.A-H");
    let (whole, parts): (Vec<_>, Vec<_>) =
        (d.prims.iter().filter(on)).partition(|p| matches!(p.shape, Shape::Polygon(_)));
    assert_eq!((whole.len(), parts.len()), (7 * 4 * 2, 7 * 2 * 2 * 3));
}

/// Behind a gable and a roof nobody sees the rooms: from the east the wall between the attic rooms, its door
/// and the stair would show through, from the south the walls that go up under the slope (D-219).
#[test]
fn nothing_shows_through_a_roof() {
    let (p, g) = load("../tests/fixtures/dormers");
    use bimowl_core::model::Look;
    for look in [Look::South, Look::North, Look::East, Look::West] {
        let d = bimowl_draw::section::elevation(&p, &g, look).unwrap();
        let ids: BTreeSet<&str> = d.prims.iter().filter_map(|p| p.id.as_deref()).collect();
        for id in ["L01/door/bath", "L00/wall/B.1-3"] {
            assert!(!ids.contains(id), "{id} from {look:?}");
        }
        // its foot begins where the slab does, all else of it is behind the roof
        for x in (d.prims.iter()).filter(|p| p.id.as_deref() == Some("L01/wall/split")) {
            let foot = matches!(&x.shape, Shape::Line(a, b) if a.y == 3000.0 && b.y == 3000.0);
            assert!(foot, "{look:?}: {:?}", x.shape);
        }
    }
    // the eaves cross the walls below them: their lines end there
    let d = bimowl_draw::section::elevation(&p, &g, Look::South).unwrap();
    let knee = d
        .prims
        .iter()
        .filter(|p| p.id.as_deref() == Some("L01/wall/knee.1"));
    let top = knee.flat_map(|p| match &p.shape {
        Shape::Line(a, b) => vec![a.y, b.y],
        Shape::Polygon(r) => r.iter().map(|q| q.y).collect(),
        _ => Vec::new(),
    });
    // 4000 at the axis, 80 % down over 500 of eaves
    assert_eq!(top.fold(0.0, f64::max).round(), 3600.0);
}

/// In rooms at an angle and among furniture a label may lie on a line, never on another text.
#[test]
fn no_text_lies_on_another() {
    let mut all = Vec::new();
    for ex in [
        "bend",
        "villa",
        "timber-house",
        "office",
        "../tests/fixtures/guggenheim",
        "../tests/fixtures/savoye",
    ] {
        let (p, g) = load(ex);
        for d in p.levels.iter().filter_map(|l| plan(&p, &g, &l.name, CUT)) {
            let hits = bimowl_draw::labels::collisions(&d);
            let texts = hits.into_iter().filter(|c| !c.contains(" on a "));
            all.extend(texts.map(|c| format!("{}: {c}", d.title)));
        }
    }
    assert!(all.is_empty(), "{}", all.join("\n"));
}

/// Texts that lie on another text, a wall, a column, a door, a window or a stair.
#[test]
fn labels_do_not_collide() {
    for ex in [
        "house",
        "residential-6",
        "podium-tower",
        "round-tower",
        "school",
        "courtyard",
        "tower-30",
        "../tests/fixtures/ramp",
        "../tests/fixtures/round",
        "../tests/fixtures/slope",
        "../tests/fixtures/hall",
    ] {
        let (p, g) = load(ex);
        let mut all = Vec::new();
        for lv in &p.levels {
            let d = plan(&p, &g, &lv.name, CUT).unwrap();
            for c in bimowl_draw::labels::collisions(&d) {
                all.push(format!("{}: {c}", lv.name));
            }
        }
        assert!(all.is_empty(), "{ex}: {} of\n{}", all.len(), all.join("\n"));
    }
}

#[test]
fn a_ramp_leans_in_section_and_says_its_slope_in_plan() {
    let (p, g) = load("../tests/fixtures/ramp");
    let on = |d: &bimowl_draw::Drawing, layer: &str| {
        let mine =
            |x: &&bimowl_draw::Prim| x.layer == layer && x.id.as_deref() == Some("B1/ramp/car");
        let v: Vec<Shape> = d
            .prims
            .iter()
            .filter(mine)
            .map(|x| x.shape.clone())
            .collect();
        v
    };
    let cut = section(&p, &g, "S").unwrap();
    let [Shape::Polygon(q)] = &on(&cut, "S-SLAB")[..] else {
        panic!("one outline");
    };
    let q: Vec<(i64, i64)> = q.iter().map(|q| (q.x as i64, q.y as i64)).collect();
    assert_eq!(q, [(8000, -200), (32000, -3400), (32000, -3200), (8000, 0)]);
    let pl = plan(&p, &g, "B1", CUT).unwrap();
    let says = |s: &Shape| matches!(s, Shape::Text(_, _, t) if t == "UP 13.3%");
    assert!(on(&pl, "A-STAIR").iter().any(says));
    // from the side the wall of the cellar is before it
    let side = elevation(&p, &g, Look::South).unwrap();
    assert!(on(&side, "A-WALL-PRJ").is_empty());
}

#[test]
fn a_set_back_floor_keeps_the_scale_of_the_floors_below() {
    let (p, g) = load("podium-tower");
    let n = |l: &str| bimowl_draw::svg::scale(&plan(&p, &g, l, CUT).unwrap());
    assert_eq!([n("B1"), n("L00"), n("L02"), n("L11")], [250.0; 4]);
}

/// Layers one by one from the outside, and ceilings between the walls with the stairwell open.
#[test]
fn office_shows_layers_and_ceilings() {
    let (p, g) = load("office");
    let on = |d: &bimowl_draw::Drawing, layer: &str, id: &str| -> Vec<Shape> {
        let of = d.prims.iter().filter(|x| x.layer == layer);
        let of = of.filter(|x| x.id.as_deref() == Some(id));
        of.map(|x| x.shape.clone()).collect()
    };
    let d = plan(&p, &g, "L00", CUT).unwrap();
    // the west and the east wall: the outside is on opposite sides
    for (id, outward) in [("L00/wall/A.1-3", -1.0), ("L00/wall/D.1-3", 1.0)] {
        let mut wool = Vec::new();
        let mut core = Vec::new();
        for s in on(&d, "A-WALL-HATCH", id) {
            let Shape::Hatch(ring, m) = s else { continue };
            let x = ring.iter().map(|q| q.x).sum::<f64>() / ring.len() as f64;
            match m.as_str() {
                "wool" => wool.push(x),
                "masonry" => core.push(x),
                _ => {}
            }
        }
        assert!(!wool.is_empty() && !core.is_empty(), "{id}");
        assert!((wool[0] - core[0]) * outward > 0.0, "{id}: wool outside");
        assert!(!on(&d, "A-WALL-LAYR", id).is_empty(), "{id}");
    }
    let s = section(&p, &g, "S1").unwrap();
    let ceilings = s.prims.iter().filter(|x| x.layer == "A-CLNG");
    let mut n = 0;
    for c in ceilings {
        let Shape::Polygon(r) = &c.shape else {
            continue;
        };
        let (lo, hi) = r
            .iter()
            .fold((f64::MAX, f64::MIN), |(a, b), q| (a.min(q.y), b.max(q.y)));
        assert!((hi - lo - 12.5).abs() < 1e-6);
        n += 1;
    }
    assert!(n >= 2, "{n} ceilings cut");
}

#[test]
fn shafts_are_named_on_every_level_and_crossed_without_a_stair() {
    let (p, g) = load("residential-6");
    for l in ["L00", "L03", "RF"] {
        let d = plan(&p, &g, l, CUT).unwrap();
        let named = d
            .prims
            .iter()
            .any(|x| matches!(&x.shape, Shape::Text(_, _, t) if t == "stairwell"));
        assert!(named, "{l}");
        assert!(count(&d, "A-STAIR") > 0, "{l}");
        // the stairwell and a riser for pipes
        for (shaft, lines) in [(0, 0), (2, 2)] {
            let ring = p.shafts[shaft].outline(&p);
            let cross = |x: &bimowl_draw::Prim| {
                matches!(&x.shape, Shape::Line(a, b)
                    if ring.iter().any(|q| near(q, a)) && ring.iter().any(|q| near(q, b)))
            };
            let found = d.prims.iter().filter(|x| cross(x)).count();
            assert_eq!(found, lines, "{l} {shaft}");
        }
    }
}

fn near(a: &bimowl_core::model::Point2, b: &bimowl_core::model::Point2) -> bool {
    (a.x - b.x).abs() < 1.0 && (a.y - b.y).abs() < 1.0
}

#[test]
fn a_section_cuts_and_names_runs() {
    let text = include_str!("../../../examples/office/main.bimowl");
    let more = "section S9 along C offset -1500 from 1 to 3 look west\n";
    let files = MemLoader([("t.bimowl".to_string(), format!("{text}{more}"))].into());
    let loaded = load_sources("t.bimowl", &files);
    let p = loaded.project.expect("the office resolves");
    let d = section(&p, &bimowl_geom::build(&p), "S9").unwrap();
    let on = |l: &str| d.prims.iter().filter(|x| x.layer == l).collect::<Vec<_>>();
    // supply and extract, the tray: outline and name each
    assert_eq!((on("M-DUCT").len(), on("E-TRAY").len()), (4, 2));
    let names: Vec<&str> = d
        .prims
        .iter()
        .filter_map(|x| match &x.shape {
            Shape::Text(_, _, t) if x.layer == "M-DUCT" => Some(t.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(names, ["SUP", "EXT"]);
}

#[test]
fn services_lie_over_a_grey_plan() {
    let (p, g) = load("office");
    let d = bimowl_draw::services(&p, &g, "L00").unwrap();
    let text = dump(&d);
    for want in [
        "M-DUCT text",
        " SUP 400x150 +2930 [L00/duct/supply]",
        " EXT 300x150 +2760 [L00/duct/extract]",
        " T20 200x60 +2782 [L00/tray/power]",
        "A-BGND line",
    ] {
        assert!(text.contains(want), "{want} missing in\n{text}");
    }
    let known = ["A-BGND", "S-GRID", "M-DUCT", "E-TRAY", "A-ANNO", "A-DIMS"];
    assert!(d.prims.iter().all(|x| known.contains(&x.layer)));
    assert!(!d.prims.iter().any(|x| matches!(x.shape, Shape::Hatch(..))));
    // the duct meets itself at its branches without seams: no line of it twice, none inside
    let inside = "M-DUCT line";
    let mut lines: Vec<&str> = text.lines().filter(|l| l.starts_with(inside)).collect();
    let n = lines.len();
    lines.sort_unstable();
    lines.dedup();
    assert_eq!(lines.len(), n);
    assert_eq!(bimowl_draw::labels::collisions(&d), Vec::<String>::new());
    // the plan itself does not show them, and a level without any has no such drawing
    assert!(!dump(&plan(&p, &g, "L00", CUT).unwrap()).contains("M-DUCT"));
    assert!(bimowl_draw::services(&p, &g, "RF").is_none());
}

/// Two bays of 6 m each way along the wing, and its length: all at its angle, nothing else there.
#[test]
fn a_wing_has_dimensions_of_its_own() {
    let at = format!("{}/tests/fixtures/wing/main.bimowl", root());
    let p = load_sources(&at, &FsLoader).project.unwrap();
    let d = plan(&p, &bimowl_geom::build(&p), "L00", CUT).unwrap();
    let mut far: Vec<i64> = (d.prims.iter())
        .filter_map(|x| match &x.shape {
            Shape::Dim(a, b, ..) => Some((b.x - a.x, b.y - a.y)),
            _ => None,
        })
        .filter(|(x, y)| x.abs() > 1.0 && y.abs() > 1.0)
        .map(|(x, y)| (x * x + y * y).sqrt().round() as i64)
        .collect();
    far.sort_unstable();
    assert_eq!(far, [6000, 6000, 6000, 6000, 12000]);
}

/// The car of a lift is crossed on every level it serves, with sliding doors that draw no arcs, and the
/// hole of its shaft has no cross of its own.
#[test]
fn a_lift_is_drawn_on_every_level() {
    let (p, g) = load("residential-6");
    for level in ["L00", "L03", "L05"] {
        let d = plan(&p, &g, level, CUT).unwrap();
        let on = |layer: &str| d.prims.iter().filter(|p| p.layer == layer).count();
        assert_eq!(on("A-LIFT"), 3, "{level}: the car and its cross");
        let door = format!("{level}/door/lift");
        let leaves = d.prims.iter().filter(|p| p.id.as_deref() == Some(&door));
        let leaves: Vec<_> = leaves.filter(|p| p.layer == "A-DOOR").collect();
        assert_eq!(leaves.len(), 2, "{level}");
        assert!(leaves.iter().all(|p| matches!(p.shape, Shape::Polygon(_))));
    }
    let roof = plan(&p, &g, "RF", CUT).unwrap();
    assert!(roof.prims.iter().all(|p| p.layer != "A-LIFT"));
}

fn count(d: &bimowl_draw::Drawing, layer: &str) -> usize {
    d.prims.iter().filter(|x| x.layer == layer).count()
}

#[test]
fn the_garden_is_on_the_ground_floor_only() {
    let (p, g) = load("villa");
    let ground = plan(&p, &g, "L00", CUT).unwrap();
    for layer in ["C-PROP", "C-ROAD", "L-PVMT", "L-POOL", "L-TREE", "A-OVHD"] {
        assert!(count(&ground, layer) > 0, "{layer}");
    }
    let upper = plan(&p, &g, "L01", CUT).unwrap();
    for layer in ["C-PROP", "C-ROAD", "L-PVMT", "L-POOL", "L-TREE", "A-OVHD"] {
        assert_eq!(count(&upper, layer), 0, "{layer}");
    }
    // the stair from below comes up in the well, without a cross over it
    let down = |d: &bimowl_draw::Drawing| {
        let text = |x: &bimowl_draw::Prim| matches!(&x.shape, Shape::Text(_, _, t) if t == "DN");
        d.prims.iter().any(text)
    };
    assert!(down(&upper) && !down(&ground));
    assert!(count(&upper, "A-STAIR") > 10);
}

#[test]
fn a_balcony_over_one_of_the_same_size_is_drawn_once() {
    let (p, g) = load("bend");
    let d = plan(&p, &g, "L00", CUT).unwrap();
    assert_eq!(count(&d, "A-OVHD"), 0);
}

#[test]
fn site_plan_measures_the_plot() {
    let (p, g) = load("villa");
    let d = bimowl_draw::site(&p, &g, &Default::default()).unwrap();
    let texts: Vec<&str> = d
        .prims
        .iter()
        .filter_map(|x| match &x.shape {
            Shape::Text(_, _, t) => Some(t.as_str()),
            _ => None,
        })
        .collect();
    for t in [
        "street 7.0 m",
        "pool 10.0 x 4.0 m, 1.4 m deep",
        "plot 991.8 m2",
        "N",
    ] {
        assert!(texts.contains(&t), "{t} in {texts:?}");
    }
    // the table; what is allowed only with limits
    assert!(texts.contains(&"160.8 m2, 16.2 %") && !texts.contains(&"allowed"));
    assert_eq!(count(&d, "C-SETB"), 0);
    let less = bimowl_draw::Allowed {
        back: [Some(5000.0), None, Some(3000.0), None],
        coverage: Some(20.0),
        ratio: None,
    };
    let limited = bimowl_draw::site(&p, &g, &less).unwrap();
    assert_eq!(count(&limited, "C-SETB"), 2);
    for t in ["allowed", "max 20 %", "min 5 m", "min 3 m"] {
        let is = |x: &bimowl_draw::Prim| matches!(&x.shape, Shape::Text(_, _, s) if s == t);
        assert!(limited.prims.iter().any(is), "{t}");
    }
    let mut dims: Vec<i64> = Vec::new();
    for x in &d.prims {
        if let Shape::Dim(a, b, ..) = &x.shape {
            dims.push(((b.x - a.x).abs() + (b.y - a.y).abs()).round() as i64);
        }
    }
    // each chain adds up to the side of the plot
    assert!(dims.contains(&29000) && dims.contains(&34200), "{dims:?}");
    let sum = dims.iter().sum::<i64>();
    assert!((sum - 2 * (29000 + 34200)).abs() < 5, "{dims:?}");
    let (p, g) = load("office");
    assert_eq!(
        bimowl_draw::site(&p, &g, &Default::default()).is_none(),
        p.site.ground.is_none()
    );
}

/// A section through a pool with a depth goes out to it, into the ground; without one it ends at the building.
#[test]
fn a_section_goes_out_to_a_pool_with_a_depth() {
    let text = |depth: &str| {
        format!(
            "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\nsite ground 9000 at -200\n\
             site pool south gap 3000 size 3000x2000 {depth}\ntype slab S thickness 200 material concrete\n\
             template t\n  slab S within A/1 .. B/2\nsection S along A offset 3000 from 1 to 2 look west\n"
        )
    };
    let cut = |depth: &str| {
        let files = bimowl_core::resolve::MemLoader([("m.bimowl".to_string(), text(depth))].into());
        let p = bimowl_core::resolve::load("m.bimowl", &files).0.unwrap();
        let g = bimowl_geom::build(&p);
        let d = section(&p, &g, "S").unwrap();
        let (mut lo, mut n) = (f64::MAX, 0);
        for x in &d.prims {
            if let (Shape::Polygon(v), "L-POOL" | "S-SLAB") = (&x.shape, x.layer) {
                n += 1;
                lo = v.iter().map(|q| q.y).fold(lo, f64::min);
            }
        }
        (lo, n)
    };
    assert_eq!(cut(""), (-200.0, 1));
    // the floor slab, the water, two walls and a floor 80 + 1400 + 200 under the ground
    assert_eq!(cut("depth 1400"), (-1880.0, 5));
}

/// A cellar in the ground on one side: what the ground hides is not in an elevation, and a section cuts it.
#[test]
fn a_house_on_a_slope() {
    let path = format!("{}/tests/fixtures/slope/main.bimowl", root());
    let p = load_sources(&path, &FsLoader).project.unwrap();
    let g = bimowl_geom::build(&p);
    let views = [
        section(&p, &g, "S1"),
        elevation(&p, &g, Look::North),
        elevation(&p, &g, Look::East),
    ];
    let all: Vec<String> = views.iter().map(|d| dump(d.as_ref().unwrap())).collect();
    golden("slope.txt", &all.join("\n"));
    // the garden goes with both floors one steps out of
    let roads = |l: &str| {
        let d = plan(&p, &g, l, CUT).unwrap();
        let of = |layer: &str| d.prims.iter().filter(|x| x.layer == layer).count();
        (of("L-PVMT") > 0, of("C-ROAD"))
    };
    let (low, high) = (roads("B1"), roads("L00"));
    assert!(
        low.0 && high.0 && low.1 > 0 && !roads("RF").0,
        "{low:?} {high:?}"
    );
}

/// Corners of the walls and guards of terraces on a plan of the house on a slope: south and north of it.
fn terraces(
    d: &bimowl_draw::Drawing,
) -> (
    Vec<bimowl_core::model::Point2>,
    Vec<bimowl_core::model::Point2>,
) {
    let walls = d.prims.iter().filter(|x| x.layer == "L-WALL");
    let ends = walls.flat_map(|x| match &x.shape {
        Shape::Line(a, b) => vec![*a, *b],
        Shape::Polygon(v) => v.clone(),
        _ => Vec::new(),
    });
    let ends: Vec<bimowl_core::model::Point2> = ends.collect();
    let of = |f: fn(&bimowl_core::model::Point2) -> bool| ends.iter().copied().filter(f).collect();
    (of(|q| q.y < -200.0), of(|q| q.y > 8200.0))
}

#[test]
fn a_terrace_is_on_the_plan_of_its_storey_and_sizes_go_round_it() {
    let (p, g) = load("../tests/fixtures/slope");
    // the one in the south is level with the cellar, the one in the north with the ground floor
    for (l, south, north) in [
        ("B1", true, false),
        ("L00", false, true),
        ("RF", false, false),
    ] {
        let d = plan(&p, &g, l, CUT).unwrap();
        let (s, n) = terraces(&d);
        assert_eq!((!s.is_empty(), !n.is_empty()), (south, north), "{l}");
        if south {
            let low = s.iter().map(|q| q.y).fold(0.0, f64::min);
            let rows = d.prims.iter().filter_map(|x| match &x.shape {
                Shape::Dim(a, b, off, _) if (a.y - b.y).abs() < 1.0 && a.y < 0.0 => {
                    Some((a.y, a.y + if b.x > a.x { *off } else { -*off }))
                }
                _ => None,
            });
            let rows: Vec<_> = rows.collect();
            // neither a row nor the lines to it cross the terrace
            assert!(
                rows.len() > 5 && rows.iter().all(|r| r.0 <= low && r.1 < low),
                "{low} {rows:?}"
            );
        }
    }
}

#[test]
fn a_guard_beside_steps_is_one_rail() {
    let (p, g) = load("../tests/fixtures/slope");
    let (south, _) = terraces(&plan(&p, &g, "B1", CUT).unwrap());
    // beyond the terrace there is one rail beside the steps, not a piece for each tread
    let edge = 9750.0;
    let n = south.iter().filter(|q| q.x > edge + 1.0).count();
    assert_eq!(n, 2);
}

#[test]
fn a_trimmed_garden_ends_at_the_border_and_the_title_block() {
    let (p, g) = load("villa");
    let d = plan(&p, &g, "L00", CUT).unwrap();
    let t = bimowl_draw::trimmed(&d);
    let at = bimowl_draw::svg::from_sheet(&d);
    let (w, h) = d.paper.size;
    let (a, b) = (at((0.0, h)), at((w, 0.0)));
    let outside = |d: &bimowl_draw::Drawing| {
        let garden = d
            .prims
            .iter()
            .filter(|x| x.layer.starts_with("C-") || x.layer.starts_with("L-"));
        let points = garden.flat_map(|x| match &x.shape {
            Shape::Line(p, q) => vec![*p, *q],
            Shape::Polygon(v) => v.clone(),
            _ => Vec::new(),
        });
        points
            .filter(|q| q.x < a.x || q.x > b.x || q.y < a.y || q.y > b.y)
            .count()
    };
    assert!(outside(&d) > 0);
    assert_eq!(outside(&t), 0);
    // nothing but the garden is cut
    let rest = |d: &bimowl_draw::Drawing| {
        ["A-", "S-"].map(|k| {
            d.prims
                .iter()
                .filter(|x| x.layer.starts_with(k) && x.layer != "A-OVHD")
                .count()
        })
    };
    assert_eq!(rest(&d), rest(&t));
}

/// One looks down on the guards of the flight in the well; a size between two axes is written once; the
/// tag of a window stands beside the table before it; near axes have their bubbles apart.
#[test]
fn what_the_live_runs_found() {
    let (p, g) = load("house");
    let up = plan(&p, &g, "L01", CUT).unwrap();
    let below = |pr: &&bimowl_draw::Prim| {
        pr.layer == "A-HRAL" && pr.id.as_deref().is_some_and(|i| i.starts_with("L00/"))
    };
    // two flights with two sides, and three round the landing
    assert_eq!(up.prims.iter().filter(below).count(), 7);
    let source = "building \"Near\"
grid x A B at 0 6000
grid y 1 2 3 at 0 300 6000
level L0 at 0 use t
level L1 at 3000
type wall W20 thickness 200 material concrete
type column C30 section 300x300 material concrete
type window F15 size 1500x1500
type piece TABLE shape table size 1600x800 height 750
template t
  wall W20 loop A/1 .. B/3 as f
  column C30 at A/2+(3000,2500)
  window F15 on 1 between A and B at 2200 sill 800
  space living within A/1 .. B/3 as living
  furnish living: TABLE on south from west 2100
";
    let of = MemLoader([("n.bimowl".to_string(), source.to_string())].into());
    let loaded = load_sources("n.bimowl", &of);
    let p = loaded
        .project
        .unwrap_or_else(|| panic!("{:?}", loaded.diags));
    let g = bimowl_geom::build(&p);
    let d = plan(&p, &g, "L0", CUT).unwrap();
    // the row below the building: from axis to axis
    let across = |pr: &&bimowl_draw::Prim| match &pr.shape {
        Shape::Dim(a, b, off, _) => a.y == b.y && *off < -1000.0 && (a.x, b.x) == (0.0, 6000.0),
        _ => false,
    };
    assert_eq!(d.prims.iter().filter(across).count(), 1);
    let bubbles = d.prims.iter().filter_map(|pr| match &pr.shape {
        Shape::Circle(c, _) if pr.layer == "S-GRID" => Some(*c),
        _ => None,
    });
    let bubbles: Vec<_> = bubbles.collect();
    let gap = |i: usize, j: usize| (bubbles[i].y - bubbles[j].y).abs();
    assert_eq!(gap(2, 3), 850.0);
    let tag = d.prims.iter().find_map(|pr| match &pr.shape {
        Shape::Text(c, _, t) if t == "F15" => Some(*c),
        _ => None,
    });
    assert!(
        tag.is_some_and(|c| c.y < 0.0),
        "outside, the table is within: {tag:?}"
    );
    let said = bimowl_draw::tell::plan(&p, &g, "L0").join("\n");
    assert!(
        said.contains("1 column") && said.contains("in it column C30"),
        "{said}"
    );
}

/// Knee walls 1000 high under a roof are cut below their heads, and a gable shows its layers in the plan and upright.
#[test]
fn walls_under_a_roof_show_their_layers() {
    let model = |roof: &str| {
        let text = format!(
            "grid x A B at 0 8000\ngrid y 1 2 at 0 9000\nlevel L at 0\nlevel R at 1000\n\
             type wall W layers plaster 20, wool 80, masonry 150\ntype slab S thickness 200 material concrete\n\
             section Q along 1 offset 3000 from A to B\n\
             override L\n  wall W along 1, 2 from A to B as knee\n  wall W along A, B from 1 to 2 {roof} as gable\n\
             override R\n  slab S within A/1 .. B/2 fall 80 north south eaves 500 as house\n"
        );
        let out = load_sources("m", &MemLoader([("m".to_string(), text)].into()));
        assert!(out.project.is_some(), "{:?}", out.diags);
        let p = out.project.unwrap();
        let g = bimowl_geom::build(&p);
        (p, g)
    };
    let (p, g) = model("under roof");
    let wool = |all: &str, id: &str| {
        all.lines()
            .filter(|l| l.contains("hatch wool") && l.contains(id))
            .count()
    };
    let d = dump(&plan(&p, &g, "L", CUT).unwrap());
    // each knee wall and each gable once, also where it is lower than the cut
    assert_eq!((wool(&d, "/knee"), wool(&d, "/gable")), (2, 2), "{d}");
    assert!(!d.contains("A-WALL-PRJ"), "{d}");
    let d = dump(&section(&p, &g, "Q").unwrap());
    assert_eq!(wool(&d, "/gable"), 2, "{d}");
}

/// The rooms of the one home by their own names, sizes of a gable under a roof, nothing over a door,
/// and no size where a floor has none.
#[test]
fn names_in_a_narrow_attic() {
    let src = "building \"A\"
grid x A B C D at 0 4300 6800 10600
grid y 1 2 3 at 0 2700 7600
level L00 at 0
level L01 at 3000
level RF at 4200
type wall W20 thickness 200 material masonry
type wall W10 thickness 100 material gypsum
type slab S20 thickness 200 material concrete
type door D90 size 900x2100
type window F12 size 1200x1200 sill 600
override L00..L01
  slab S20 within A/1 .. D/3
override L01
  wall W20 along 1, 3
  wall W20 along A, D under roof
  wall W10 along B under roof
  wall W10 along C under roof
  wall W10 along 2 from B to C under roof
  window F12 on A between 2 and 3 at 300
  space bedroom within A/1 .. B/3 as house.master
  space bedroom within C/1 .. D/3 as house.child
  space landing within B/2 .. C/3 as house.landing
  space bath within B/1 .. C/2 as house.bath
  door D90 between house.landing and house.master
  door D90 between house.landing and house.child
  door D90 between house.landing and house.bath
override RF
  slab S20 within A/1 .. D/3 fall 70 north south eaves 500
";
    let files = MemLoader([("m.bimowl".to_string(), src.to_string())].into());
    let r = load_sources("m.bimowl", &files);
    assert!(r.project.is_some(), "{:?}", r.diags);
    let p = r.project.unwrap();
    let g = bimowl_geom::build(&p);
    let d = plan(&p, &g, "L01", CUT).unwrap();
    assert_eq!(bimowl_draw::labels::collisions(&d), Vec::<String>::new());
    let mut texts = d.prims.iter().filter_map(|x| match &x.shape {
        Shape::Text(_, _, t) => Some(t.as_str()),
        _ => None,
    });
    assert!(texts.clone().any(|t| t == "master"));
    assert!(!texts.any(|t| t.starts_with("house.")));
    let window = |x: &bimowl_draw::Prim| match x.shape {
        Shape::Dim(a, b, ..) => a.x == b.x && ((a.y - b.y).abs() - 1200.0).abs() < 1.0,
        _ => false,
    };
    assert!(d.prims.iter().any(window));
}

/// Timber and studs are drawn with their grain, and only where there is some.
#[test]
fn timber_has_its_grain() {
    let drawn = |wall: &str| {
        let src = format!(
            "building \"T\"\ngrid x A B at 0 6000\ngrid y 1 2 at 0 5000\nlevel L00 at 0 use t\nlevel RF at 3000 use r\n\
             type wall W {wall}\ntype slab S thickness 200 material concrete\ntemplate t\n  wall W loop A/1 .. B/2 as out\n\
             template r\n  slab S within A/1 .. B/2\n"
        );
        let l = MemLoader([("m.bimowl".to_string(), src)].into());
        let loaded = load_sources("m.bimowl", &l);
        let p = loaded
            .project
            .unwrap_or_else(|| panic!("{:?}", loaded.diags));
        let g = bimowl_geom::build(&p);
        let warm = &bimowl_draw::colour::palettes()[0];
        let by = bimowl_draw::colour::By::Home;
        let cut = bimowl_draw::colour::plan_svg(&p, &g, "L00", warm, by).unwrap();
        let d = plan(&p, &g, "L00", CUT).unwrap();
        (bimowl_draw::svg::svg(&d, ""), cut)
    };
    let (sheet, _) = drawn("layers wool 100, timber 120, board 15");
    assert!(sheet.contains("<pattern id=\"timber\"") && sheet.contains("class=\"f-timber\""));
    assert!(
        drawn("layers board 15, stud 70, board 15")
            .0
            .contains("class=\"f-timber\"")
    );
    assert!(!drawn("thickness 200 material masonry").0.contains("timber"));
    // and on a coloured plan what carries is darker than what does not
    let bare = "thickness 120 material timber";
    assert_ne!(drawn(bare).1, drawn(&format!("{bare} bears no")).1);
}

/// Boards and tiles on an elevation: at multiples of their distance from the origin, not over windows, the
/// roof foreshortened by its slope, and fewer where they would run together.
#[test]
fn joints_of_a_look_divide_walls_and_roofs() {
    let model = |boards: &str, tiles: &str| {
        let src = format!(
            "building \"J\"\ngrid x A B at 50 6050\ngrid y 1 2 at 0 4000\nlevel L0 at 0\nlevel R at 3000\n\
             look boards colour \"9a7350\" {boards}\nlook tiles colour \"444444\" {tiles}\n\
             type wall W thickness 200 material masonry outside boards\ntype slab S thickness 200 material concrete look tiles\n\
             type window F size 1000x1000 sill 1000\n\
             override L0\n  wall W loop A/1 .. B/2 as out\n  window F on 1 between A and B\n\
             override R\n  slab S within A/1 .. B/2 fall 75 north south\n"
        );
        let l = MemLoader([("j.bimowl".to_string(), src)].into());
        let loaded = load_sources("j.bimowl", &l);
        let p = loaded
            .project
            .unwrap_or_else(|| panic!("{:?}", loaded.diags));
        let d = elevation(&p, &bimowl_geom::build(&p), Look::South).unwrap();
        let lines = d.prims.iter().filter(|x| x.layer == "A-WALL-LAYR");
        let of = lines.filter_map(|x| match &x.shape {
            Shape::Line(a, b) => Some((x.id.clone().unwrap_or_default(), *a, *b)),
            _ => None,
        });
        of.collect::<Vec<_>>()
    };
    let all = model("joints upright 500", "joints lying 500");
    let (roof, wall): (Vec<_>, Vec<_>) = all.iter().partition(|x| x.0.contains("/slab/"));
    assert!(!wall.is_empty() && wall.iter().all(|x| x.1.x == x.2.x && x.1.x % 500.0 == 0.0));
    // 0 to 6000 is thirteen of them; those over the window of 2550 to 3550 are in two parts
    assert_eq!(wall.len(), 13 + 2);
    // 75 % is 3 up and 4 along to 5 on the slope: 500 on it is 300 in the picture
    let mut z: Vec<f64> = roof.iter().map(|x| x.1.y).collect();
    z.sort_by(f64::total_cmp);
    assert!(
        z.len() > 3 && z.windows(2).all(|w| (w[1] - w[0] - 300.0).abs() < 0.01),
        "{z:?}"
    );
    assert!(model("", "").is_empty());
    let (many, few) = (
        model("joints upright 40", ""),
        model("joints upright 20", ""),
    );
    assert!(few.len() <= many.len() + 2, "{} {}", few.len(), many.len());
}

#[test]
fn the_planting_plan_is_free_of_collisions() {
    let (p, g) = load("villa");
    let all = bimowl_draw::planting(&p, &g).unwrap();
    let d = &all.sheets[0];
    assert_eq!(bimowl_draw::labels::collisions(d), Vec::<String>::new());
    let text = |t: &str| {
        let own = |x: &&bimowl_draw::Prim| matches!(&x.shape, bimowl_draw::Shape::Text(_, _, s) if s == t);
        d.prims.iter().filter(own).count()
    };
    // three trees and two hedges on the plot, each mark with its line in the list
    assert_eq!((text("T1"), text("H1"), text("B2, B3")), (4, 3, 1));
}
