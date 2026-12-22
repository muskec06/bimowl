// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A sound frame, then the same frame with one thing missing at a time.

use super::*;
use bimowl_core::resolve::{FsLoader, MemLoader, load_sources};

const FRAME: &str = r#"building "Frame"
grid x A..C every 6000
grid y 1..3 every 6000
level L00 at 0 use low
levels L01..L02 from 3000 step 3000 use typ
level RF at 9000 use top
type wall W20 thickness 200 material concrete
type wall M20 thickness 200 material masonry
type column C40 section 400x400 material concrete
type slab S20 thickness 200 material concrete
type beam B30 section 300x500 material concrete
template low
  slab S20 within A/1 .. C/3
  column C40 at */*
template typ
  slab S20 within A/1 .. C/3
  beam B30 along *
  column C40 at */*
template top
  slab S20 within A/1 .. C/3
  beam B30 along *
"#;

fn read(src: &str) -> (Project, Path, Vec<String>) {
    let l = MemLoader([("m.bimowl".to_string(), src.to_string())].into());
    let loaded = load_sources("m.bimowl", &l);
    let p = loaded
        .project
        .unwrap_or_else(|| panic!("{:?}", loaded.diags));
    let path = path(&p, &bimowl_geom::build(&p));
    let found = findings(&p, &path, &loaded.origins)
        .iter()
        .map(|d| format!("{} {}", d.code, d.message))
        .collect();
    (p, path, found)
}

fn gaps(more: &str) -> Vec<String> {
    read(&format!("{FRAME}{more}")).2
}

#[test]
fn a_sound_frame_has_no_gaps() {
    let (p, path, found) = read(FRAME);
    assert_eq!(found, Vec::<String>::new());
    let on = |id: &str| {
        let i = p.elements.iter().position(|e| e.id().to_string() == id);
        let hit = path.columns.iter().find(|c| Some(c.0) == i).unwrap();
        hit.1.clone()
    };
    assert_eq!(on("L00/column/B-2"), [On::Ground]);
    let On::Element(below) = on("L02/column/B-2")[0] else {
        panic!("on the ground");
    };
    assert_eq!(p.elements[below].id().to_string(), "L01/column/B-2");
}

#[test]
fn a_missing_column_is_one_finding() {
    // the column above and the four beams there miss the same one
    assert_eq!(
        gaps("override L01\n  remove column at B/2\n"),
        ["W0504 column L02/column/B-2 stands on no column or bearing wall; 4 beams end there too"]
    );
    // nothing stands above it, so only the beams are left
    let roof = gaps("override L02\n  remove column at A/1\n");
    assert_eq!(roof.len(), 1, "{roof:?}");
    assert!(
        roof[0].starts_with("W0515 beam RF/beam/")
            && roof[0].ends_with("at A/1 (and 1 more there)"),
        "{roof:?}"
    );
}

#[test]
fn a_wall_carries_if_it_bears() {
    let both = "override L00..L01\n  remove column at B/2\n  wall W20 along B from 1 to 3\n";
    assert_eq!(gaps(both), Vec::<String>::new());
    // masonry in a storey with columns is infill: the columns of two levels are missed
    assert_eq!(gaps(&both.replace("W20", "M20")).len(), 2);
    let floating = "override L01\n  wall W20 from A/1+(3000,1000) to A/1+(3000,5000) as w\n";
    assert_eq!(
        gaps(floating),
        ["W0517 bearing wall L01/wall/w stands on no wall or column"]
    );
}

#[test]
fn slab_sides_may_be_free_for_a_bay() {
    let flat = FRAME.replace("  beam B30 along *\n", "");
    assert_eq!(read(&flat).2, Vec::<String>::new());
    // without the corner column 12 m between B/1 and A/2 are free, less 1.5 m beside each
    let corner = read(&format!("{flat}override L02\n  remove column at A/1\n")).2;
    assert_eq!(corner.len(), 1, "{corner:?}");
    assert!(
        corner[0].starts_with("W0516 slab RF/slab/A-1.C-3 is free along 8."),
        "{corner:?}"
    );
}

#[test]
fn beams_may_rest_on_beams_and_overhang() {
    let sec = "override L01\n  beam B30 from A/1+(3000,0) to A/2+(3000,0) as sec\n";
    assert_eq!(gaps(sec), Vec::<String>::new());
    let loose = "override L01\n  beam B30 from A/1+(3000,0) to A/1+(3000,2500) as sec\n";
    assert_eq!(
        gaps(loose),
        ["W0515 beam L01/beam/sec ends on nothing at A/1"]
    );
    let over =
        "override L01\n  beam B30 from A/2 to C/2+(1500,0) as out\n  remove beam 2.A-B, 2.B-C\n";
    assert_eq!(gaps(over), Vec::<String>::new());
}

#[test]
fn nothing_standing_yet_is_no_mistake() {
    let slabs = FRAME
        .replace("  column C40 at */*\n", "")
        .replace("  beam B30 along *\n", "");
    let (_, path, found) = read(&slabs);
    assert_eq!((path, found.len()), (Path::default(), 0));
}

fn example(name: &str) -> (Project, Geometry) {
    let file = format!(
        "{}/../../examples/{name}/main.bimowl",
        env!("CARGO_MANIFEST_DIR")
    );
    let p = load_sources(&file, &FsLoader).project.unwrap();
    let g = bimowl_geom::build(&p);
    (p, g)
}

fn foot<'a>(p: &Project, t: &'a TakeDown, id: &str) -> &'a Foot {
    let hit = |f: &&Foot| p.elements[f.element].id().to_string() == id;
    t.feet.iter().find(hit).unwrap()
}

#[test]
fn floors_and_loads_add_up() {
    for name in ["house", "residential-6", "tower-30"] {
        let (p, g) = example(name);
        let t = take_down(&p, &g);
        let way = path(&p, &g);
        let on_ground = |i: usize| {
            way.slabs
                .iter()
                .any(|s| s.slab == i && s.on == [On::Ground])
        };
        let slabs: f64 = (0..g.items.len())
            .filter(|&i| g.items[i].kind == Kind::Slab && !on_ground(i))
            .map(|i| g.items[i].solids[0].profile.area() / 1e6)
            .sum();
        let feet: f64 = t.feet.iter().map(|f| f.area).sum();
        assert!((feet / slabs - 1.0).abs() < 1e-6, "{name}: {feet} {slabs}");
        let down =
            |of: fn(&Foot) -> f64| -> f64 { t.feet.iter().filter(|f| f.on_ground).map(of).sum() };
        assert!(
            (down(|f| f.area_above) / slabs - 1.0).abs() < 1e-6,
            "{name}"
        );
        assert!(
            (down(|f| f.load.sum()) / t.total.sum() - 1.0).abs() < 1e-6,
            "{name}"
        );
        assert_eq!((t.lost, t.unknown.len()), (Weight::default(), 0), "{name}");
    }
}

/// residential-6, corner column A-1 of L05, under the roof (which has no beams), by hand:
/// - floor: half a bay each way, 3.0 × 3.0 = 9.0 m²
/// - slab 9.0 × 0.22 = 1.98 m³; column 0.4 × 0.4 × 3.0 = 0.48 m³
/// - parapets 1.1 × 0.2, along 1 from the corner at -0.1 to 3.0 and along A from 0.1 to 3.0:
///   0.22 × (3.1 + 2.9) = 1.32 m³
/// - own weight 3.78 m³ × 2500 kg/m³ × 9.81 N/kg = 92.7 kN
/// - `load * live 1.0 dead 2.0 on RF`: dead 18 kN, live 9 kN
#[test]
fn a_column_worked_by_hand() {
    let (p, g) = example("residential-6");
    let t = take_down(&p, &g);
    let f = foot(&p, &t, "L05/column/A-1");
    let near = |a: f64, b: f64| (a - b).abs() < 0.001 * b;
    assert!(near(f.area, 9.0) && !f.on_ground, "{f:?}");
    let own = (1.98 + 0.48 + 1.32) * 2500.0 * 9.81 / 1000.0;
    assert!(near(f.load.own, own), "{own} {f:?}");
    assert!(near(f.load.dead, 18.0) && near(f.load.live, 9.0), "{f:?}");
}

#[test]
fn a_load_line_for_the_use_and_level_wins() {
    let frame = FRAME.replace(
        "material concrete\ntype beam",
        "material foam density 100\ntype beam",
    );
    let more = "load * live 1\nload office live 3\nload office live 4 dead 1 on L02\n\
                override L01..L02\n  space office within A/1 .. B/3 as o\n";
    let (p, ..) = read(&format!("{frame}{more}"));
    let t = take_down(&p, &bimowl_geom::build(&p));
    // the floor of L02 on L01: 36 m² round the middle column, half of it office
    let here = |id: &str| foot(&p, &t, id).load;
    let (upper, lower) = (here("L02/column/B-2"), here("L01/column/B-2"));
    let live = lower.live - upper.live;
    assert!((live - (18.0 * 4.0 + 18.0)).abs() < 0.01, "{live}");
    assert!((lower.dead - 18.0).abs() < 0.01, "{lower:?}");
    // roof 36 m² of 200 mm at 100 kg/m³, four half beams, the column
    let own = (36.0 * 0.2 * 100.0 + (12.0 * 0.15 + 0.48) * 2500.0) * 9.81e-3;
    assert!((upper.own - own).abs() < 0.01, "{own} {upper:?}");
    assert!(t.bare.is_empty() && t.unknown.is_empty());
}
