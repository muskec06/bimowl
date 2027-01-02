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
fn masonry_goes_over_no_wide_gap() {
    let house = |wall: &str, more: &str| {
        let text = format!(
            "building \"T\"\ngrid x A B C at 0 4000 8000\ngrid y 1 2 3 at 0 4000 8000\nlevel L00 at 0\nlevel L01 at 3000\n\
             level RF at 6000\ntype wall W {wall}\ntype wall E thickness 200 material concrete\n\
             type slab S thickness 200 material concrete\ntype beam B section 250x400 material concrete\n\
             override L00\n  wall E loop A/1 .. C/3 as o\n  wall E along 2 from A to B\n\
             override L01\n  slab S within A/1 .. C/3\n  wall E loop A/1 .. C/3 as o\n  wall W along 2 as mid\n{more}\
             override RF\n  slab S within A/1 .. C/3\n"
        );
        let mut all = read(&text).2;
        all.retain(|d| d.starts_with("W0637"));
        all
    };
    let brick = "thickness 200 material masonry";
    assert_eq!(
        house(brick, ""),
        ["W0637 bearing wall L01/wall/mid has nothing under it for 3.5 m from B/2 to C/2"]
    );
    assert!(house(brick, "  beam B along 2 from B to C\n").is_empty());
    assert!(house("thickness 120 material masonry", "").is_empty());
    assert!(house("thickness 200 material concrete", "").is_empty());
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
    for name in [
        "courtyard",
        "house",
        "bend",
        "villa",
        "timber-house",
        "podium-tower",
        "residential-6",
        "round-tower",
        "school",
        "tower-30",
    ] {
        let (p, g) = example(name);
        let t = take_down(&p, &g);
        let way = path(&p, &g);
        // a balcony goes with the floor it hangs on; on the lowest level it is a terrace
        let low = &p.levels[0].name;
        let on_ground = |i: usize| {
            let e = &p.elements[i];
            let terrace = matches!(&e.data, ElementData::Slab(s) if s.balcony) && &e.level == low;
            terrace || (way.slabs.iter()).any(|s| s.slab == i && s.on == [On::Ground])
        };
        let slabs: f64 = (0..g.items.len())
            .filter(|&i| g.items[i].kind == Kind::Slab && !on_ground(i))
            // a roof that falls lies in slices side by side
            .flat_map(|i| match g.items[i].pitched {
                Some(_) => &g.items[i].solids[..],
                None => &g.items[i].solids[..1],
            })
            .map(|s| s.profile.area() / 1e6)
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

/// residential-6, corner column A-1 of L05, under the roof, by hand:
/// - floor: half a bay each way, 3.0 × 3.0 = 9.0 m²
/// - slab 9.0 × 0.25 = 2.25 m³; column 0.45 × 0.45 × 3.0 = 0.608 m³
/// - beam of 300 x 600 along 1, whole: 0.3 × 0.6 × 3.0 from the axis
/// - parapets 1.1 × 0.2, along 1 from the corner at -0.1 to 3.0 and along A from 0.1 to 3.0:
///   0.22 × (3.1 + 2.9) = 1.32 m³
/// - own weight 4.718 m³ × 2500 kg/m³ × 9.81 N/kg = 115.7 kN
/// - `load * live 1.0 dead 2.0 on RF`: dead 18 kN, live 9 kN
#[test]
fn a_column_worked_by_hand() {
    let (p, g) = example("residential-6");
    let t = take_down(&p, &g);
    let f = foot(&p, &t, "L05/column/A-1");
    let near = |a: f64, b: f64| (a - b).abs() < 0.02 * b;
    assert!(near(f.area, 9.0) && !f.on_ground, "{f:?}");
    let own = (2.25 + 0.6075 + 0.54 + 1.32) * 2500.0 * 9.81 / 1000.0;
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

/// Pre-sizing messages for one bay of `bay` mm with the given beam depth, slab and column.
fn sized(bay: u32, depth: u32, slab: u32, column: u32, more: &str) -> Vec<String> {
    let src = format!(
        "building \"Bay\"\ngrid x A..B every {bay}\ngrid y 1..2 every {bay}\n\
         level L00 at 0 use low\nlevel L01 at 3000 use top\n\
         type beam B section 300x{depth} material concrete\n\
         type slab S thickness {slab} material concrete\n\
         type column C section {column}x{column} material concrete\n\
         template low\n  column C at */*\n\
         template top\n  beam B along *\n  slab S within A/1 .. B/2\n{more}\n"
    );
    let l = MemLoader([("m.bimowl".to_string(), src)].into());
    let loaded = load_sources("m.bimowl", &l);
    let p = loaded
        .project
        .unwrap_or_else(|| panic!("{:?}", loaded.diags));
    warnings(&p, &bimowl_geom::build(&p), &loaded.origins)
        .iter()
        .map(|d| {
            format!(
                "{} {} | {}",
                d.code,
                d.message,
                d.hint.as_deref().unwrap_or("")
            )
        })
        .collect()
}

#[test]
fn beam_rule_both_sides() {
    // clear span 6000 - 300 = 5700: 407 mm is 14, 1140 mm is 5
    assert_eq!(
        sized(6000, 450, 220, 300, "load * live 5"),
        Vec::<String>::new()
    );
    let slim = sized(6000, 380, 220, 300, "load * live 5");
    assert_eq!(slim.len(), 1, "{slim:?}");
    let want = "W0518 pre-sizing: L01/beam/A.1-2 B is slim: span/depth 15.0, max 14 (clear span 5.7 m) (×4)";
    assert!(slim[0].starts_with(want), "{slim:?}");
    assert!(slim[0].contains("try depth 450,"), "{slim:?}");
    let thick = sized(6000, 1150, 220, 300, "load * live 5");
    assert!(
        thick[0].starts_with("W0519") && thick[0].contains("try depth 1100,"),
        "{thick:?}"
    );
    assert_eq!(
        sized(6000, 1100, 220, 300, "load * live 5"),
        Vec::<String>::new()
    );
}

#[test]
fn slab_rule_both_sides() {
    // between beams 300 wide: 5700, the middle of a piece lies up to 125 mm off
    assert_eq!(
        sized(6000, 500, 200, 300, "load * live 5"),
        Vec::<String>::new()
    );
    let slim = sized(6000, 500, 180, 300, "load * live 5");
    assert!(
        slim.len() == 1 && slim[0].contains("L01/slab/A-1.B-2 S is slim"),
        "{slim:?}"
    );
    assert!(
        slim[0].contains("try thickness 190,") || slim[0].contains("try thickness 200,"),
        "{slim:?}"
    );
    let thick = sized(6000, 700, 500, 300, "load * live 5");
    assert!(
        thick.len() == 1 && thick[0].starts_with("W0519"),
        "{thick:?}"
    );
}

#[test]
fn column_rule_both_sides_and_own_rules() {
    // a quarter of 36 m² with 20 kN/m² live, about 260 kN: 300 mm works at 2.9 N/mm²
    let on =
        |column: u32, more: &str| sized(6000, 500, 220, column, &format!("load * live 20\n{more}"));
    assert_eq!(on(300, ""), Vec::<String>::new());
    let slim = on(150, "");
    assert!(
        slim.len() == 1 && slim[0].contains("C is slim: stress"),
        "{slim:?}"
    );
    assert!(slim[0].contains("try section 200x200,"), "{slim:?}");
    let thick = on(700, "");
    assert!(
        thick.len() == 1 && thick[0].starts_with("W0519"),
        "{thick:?}"
    );
    // the model's own rule, for all and for one type
    assert_eq!(on(150, "rule column stress max 14"), Vec::<String>::new());
    let own = "rule column stress max 2\nrule column stress max 5 for C";
    assert_eq!(on(300, own), Vec::<String>::new());
    assert_eq!(on(300, "rule column stress max 2").len(), 1);
}

#[test]
fn slab_on_columns_spans_the_diagonal() {
    let flat = FRAME.replace("  beam B30 along *\n", "").replace(
        "thickness 200 material concrete\ntype beam",
        "thickness 180 material concrete\ntype beam",
    );
    let (p, path, _) = read(&flat);
    let g = bimowl_geom::build(&p);
    let all = check(&p, &g, &path, &take_down(&p, &g));
    let slab = worst(&p, &all)[&(Kind::Slab, "S20", "span/thickness")];
    // half the diagonal of the clear 5.6 m square, times the root of two
    assert!((slab.from - 5600.0).abs() < 260.0, "{}", slab.from);
}

fn frame_of(src: &str) -> (Project, Analytical, TakeDown) {
    let (p, path, _) = read(src);
    let g = bimowl_geom::build(&p);
    let down = take_down(&p, &g);
    let a = analytical(&p, &g, &path, &down);
    (p, a, down)
}

fn same_total(a: &Analytical, down: &TakeDown) {
    let want = down.total.sum() - down.lost.sum();
    assert!((a.total().sum() - want).abs() < 1e-3 * want.max(1.0));
}

#[test]
fn analytical_frame_meets_in_the_axes() {
    let (p, a, down) = frame_of(&format!("{FRAME}load * live 2 dead 1\n"));
    // nine columns at four heights; the slabs' corners are among them
    assert_eq!(a.nodes.len(), 36);
    assert_eq!(a.nodes.iter().filter(|n| n.fixed).count(), 9);
    // 27 columns and 3 x 12 beams; the lowest slab lies on the ground and is no surface
    assert_eq!((a.members.len(), a.surfaces.len()), (63, 3));
    assert!(a.surfaces.iter().all(|s| s.nodes().len() == 9));
    assert_eq!(a.loose(), Vec::<usize>::new());
    // columns reach from floor to floor although they end under a beam
    let c = a.members.iter().find(|m| m.name == "L01/column/B-2");
    assert_eq!(a.length(c.unwrap()), 3000.0);
    same_total(&a, &down);
    let loads = &a.csv(&p)[3].1;
    assert!(
        loads.contains("live,surface,L01/slab/A-1.C-3,2.000000,kN/m2,288.0000"),
        "{loads}"
    );
}

#[test]
fn analytical_joins_beams_on_beams_and_overhangs() {
    let (p, a, down) = frame_of(&format!(
        "{FRAME}override L01\n  beam B30 from A/1+(3000,0) to A/2+(3000,0) as mid\n  beam B30 from C/2 to C/2+(1200,0) as out\n"
    ));
    assert_eq!(a.loose(), Vec::<usize>::new());
    let names: Vec<&str> = a.members.iter().map(|m| m.name.as_str()).collect();
    // the beams that carry it are divided there
    for n in ["L01/beam/1.A-B#1", "L01/beam/1.A-B#2", "L01/beam/2.A-B#2"] {
        assert!(names.contains(&n), "{n}: {names:?}");
    }
    same_total(&a, &down);
    let nodes = &a.csv(&p)[0].1;
    assert!(nodes.contains(",3000,0,3000,"), "{nodes}");
    assert!(nodes.contains(",13200,6000,3000,"), "{nodes}");
}

#[test]
fn what_hangs_free_is_said() {
    let bare = FRAME.replace("  column C40 at */*\n", "");
    let (_, a, _) = frame_of(&bare);
    assert_eq!(a.loose().len(), a.nodes.len());
    let (_, a, down) = frame_of(
        "building \"Empty\"\ngrid x A..B every 5000\ngrid y 1..2 every 5000\nlevel L00 at 0\n",
    );
    assert_eq!((a.nodes.len(), a.loads.len()), (0, 0));
    same_total(&a, &down);
}

#[test]
fn gaps_come_before_sizes() {
    let hint = |more: &str| {
        let src = format!("{FRAME}load * live 20\nrule column stress max 2\n{more}");
        let l = MemLoader([("m.bimowl".to_string(), src)].into());
        let m = load_sources("m.bimowl", &l);
        let p = m.project.unwrap();
        let all = warnings(&p, &bimowl_geom::build(&p), &m.origins);
        let slim = all.iter().find(|d| d.code == "W0518").unwrap();
        slim.hint.clone().unwrap()
    };
    assert!(hint("").starts_with("try section"));
    assert!(hint("override L01\n  remove column at B/2\n").starts_with("close the gaps"));
}

/// A 12 m bay with a beam that carries what stands on it; loads by hand (the beams
/// weigh next to nothing).
fn transfer(beam: &str, more: &str) -> String {
    format!(
        "building \"T\"\ngrid x A..C at 0 12000 16000\ngrid y 1..2 every 6000\n\
         level L00 at 0 use low\nlevel L01 at 4000 use up\nlevel L02 at 7000\n\
         type column C60 section 600x600 material concrete\n\
         type beam T {beam} material concrete density 1\n\
         type wall W20 thickness 200 material concrete\n\
         template low\n  column C60 at A..B/1..2\n\
         template up\n  beam T along 1 from A to B\n  beam T along 2 from A to B\n{more}"
    )
}

#[test]
fn a_column_may_start_on_a_beam() {
    // 3 m from A on a 12 m beam: three quarters go to A, one to B
    let post = "  column C60 at A/1+(3000,0) as up\n";
    let (p, path, found) = read(&transfer("section 500x1000", post));
    assert_eq!(found, Vec::<String>::new());
    let i = p.elements.iter().position(|e| e.name == "up").unwrap();
    let on = &path.columns.iter().find(|c| c.0 == i).unwrap().1;
    let On::Element(beam) = on[0] else {
        panic!("on the ground");
    };
    assert_eq!(p.elements[beam].kind(), Kind::Beam);

    let g = bimowl_geom::build(&p);
    let t = take_down(&p, &g);
    let up = foot(&p, &t, "L01/column/up").load.sum();
    let got = |id: &str| {
        let f = foot(&p, &t, id);
        f.load.sum() - f.own
    };
    assert!((got("L00/column/A-1") - 0.75 * up).abs() < 0.01 * up);
    assert!((got("L00/column/B-1") - 0.25 * up).abs() < 0.01 * up);
    assert!(got("L00/column/A-2") < 0.1);
    assert!(t.lost.sum().abs() < 1e-9);
    // P a b / l
    let all = check(&p, &g, &path, &t);
    let bend = worst(&p, &all)[&(Kind::Beam, "T", "bending")];
    assert!((bend.from - up * 3.0 * 9.0 / 12.0).abs() < 0.01 * up);
    // a transfer beam is not told that it is thick for its span
    assert!(!all.iter().any(|c| c.measure == "span/depth" && c.min > 0.0));
}

#[test]
fn a_beam_that_nothing_holds_carries_nothing() {
    let post = "  column C60 at A/1+(3000,0) as up\n";
    let src = transfer("section 500x1000", post).replace("A..B/1..2", "A/1..2, B/2");
    let found = read(&src).2;
    assert!(
        found
            .iter()
            .any(|f| f.starts_with("W0504 column L01/column/up")),
        "{found:?}"
    );
}

#[test]
fn transfer_through_a_second_beam_and_over_an_end() {
    // the cross beam lies in the middle of both long ones, the column in the middle of it
    let cross = "  beam T from A/1+(6000,0) to A/2+(6000,0) as cross\n  \
                 column C60 at A/1+(6000,3000) as up\n";
    let (p, _, found) = read(&transfer("section 500x1000", cross));
    assert_eq!(found, Vec::<String>::new());
    let t = take_down(&p, &bimowl_geom::build(&p));
    let up = foot(&p, &t, "L01/column/up").load.sum();
    for id in ["A-1", "A-2", "B-1", "B-2"] {
        let f = foot(&p, &t, &format!("L00/column/{id}"));
        assert!((f.load.sum() - f.own - up / 4.0).abs() < 0.01 * up, "{id}");
    }
    assert_eq!(t.on_beams.len(), 3);

    // 3 m past B: a quarter of the load pulls on A
    let end = "  column C60 at B/1+(3000,0) as up\n";
    let src = transfer("section 500x1000", end)
        .replace("along 1 from A to B", "from A/1 to B/1+(3000,0) as out");
    let (p, _, found) = read(&src);
    assert_eq!(found, Vec::<String>::new());
    let g = bimowl_geom::build(&p);
    let (path, t) = (path(&p, &g), take_down(&p, &g));
    let up = foot(&p, &t, "L01/column/up").load.sum();
    let f = foot(&p, &t, "L00/column/B-1");
    assert!((f.load.sum() - f.own - 1.25 * up).abs() < 0.01 * up);
    let all = check(&p, &g, &path, &t);
    assert!((worst(&p, &all)[&(Kind::Beam, "T", "bending")].from - 3.0 * up).abs() < 0.01 * up);
}

#[test]
fn a_bearing_wall_may_stand_along_a_beam() {
    let wall = "  wall W20 from A/1+(3000,0) to A/1+(9000,0) as w\n";
    let (p, _, found) = read(&transfer("section 500x1000", wall));
    assert_eq!(found, Vec::<String>::new());
    let t = take_down(&p, &bimowl_geom::build(&p));
    let w = foot(&p, &t, "L01/wall/w").load.sum();
    let a = foot(&p, &t, "L00/column/A-1");
    assert!((a.load.sum() - a.own - w / 2.0).abs() < 0.01 * w);
}

#[test]
fn bending_rule_and_its_own_limit() {
    let src = |beam: &str, more: &str| {
        format!(
            "{}{more}\nload * dead 4 live 6\n",
            transfer(
                beam,
                "  column C60 at A/1+(6000,0) as up\nlevel L03 at 10000 use roof\n\
                 type slab S20 thickness 200 material concrete\ntemplate roof\n  slab S20 within A/1 .. B/2\n"
            )
            .replace("level L02 at 7000\n", "")
        )
    };
    let said = |s: String| {
        let l = MemLoader([("m.bimowl".to_string(), s)].into());
        let m = load_sources("m.bimowl", &l);
        let p = m.project.unwrap_or_else(|| panic!("{:?}", m.diags));
        let v = warnings(&p, &bimowl_geom::build(&p), &m.origins);
        let v: Vec<String> = v
            .iter()
            .filter(|d| d.message.contains("bending"))
            .map(|d| {
                format!(
                    "{} {} | {}",
                    d.code,
                    d.message,
                    d.hint.as_deref().unwrap_or("")
                )
            })
            .collect();
        v
    };
    let slim = said(src("section 400x800", ""));
    assert_eq!(slim.len(), 1, "{slim:?}");
    assert!(
        slim[0].starts_with("W0518")
            && slim[0].contains("kNm from the columns")
            && slim[0].contains("rule beam bending max … for T"),
        "{slim:?}"
    );
    assert_eq!(said(src("section 1000x2000", "")), Vec::<String>::new());
    assert_eq!(
        said(src("section 400x800", "rule beam bending max 900")),
        Vec::<String>::new()
    );
}

#[test]
fn analytical_column_on_a_beam() {
    let (_, a, down) = frame_of(&transfer(
        "section 500x1000",
        "  column C60 at A/1+(3000,0) as up\n",
    ));
    assert_eq!(a.loose(), Vec::<usize>::new());
    let cut = a
        .members
        .iter()
        .filter(|m| m.name.starts_with("L01/beam/1"));
    assert_eq!(cut.count(), 2);
    same_total(&a, &down);
}

/// A curved bearing wall carries as a straight one, in flat pieces.
#[test]
fn a_curved_wall_carries_its_floor() {
    let src = "building \"T\"
grid x A..C every 6000
grid y 1..2 every 6000
level L00 at 0 use t
level L01 at 3000
type wall W20 thickness 200 material concrete
type slab S20 thickness 200 material concrete
load * live 2
template t
  wall W20 loop A/1 arc 2000 C/1 C/2 A/2 as w
override L01
  slab S20 outline A/1 arc 2000 C/1 C/2 A/2 as top
";
    let (p, path, _) = read(src);
    let of = |name: &str| p.elements.iter().position(|e| e.name == name).unwrap();
    let slab = path.slabs.iter().find(|s| s.slab == of("top")).unwrap();
    assert!(slab.on.contains(&On::Element(of("w.1"))));
    let (_, a, down) = frame_of(src);
    same_total(&a, &down);
    let bent = |s: &&Surface| s.name.starts_with("L00/wall/w.1#");
    assert!(a.surfaces.iter().filter(bent).count() > 5);
    assert_eq!(a.loose(), Vec::<usize>::new());
}

/// A curved beam spans along its arc from post to post and hands over all it carries.
#[test]
fn a_curved_beam_rests_on_its_columns() {
    let src = "building \"T\"
grid x A..C every 6000
grid y 1..2 every 6000
level L00 at 0 use t
level L01 at 3000
type column C40 section 400x400 material concrete
type beam B40 section 400x600 material concrete
type slab S20 thickness 200 material concrete
load * live 2
template t
  column C40 at */*
  column C40 at B/1+(0,-2000) as tip
override L01
  slab S20 outline A/1 arc 2000 C/1 C/2 A/2 as top
  beam B40 from A/1 arc 2000 to C/1 as bow
  beam B40 along 2, A, C
";
    let (p, path, _) = read(src);
    let of = |name: &str| p.elements.iter().position(|e| e.name == name).unwrap();
    let ends = &path.beams.iter().find(|b| b.0 == of("bow")).unwrap().1;
    assert!(ends.iter().all(|on| !on.is_empty()));
    let g = bimowl_geom::build(&p);
    let all = check(&p, &g, &path, &take_down(&p, &g));
    let bow = all.iter().find(|c| c.element == of("bow")).unwrap();
    // r = 10 m, half the arc is 6435 mm, less half a column at each end
    assert!((bow.from - 6035.0).abs() < 80.0, "{}", bow.from);
    let (_, a, down) = frame_of(src);
    same_total(&a, &down);
    assert_eq!(a.loose(), Vec::<usize>::new());
    let bent = a.members.iter().filter(|m| m.name.contains("/bow#"));
    assert!(bent.count() > 5);
}

/// A leaning column carries what its head is under and hands it over at its foot.
#[test]
fn a_leaning_column_leads_loads_to_its_foot() {
    let model = |lean: &str, foot: &str| {
        format!(
            "building \"T\"
grid x A..B every 6000
grid y 1..2 every 6000
level L00 at 0
level L01 at 3000
level L02 at 6000
type column C40 section 400x400 material concrete
type beam B40 section 400x600 material concrete
type slab S20 thickness 200 material concrete
load * live 2
override L00
  column C40 at {foot}
  column C40 at */2 as back
override L01
  column C40 at A..B/1+(0,1000) lean {lean} south as front
  column C40 at */2 as back
override L02
  slab S20 outline A/1 B/1 B/2 A/2 as top
  beam B40 along 1, 2, A, B
"
        )
    };
    let src = model("1000", "A..B/1+(0,1000)");
    let (p, path, warnings) = read(&src);
    assert!(warnings.is_empty(), "{warnings:?}");
    let g = bimowl_geom::build(&p);
    let down = take_down_on(&p, &g, &path);
    let all = check(&p, &g, &path, &down);
    let push = all.iter().find(|c| c.measure == "push").unwrap();
    assert!((push.value - 1.0 / 3.0).abs() < 1e-9);
    let foot = down.feet.iter().find(|f| f.element == push.element);
    assert!((push.from - foot.unwrap().load.sum() / 3.0).abs() < 1e-6);
    let (_, a, down) = frame_of(&src);
    same_total(&a, &down);
    assert_eq!(a.loose(), Vec::<usize>::new());
    // nothing under the foot, and a head beside the beams
    let (_, _, w) = read(&model("1000", "A..B/1"));
    assert!(w.iter().any(|d| d.contains("W0504")), "{w:?}");
    let (_, _, w) = read(&model("400", "A..B/1+(0,1000)"));
    assert!(w.iter().any(|d| d.contains("W0515")), "{w:?}");
}

/// A gable roof rests on the walls under its eaves and on the gable walls; a wall that ends below
/// it carries nothing.
#[test]
fn a_roof_rests_on_what_reaches_it() {
    let model = |ridge: &str| {
        format!(
            "building \"T\"
grid x A B at 0 9000
grid y 1..3 every 4000
level L00 at 0
level RF at 3000
type wall W20 thickness 200 material concrete
type slab S20 thickness 200 material concrete
load * live 1
override L00
  wall W20 along 1, 3
  wall W20 along A, B
  wall W20 along 2
override RF
  slab S20 within A/1 .. B/3 fall 50 north south eaves 400 as lid
  wall W20 along A, B under roof
{ridge}"
        )
    };
    let on = |src: &str| {
        let (p, path, w) = read(src);
        let names: Vec<String> = path.slabs[0]
            .on
            .iter()
            .map(|x| match x {
                On::Element(i) => p.elements[*i].id().to_string(),
                On::Ground => "ground".into(),
            })
            .collect();
        let (_, a, down) = frame_of(src);
        same_total(&a, &down);
        assert_eq!(a.loose(), Vec::<usize>::new());
        assert!(w.is_empty(), "{w:?}");
        let g = bimowl_geom::build(&p);
        let all = check(&p, &g, &path, &down);
        let span = all.iter().find(|c| c.measure == "span/thickness");
        (names.join(" "), span.unwrap().from)
    };
    let (open, w) = on(&model(""));
    assert!(!open.contains("L00/wall/2.A-B"), "{open}");
    assert!(open.contains("L00/wall/1.A-B") && open.contains("RF/wall/A.1-3"));
    // from wall to wall, and half of that with one under the ridge
    assert!((w - 7800.0).abs() < 200.0, "{w}");
    let (held, w) = on(&model("  wall W20 along 2 under roof\n"));
    assert!(held.contains("RF/wall/2.A-B"), "{held}");
    assert!((w - 3800.0).abs() < 200.0, "{w}");
}

/// A basement under columns A to C, a floor beyond it.
const HALF: &str = "building \"h\"\ngrid x A..E every 6000\ngrid y 1..3 every 6000\n\
    level B1 at -3300 use cellar\nlevel L00 at 0 use floor\nlevel L01 at 3300 use roof\n\
    type wall W thickness 250 material concrete\ntype slab S thickness 250 material concrete\n\
    type column C section 400x400 material concrete\n\
    template cellar\n  slab S within A/1 .. C/3\n  wall W loop A/1 C/1 C/3 A/3 as cellar\n  \
    column C at B/2\n\
    template floor\n  slab S within A/1 .. E/3\n  column C at */*\n\
    template roof\n  slab S within A/1 .. E/3\n  wall W loop A/1 E/1 E/3 A/3 height 900 as rail\n";

#[test]
fn beside_a_basement_is_ground() {
    let (p, way, found) = read(HALF);
    assert_eq!(found, Vec::<String>::new());
    let on = |id: &str| {
        let i = p.elements.iter().position(|e| e.id().to_string() == id);
        &way.columns.iter().find(|c| Some(c.0) == i).unwrap().1
    };
    assert_eq!(on("L00/column/D-2"), &[On::Ground]);
    assert_ne!(on("L00/column/B-2"), &[On::Ground]);
    let t = take_down(&p, &bimowl_geom::build(&p));
    let down: f64 = t
        .feet
        .iter()
        .filter(|f| f.on_ground)
        .map(|f| f.load.sum())
        .sum();
    assert!(
        (down / t.total.sum() - 1.0).abs() < 1e-6,
        "{down} {}",
        t.total.sum()
    );
    assert!(t.lost.sum() < 1e-9);
    // over the basement a column needs one below
    let found = read(&HALF.replace("  column C at B/2\n", "")).2;
    assert!(
        found[0].starts_with("W0504 column L00/column/B-2"),
        "{found:?}"
    );
}

#[test]
fn a_skylight_and_a_parapet_lie_on_the_floor() {
    let roof = "  slab S within A/1 .. E/3\n  wall";
    let lid = |by: &str| {
        let more = format!(
            "  slab S within A/1 .. E/3 as top\n  void within B/1+(1000,1000) .. D/3+(-1000,-1000) \
             in top as hole\n  slab S within B/1+({by},{by}) .. D/3+(-{by},-{by}) fall 20 north south east west as lid\n  wall"
        );
        read(
            &HALF
                .replace(roof, &more)
                .replace("column C at */*", "column C at */1, */3"),
        )
        .2
    };
    let has = |f: &[String]| f.iter().any(|x| x.contains("slab L01/slab/lid"));
    assert!(!has(&lid("800")), "{:?}", lid("800"));
    assert!(has(&lid("3500")), "{:?}", lid("3500"));
}

/// Four columns under a roof of 6 x 6 m: a quarter each of 36 m2 x (0.2 m x 25 + 2 + 1), and the
/// column; on 1.0 m2 of pad.
#[test]
fn a_pad_presses_the_soil_with_what_it_carries() {
    let src = |more: &str| {
        format!(
            "building \"P\"\ngrid x A..B every 6000\ngrid y 1..2 every 6000\nlevel L00 at 0 use low\n\
             level RF at 3000 use top\ntype column C40 section 400x400 material concrete\n\
             type slab S20 thickness 200 material concrete\n\
             type footing P10 size 1000x1000 thickness 500 material concrete\n\
             load * live 1.0 dead 2.0\n{more}\ntemplate top\n  slab S20 within A/1 .. B/2\n"
        )
    };
    let all = |more: &str| {
        let l = MemLoader([("m.bimowl".to_string(), src(more))].into());
        let loaded = load_sources("m.bimowl", &l);
        let p = loaded.project.expect("resolves");
        let g = bimowl_geom::build(&p);
        let found = warnings(&p, &g, &loaded.origins);
        let found: Vec<String> = found
            .iter()
            .filter(|d| d.code.starts_with("W055"))
            .map(|d| {
                format!(
                    "{} {} | {}",
                    d.code,
                    d.message,
                    d.hint.as_deref().unwrap_or("")
                )
            })
            .collect();
        let down = take_down(&p, &g);
        (pressed(&p, &g, &down), found)
    };
    let low = "template low\n  column C40 at */*\n  footing P10 under column *";
    let (pads, quiet) = all(low);
    let t = 9.81e-3;
    let above = 9.0 * (0.2 * 2500.0 * t + 3.0) + 0.16 * 3.0 * 2500.0 * t;
    let own = 0.5 * 2500.0 * t;
    assert_eq!(pads.len(), 4);
    for x in &pads {
        // the roof goes over the head of the column
        assert!(
            (x.pressure() / (above + own) - 1.0).abs() < 0.01,
            "{x:?} {above} {own}"
        );
    }
    assert_eq!(quiet, Vec::<String>::new());
    let (_, hard) = all(&format!("rule footing pressure max 50\n{low}"));
    assert_eq!(hard.len(), 1, "{hard:?}");
    // 82.9 kN over 50 less 12.3 kN/m2 for the pad itself: 2.2 m2
    assert!(hard[0].contains("kN/m2, max 50"), "{hard:?}");
    assert!(hard[0].contains("try size 1500x1500"), "{hard:?}");
    let (_, bare) = all("template low\n  column C40 at */*\n  footing P10 under column A-1");
    assert_eq!(bare.len(), 1, "{bare:?}");
    assert!(bare[0].starts_with("W0551"), "{bare:?}");
}

/// tests/fixtures/halfcellar, by hand. The cellar's strips lie 3300 + 250 + 400 = 3950 down, the
/// pads along D 1500: 2450 higher, with 6000 - 450 - 900 = 4650 between their edges, 53 %. The pads
/// are 1.8 x 1.8 x 0.5 with a round stem of 450 from -1000 up to the floor at -250.
#[test]
fn footings_go_down_beside_a_cellar() {
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/halfcellar"
    );
    let src = std::fs::read_to_string(format!("{dir}/main.bimowl")).unwrap();
    let all = |src: &str| {
        let l = MemLoader([("m.bimowl".to_string(), src.to_string())].into());
        let loaded = load_sources("m.bimowl", &l);
        let p = loaded
            .project
            .unwrap_or_else(|| panic!("{:?}", loaded.diags));
        let g = bimowl_geom::build(&p);
        let found: Vec<String> = warnings(&p, &g, &loaded.origins)
            .iter()
            .map(|d| {
                format!(
                    "{} {} | {}",
                    d.code,
                    d.message,
                    d.hint.as_deref().unwrap_or("")
                )
            })
            .collect();
        (p, g, found)
    };
    let (p, g, found) = all(&src);
    assert_eq!(found, Vec::<String>::new());
    let of = |id: &str| p.elements.iter().position(|e| e.id().to_string() == id);
    // over the cellar nothing on L00 has a footing of its own
    assert_eq!(of("L00/footing/B-2"), None);
    assert_eq!(of("L00/footing/C-1"), None);
    let d = of("L00/footing/D-2").unwrap();
    let heights: Vec<_> = g.items[d].solids.iter().map(|s| (s.z0, s.z1)).collect();
    assert_eq!(heights, [(-1500.0, -1000.0), (-1000.0, -250.0)]);
    let stem = std::f64::consts::PI * 0.225 * 0.225 * 0.75;
    let volume = g.items[d].net_volume() / 1e9;
    assert!((volume - (1.62 + stem)).abs() < 1e-6, "{volume}");
    let down = take_down(&p, &g);
    let pads = pressed(&p, &g, &down);
    let pad = pads.iter().find(|x| x.footing == d).unwrap();
    assert!((pad.area - 3.24).abs() < 1e-9, "{pad:?}");
    let beside = soil::steps(&p, &g);
    let b = beside.iter().find(|b| b.upper == d).unwrap();
    assert!(
        (b.drop - 2450.0).abs() < 0.1 && (b.away - 4650.0).abs() < 0.1,
        "{b:?}"
    );
    // the strip is 400 thick, with a wall of 250 on it from -500 up, 12 m long
    let e = of("L00/footing/E.1-3").unwrap();
    let zs: Vec<_> = g.items[e].solids.iter().map(|s| (s.z0, s.z1)).collect();
    assert_eq!(zs, [(-900.0, -500.0), (-500.0, -250.0)]);

    // right under the floor: 3200 above, 69 %; 3200 - 0.58 x 4650 = 503 deeper than 750
    let near = src.replace(" deep 1500", "");
    let (_, _, found) = all(&near);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].starts_with("W0558") && found[0].contains("69 %"),
        "{found:?}"
    );
    assert!(found[0].contains("deep 1300"), "{found:?}");
    assert_eq!(
        all(&format!("{near}rule footing slope max 100\n")).2.len(),
        0
    );
}

/// An inner column of 400 under a floor of 250, bays of 6 x 6 m: 36 m2 x (0.25 m x 24.5 + 3.5) =
/// 347 kN, 210 of depth, a line of 4 x 400 + 4 pi x 210 around it, 1.15 for uneven spans.
#[test]
fn a_flat_floor_is_punched_by_its_columns() {
    let src = HALF.to_string() + "load * live 2.0 dead 1.5\n";
    let l = MemLoader([("m.bimowl".to_string(), src)].into());
    let p = load_sources("m.bimowl", &l).project.unwrap();
    let g = bimowl_geom::build(&p);
    let way = path(&p, &g);
    let down = take_down_on(&p, &g, &way);
    let at = |id: &str| {
        let i = p.elements.iter().position(|e| e.id().to_string() == id);
        let all = check(&p, &g, &way, &down);
        let hit = all.iter().find(|c| c.measure == "punching" && c.by == i);
        hit.map(|c| c.value)
    };
    let load = 36.0 * (0.25 * 2500.0 * 9.81e-3 + 3.5);
    let round = 1600.0 + 4.0 * std::f64::consts::PI * 210.0;
    let hand = 1.15 * load * 1000.0 / (round * 210.0);
    let inner = at("L00/column/C-2").unwrap();
    assert!((inner / hand - 1.0).abs() < 0.01, "{inner} {hand}");
    // at a corner a quarter of the line holds, for a quarter of the floor, with 1.5
    let corner = at("L00/column/A-1").unwrap();
    assert!(
        (corner / (hand * 1.5 / 1.15) - 1.0).abs() < 0.06,
        "{corner} {hand}"
    );
    // beams take the floor
    let beams = HALF
        .replace("template roof\n", "template roof\n  beam B along *\n")
        .replace(
            "type wall W ",
            "type beam B section 300x600 material concrete\ntype wall W ",
        );
    let l = MemLoader([("m.bimowl".to_string(), beams)].into());
    let p = load_sources("m.bimowl", &l).project.unwrap();
    let g = bimowl_geom::build(&p);
    let way = path(&p, &g);
    let all = check(&p, &g, &way, &take_down_on(&p, &g, &way));
    assert!(
        !all.iter()
            .any(|c| c.measure == "punching" && p.elements[c.element].level == "L01")
    );
}

/// A slope in three steps: each part stands on the ground of its own step.
#[test]
fn every_step_of_a_slope_is_ground() {
    let src = "building \"s\"\ngrid x A..D every 6000\ngrid y 1..2 every 6000\n\
        level S2 at -3000 use low\nlevel S1 at -1500 use mid\nlevel L00 at 0 use top\nlevel RF at 3000 use roof\n\
        type slab S thickness 200 material concrete\ntype column C section 400x400 material concrete\n\
        type wall W thickness 200 material concrete\n\
        type footing P size 1500x1500 thickness 500 material concrete\n\
        template low\n  slab S within C/1 .. D/2\n  wall W along C height 1400\n  \
        column C at D/* height 5800\n  footing P under column *\n\
        template mid\n  slab S within B/1 .. C/2\n  wall W along B height 1400\n  \
        column C at B/*+(3000,0) height 4300\n  footing P under column * deep 1500\n\
        template top\n  slab S within A/1 .. B/2\n  column C at A/* height 2800\n  footing P under column *\n\
        template roof\n  slab S within A/1 .. D/2\n";
    let (_, way, found) = read(src);
    assert_eq!(found, Vec::<String>::new());
    assert!(
        way.columns.iter().all(|c| c.1 == [On::Ground]),
        "{:?}",
        way.columns
    );
}

/// A floor of 6 x 6 m on a raft of 7 x 7: 36 m2 x (0.2 m x 24.5 + 2 + 1) more on the soil.
#[test]
fn the_floor_on_a_raft_presses_the_soil_too() {
    let src = "building \"r\"\ngrid x A..B every 6000\ngrid y 1..2 every 6000\nlevel L00 at 0 use low\n\
        level RF at 3000 use top\ntype column C section 400x400 material concrete\n\
        type slab S thickness 200 material concrete\ntype footing R thickness 500 material concrete\n\
        load * live 1.0 dead 2.0\ntemplate low\n  slab S within A/1 .. B/2\n  column C at */*\n  \
        footing R within A/1 .. B/2 margin 500 as raft\ntemplate top\n  slab S within A/1 .. B/2\n";
    let l = MemLoader([("m.bimowl".to_string(), src.to_string())].into());
    let p = load_sources("m.bimowl", &l).project.unwrap();
    let g = bimowl_geom::build(&p);
    let all = pressed(&p, &g, &take_down(&p, &g));
    let hand = 36.0 * (0.2 * 2500.0 * 9.81e-3 + 3.0);
    assert!((all[0].floor - hand).abs() < 1e-6, "{all:?} {hand}");
    assert!((all[0].area - 49.0).abs() < 1e-9);
}

/// Two halves of a house a storey apart on ground that falls: the upper one stands on it as well.
#[test]
fn a_house_steps_down_a_slope() {
    let on = |site: &str| {
        let src = format!(
            "{site}\ngrid x A..B every 5000\ngrid y 1..3 every 5000\nlevel L00 at 0\nlevel L01 at 3000\nlevel L02 at 6000\n\
             type slab S thickness 200 material concrete\ntype wall W thickness 200 material concrete\n\
             override L00\n  slab S within A/1 .. B/2 as low\n  wall W along A, B from 1 to 2\n\
             override L01\n  slab S within A/2 .. B/3 as high\n  wall W along A, B from 2 to 3\n"
        );
        let (p, path, _) = read(&src);
        let i = p.elements.iter().position(|e| e.name == "high").unwrap();
        path.slabs.iter().find(|s| s.slab == i).unwrap().on.clone()
    };
    // 3 m on 20 m of plot: level with the upper floor at the axis 3, 750 under it at the axis 2
    assert_eq!(
        on("site ground 5000 at 3000 falls 3000 south"),
        [On::Ground]
    );
    assert_ne!(on("site ground 5000"), [On::Ground]);
}

#[test]
fn a_tank_weighs_what_it_keeps() {
    let own = |tank: &str| {
        let src = format!(
            "building \"T\"\ngrid x A B at 0 6000\ngrid y 1 2 at 0 6000\nlevel L00 at 0\nlevel L01 at 3000\nlevel L02 at 6000\n\
             type column C40 section 400x400 material concrete\ntype slab S20 thickness 200 material concrete\n\
             type piece T shape tank size 1200x1200 height 1700 litres 2000\n\
             override L00\n  column C40 at */*\noverride L01\n  slab S20 within A/1 .. B/2\n  space plant within A/1 .. B/2 as plant\n{tank}"
        );
        let l = MemLoader([("m.bimowl".to_string(), src)].into());
        let r = load_sources("m.bimowl", &l);
        let p = r.project.unwrap_or_else(|| panic!("{:?}", r.diags));
        let t = loads::take_down(&p, &bimowl_geom::build(&p));
        t.total.own
    };
    let more = own("  furnish plant: T on north\n") - own("");
    assert!((more - 2000.0 * 9.81e-3).abs() < 0.01, "{more}");
}

#[test]
fn a_slab_on_light_walls() {
    let model = |wall: &str| {
        format!(
            "building \"T\"\ngrid x A B at 0 5000\ngrid y 1 2 at 0 4000\nlevel L at 0\nlevel R at 3000\n\
             type wall W {wall}\ntype slab S thickness 180 material concrete\noverride L\n  slab S within A/1 .. B/2\n  \
             wall W loop A/1 .. B/2 as out\n  space living within A/1 .. B/2\noverride R\n  slab S within A/1 .. B/2\n"
        )
    };
    let codes = |wall: &str| read(&model(wall)).2;
    assert!(codes("thickness 200 material masonry").is_empty());
    assert!(codes("thickness 120 material timber").is_empty());
    assert!(codes("layers board 15, stud 160 wool, board 15 bears").is_empty());
    for no in [
        "thickness 200 material masonry bears no",
        "layers board 15, stud 160 wool, board 15",
    ] {
        assert!(codes(no)[0].starts_with("W0634"), "{no}");
    }
    // walls that carry on a storey of partitions: neither they nor the floor stand on the ground
    let two = "building \"B\"\ngrid x A B at 0 5000\ngrid y 1 2 at 0 4000\nlevel L0 at 0\nlevel L1 at 3000\nlevel R at 6000\n\
               type wall P layers board 15, stud 100 wool, board 15\ntype wall W thickness 120 material timber\n\
               type slab S thickness 180 material timber\n\
               override L0\n  wall P loop A/1 .. B/2 as out\n\
               override L1\n  slab S within A/1 .. B/2\n  wall W loop A/1 .. B/2 as out\n\
               override R\n  slab S within A/1 .. B/2\n";
    let said = read(two).2;
    assert!(
        said.len() == 2 && said[0].starts_with("W0516") && said[1].starts_with("W0517"),
        "{said:?}"
    );
    let said = codes("thickness 100 material gypsum");
    assert!(
        said.len() == 1 && said[0].contains("W0634 nothing carries slab R/"),
        "{said:?}"
    );
}

/// A room of 7 x 5 m under a floor of timber, its walls of timber or masonry.
#[test]
fn sizes_of_timber() {
    let found = |wall: &str, slab: &str, more: &str| {
        let src = format!(
            "building \"T\"\ngrid x A B at 0 7000\ngrid y 1 2 at 0 5600\nlevels L0..L2 from 0 step 3000 use t\n\
             level R at 9000 use r\ntype wall W {wall}\ntype slab S {slab}\nload * live 2 dead 1\n{more}\ntemplate t\n  \
             slab S within A/1 .. B/2\n  wall W loop A/1 .. B/2 as out\n  space living within A/1 .. B/2\n\
             template r\n  slab S within A/1 .. B/2\n"
        );
        let l = MemLoader([("m.bimowl".to_string(), src)].into());
        let loaded = load_sources("m.bimowl", &l);
        let p = loaded
            .project
            .unwrap_or_else(|| panic!("{:?}", loaded.diags));
        let all = warnings(&p, &bimowl_geom::build(&p), &loaded.origins);
        all.iter()
            .map(|d| d.to_string())
            .collect::<Vec<_>>()
            .join("\n")
    };
    let sound = (
        "thickness 140 material timber",
        "thickness 220 material timber",
    );
    assert_eq!(found(sound.0, sound.1, ""), "");
    let thin = found("layers wool 160, timber 40, board 15", sound.1, "");
    assert!(
        thin.contains("height/thickness 75.0, max 25 (3.0 m high)")
            && thin.contains("try timber 120"),
        "{thin}"
    );
    let thin = found(sound.0, "thickness 160 material wood", "");
    assert!(
        thin.contains("span/thickness") && thin.contains("max 28"),
        "{thin}"
    );
    // a rule for all is meant for concrete: it only makes this tighter
    assert_eq!(
        found(sound.0, sound.1, "rule slab span/thickness max 40"),
        ""
    );
    assert!(found(sound.0, sound.1, "rule slab span/thickness max 20").contains("max 20"));
    assert_eq!(
        found(
            sound.0,
            "thickness 160 material wood",
            "rule slab span/thickness max 40 for S"
        ),
        ""
    );
    // a post on a terrace takes nothing from the walls, and glued timber is timber
    let post =
        "template p\n  column P at A/1+(-3000,0)\ntype column P section 120x120 material glulam";
    let found_with = |wall: &str| found(wall, "thickness 220 material clt", post);
    assert_eq!(found_with(sound.0), "");
    assert_eq!(found_with("thickness 140 material clt"), "");
    // studs: as thick as their layer, and their timber is a tenth of it
    let studs = |of: &str| {
        found(
            &format!("layers board 15, stud {of} wool, board 15 bears"),
            sound.1,
            "",
        )
    };
    assert_eq!(studs("160 timber"), "");
    assert!(studs("75").contains("height/thickness 40.0, max 25"));
    // three floors of 7 m on one tenth of 120 mm: what it takes is in the stress
    let strict = found(
        "layers board 15, stud 120 timber wool, board 15 bears",
        sound.1,
        "rule wall stress max 0.5 for W",
    );
    assert!(
        strict.contains("stress") && !strict.contains("height"),
        "{strict}"
    );
    assert_eq!(studs("120 steel"), "");
    let brick = found("thickness 100 material masonry", sound.1, "");
    assert!(brick.contains("height/thickness 30.0, max 27"), "{brick}");
    let own = "rule wall height/thickness max 31 for W";
    assert_eq!(found("thickness 100 material masonry", sound.1, own), "");
}

/// A partition that would halve the span of a slab is named where the slab is slim.
#[test]
fn a_partition_under_a_slim_slab_is_named() {
    let src = |wall: &str| {
        format!(
            "grid x A..C every 5000\ngrid y 1..2 every 9000\nlevel L0 at 0\nlevel L1 at 3000\n\
             type wall W thickness 250 material concrete\ntype wall P thickness 100 material gypsum\n\
             type slab S thickness 200 material concrete\n\
             override L0\n  wall W loop A/1 .. C/2 as out\n  {wall}\noverride L1\n  slab S within A/1 .. C/2\n"
        )
    };
    let hints = |s: &str| {
        let l = MemLoader([("m.bimowl".to_string(), s.to_string())].into());
        let m = load_sources("m.bimowl", &l);
        let p = m.project.unwrap_or_else(|| panic!("{:?}", m.diags));
        let all = warnings(&p, &bimowl_geom::build(&p), &m.origins);
        let slim = all.into_iter().filter(|d| d.code == "W0518");
        slim.filter_map(|d| d.hint).collect::<Vec<_>>()
    };
    let named = |h: &[String]| {
        h.iter()
            .any(|t| t.contains("wall L0/wall/B.1-2 under it carries nothing as P"))
    };
    assert!(named(&hints(&src("wall P along B"))));
    assert!(!named(&hints(&src(
        "wall P from B/1 to B/1+(0,2000) as short"
    ))));
    assert!(hints(&src("wall W along B")).is_empty());
}
