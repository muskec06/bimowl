// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The plan of ceilings: heights, edges, beams in sight, lights with their distances and grilles.

use bimowl_core::model::{Point2, Project};
use bimowl_core::resolve::{FsLoader, MemLoader, load_sources};
use bimowl_draw::labels::text_box;
use bimowl_draw::set::{View, draw};
use bimowl_draw::{Drawing, Paper, Shape, ceilings, svg};

const FLAT: &str = r#"building "Flat"
grid x A B C at 0 5000 9000
grid y 1 2 3 at 0 4000 6000
level L00 at 0
level L01 at 3000
type wall W20 thickness 200 material masonry
type slab S20 thickness 200 material concrete
type beam B40 section 300x500 material concrete
type door D90 size 900x2100
rule room extract min 40 for bath
shaft vent within C/3+(-600,-600) .. C/3+(-200,-200) levels L00..L01 for air
finish living ceiling board drop 100
finish kitchen ceiling board drop 300
points living: light over table
override L00..L01
  slab S20 within A/1 .. C/3
override L01
  beam B40 from A/1+(2500,0) to A/2+(2500,0) as cross
override L00
  wall W20 loop A/1 C/1 C/3 A/3 as ring
  wall W20 along 2 from A to C
  door D90 on 2 between B and C as bath
  space living within A/1 .. B/2 as living
  space kitchen within B/1 .. C/2 as kitchen
  space bath within A/2 .. C/3 as bath
  furnish living: table on south from west 300 gap 600
"#;

fn words(d: &Drawing) -> Vec<&str> {
    let all = d.prims.iter().filter_map(|x| match &x.shape {
        Shape::Text(_, _, t) => Some(t.as_str()),
        _ => None,
    });
    all.collect()
}

fn sheet(p: &Project, level: &str) -> Option<Drawing> {
    let g = bimowl_geom::build(p);
    draw(p, &g, &View::Ceilings(level), &Paper::default())
}

#[test]
fn a_flat_from_below() {
    let l = load_sources(
        "m.bimowl",
        &MemLoader([("m.bimowl".into(), FLAT.into())].into()),
    );
    let p = l.project.unwrap_or_else(|| panic!("{:?}", l.diags));
    let g = bimowl_geom::build(&p);
    assert_eq!(ceilings::levels(&p), ["L00"]);
    let d = sheet(&p, "L00").expect("a sheet");
    let said = words(&d);
    // 3000 less the slab of 200 and the drop; the beam is 500 deep with its slab
    for word in ["board +2700", "board +2500", "slab +2800", "+2500"] {
        assert!(said.contains(&word), "{word}: {said:?}");
    }
    // the kitchen hangs lower than the living room, and no wall stands between them
    let edges = d.prims.iter().filter(|x| x.layer == "A-CLNG");
    let edges: Vec<&Shape> = edges.map(|x| &x.shape).collect();
    let [Shape::Line(a, b)] = edges[..] else {
        panic!("{edges:?}");
    };
    let (low, high) = (a.y.min(b.y), a.y.max(b.y));
    assert_eq!((a.x, b.x), (5000.0, 5000.0));
    assert!((50.0..=150.0).contains(&low) && (3850.0..=3950.0).contains(&high));
    // the light over the table has its distances, that in the middle of the kitchen has none
    let sizes = d.prims.iter().filter_map(|x| match &x.shape {
        Shape::Dim(a, b, off, _) if *off == 0.0 => Some((b.x - a.x).abs() + (b.y - a.y).abs()),
        _ => None,
    });
    let mut sizes: Vec<f64> = sizes.map(f64::round).collect();
    sizes.sort_by(f64::total_cmp);
    assert_eq!(sizes, [1050.0, 1100.0, 2750.0, 3800.0]);
    let on = |layer: &str| d.prims.iter().filter(|x| x.layer == layer).count();
    assert!(on("M-HVAC-EXHS") > 0 && on("A-FURN") == 0 && on("P-FIXT") == 0);
    let told = ceilings::told(&p, &g, "L00");
    assert_eq!(
        told[1..],
        [
            "living: board at 2700, 1 light, a beam in sight at 2500",
            "kitchen: board at 2500, 1 light",
            "bath: slab at 2800, 1 light, a grille of extract",
        ]
    );
}

/// A lower band along the walls: where it ends, and how high it hangs.
#[test]
fn a_border_along_the_walls() {
    let src = FLAT.replace(
        "living ceiling board drop 100",
        "living ceiling board drop 100 border 600 drop 300",
    );
    let l = load_sources("m.bimowl", &MemLoader([("m.bimowl".into(), src)].into()));
    let p = l.project.unwrap_or_else(|| panic!("{:?}", l.diags));
    let g = bimowl_geom::build(&p);
    let d = sheet(&p, "L00").expect("a sheet");
    // as low as the kitchen beside it: no line between them, but the one round the field
    let edges = d.prims.iter().filter(|x| x.layer == "A-CLNG");
    let edges: Vec<&Shape> = edges.map(|x| &x.shape).collect();
    let [Shape::Polygon(ring), Shape::Text(_, _, high)] = edges[..] else {
        panic!("{edges:?}");
    };
    // from the faces of the walls, and from the axis to the kitchen
    assert_eq!(
        (ring[0], ring[2]),
        (Point2::new(700.0, 700.0), Point2::new(4400.0, 3300.0))
    );
    assert_eq!(high, "+2500");
    assert!(words(&d).contains(&"board +2700"));
    let told = ceilings::told(&p, &g, "L00");
    assert_eq!(
        told[1],
        "living: board at 2700, a border at 2500, 1 light, a beam in sight at 2500"
    );
}

/// Light in the border is a line of its own, a point for the electrician, and has no sign in the middle.
#[test]
fn light_in_a_border() {
    let lit = "living ceiling board drop 100 border 600 drop 300 cove";
    let src = FLAT.replace("living ceiling board drop 100", lit);
    let l = load_sources("m.bimowl", &MemLoader([("m.bimowl".into(), src)].into()));
    let p = l.project.unwrap_or_else(|| panic!("{:?}", l.diags));
    let g = bimowl_geom::build(&p);
    let d = sheet(&p, "L00").expect("a sheet");
    let mut lines = d.prims.iter().filter(|x| x.layer == "E-LITE");
    let found =
        lines.any(|x| matches!(&x.shape, Shape::Polygon(v) if v[0] == Point2::new(580.0, 580.0)));
    assert!(found);
    let points = bimowl_points::points(&p, &g).points;
    let cove = points
        .iter()
        .find(|x| x.id == "L00/point/living.cove")
        .unwrap();
    assert_eq!(
        (cove.sort, cove.z, cove.at),
        ("light", 2700.0, Point2::new(580.0, 580.0))
    );
    let told = ceilings::told(&p, &g, "L00");
    assert_eq!(
        told[1],
        "living: board at 2700, a border at 2500 with light in it, 1 light, a beam in sight at 2500"
    );
}

/// Along one side it is a line from wall to wall.
#[test]
fn a_strip_along_one_wall() {
    let strip = "living ceiling board drop 100 border north 600 drop 300";
    let src = FLAT.replace("living ceiling board drop 100", strip);
    let l = load_sources("m.bimowl", &MemLoader([("m.bimowl".into(), src)].into()));
    let p = l.project.unwrap_or_else(|| panic!("{:?}", l.diags));
    let g = bimowl_geom::build(&p);
    let told = ceilings::told(&p, &g, "L00");
    assert!(
        told[1].starts_with("living: board at 2700, a strip at 2500"),
        "{told:?}"
    );
    let d = sheet(&p, "L00").expect("a sheet");
    let id = Some("L00/space/living");
    let line = d.prims.iter().find_map(|x| match &x.shape {
        Shape::Line(a, b) if (a.y - b.y).abs() < 1.0 && (a.x - b.x).abs() > 1000.0 => {
            (x.id.as_deref() == id).then_some((a.x.min(b.x), a.x.max(b.x)))
        }
        _ => None,
    });
    // from face to face, not on through the walls
    let (from, to) = line.expect("a line");
    let walls = p
        .numbered_on("L00")
        .filter(|(_, e)| e.kind() == bimowl_core::model::Kind::Wall);
    let solids: Vec<_> = walls.flat_map(|(i, _)| &g.items[i].solids).collect();
    let in_wall = |x: f64| {
        solids.iter().any(|s| match &s.profile {
            bimowl_geom::Profile::Polygon { outer, .. } => {
                let xs = outer.iter().map(|q| q.x);
                let (a, b) = (
                    xs.clone().fold(f64::MAX, f64::min),
                    xs.fold(f64::MIN, f64::max),
                );
                b - a < 500.0 && a + 1.0 < x && x < b - 1.0
            }
            _ => false,
        })
    };
    assert!(!in_wall(from) && !in_wall(to), "{from} {to}");
    // a light that nobody placed hangs in the middle of what is high: 300 nearer to the south
    let light = |src: String| {
        let l = load_sources("m.bimowl", &MemLoader([("m.bimowl".into(), src)].into()));
        let p = l.project.unwrap();
        let all = bimowl_points::points(&p, &bimowl_geom::build(&p)).points;
        let own = all.iter().find(|x| x.id == "L00/point/kitchen.light");
        own.unwrap().at
    };
    let flat = "kitchen ceiling board drop 300";
    let (was, now) = (
        light(FLAT.into()),
        light(FLAT.replace(flat, &format!("{flat} border north 600 drop 500"))),
    );
    assert_eq!((now.x, (was.y - now.y).round()), (was.x, 300.0));
}

/// No word lies on another one or on a light, in every language.
#[test]
fn words_keep_clear() {
    let root = env!("CARGO_MANIFEST_DIR");
    for model in ["villa/main.bimowl", "office/main.bimowl"] {
        let file = format!("{root}/../../examples/{model}");
        let mut p = load_sources(&file, &FsLoader).project.expect("resolves");
        for language in ["", "tr", "de"] {
            p.language = language.into();
            for level in ["L00", "L01"] {
                let d = sheet(&p, level).expect("a sheet");
                let n = svg::scale(&d);
                let all = d.prims.iter().filter_map(|x| match &x.shape {
                    Shape::Text(c, h, t) => Some((t, text_box(*c, *h, t, n))),
                    _ => None,
                });
                let all: Vec<_> = all.collect();
                for (i, a) in all.iter().enumerate() {
                    for b in &all[i + 1..] {
                        assert!(!a.1.meets(&b.1), "{model} {level}: {} on {}", a.0, b.0);
                    }
                }
                let lights = d.prims.iter().filter(|x| x.layer == "E-LITE");
                let lights = lights.filter_map(|x| match &x.shape {
                    Shape::Circle(c, _) => Some(*c),
                    _ => None,
                });
                let lights: Vec<Point2> = lights.collect();
                assert!(!lights.is_empty());
                for (t, b) in &all {
                    let on = |q: &&Point2| q.x > b.0 && q.x < b.2 && q.y > b.1 && q.y < b.3;
                    assert!(
                        !lights.iter().any(|q| on(&q)),
                        "{model} {level}: {t} on a light"
                    );
                }
            }
        }
    }
}

/// Rows of lamps have one chain of sizes across and one along, from wall to wall.
#[test]
fn rows_with_sizes() {
    let src = FLAT.replace("light over table", "light x4");
    let l = load_sources("m.bimowl", &MemLoader([("m.bimowl".into(), src)].into()));
    let d = sheet(&l.project.expect("reads"), "L00").expect("a sheet");
    let long = d.prims.iter().filter_map(|x| match &x.shape {
        Shape::Dim(a, b, _, _) => Some((b.x - a.x + b.y - a.y).abs().round() as i64),
        _ => None,
    });
    let long: Vec<i64> = long.collect();
    // 4900 to the edge of the kitchen and 3800 between the walls, two by two
    let many = |mm: i64| long.iter().filter(|x| **x == mm).count();
    assert_eq!([1225, 2450, 950, 1900].map(many), [2, 1, 2, 1], "{long:?}");
}
