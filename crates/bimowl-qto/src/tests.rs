// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Hand-computed quantities of the house example.

use super::*;
use bimowl_core::resolve::{FsLoader, MemLoader, load};

fn house() -> (Project, Takeoff) {
    let path = format!(
        "{}/../../examples/house/main.bimowl",
        env!("CARGO_MANIFEST_DIR")
    );
    let (p, d) = load(&path, &FsLoader);
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let t = takeoff(&p, &bimowl_geom::build(&p));
    (p, t)
}

fn row<'a>(t: &'a Takeoff, id: &str) -> &'a Row {
    t.rows.iter().find(|r| r.id.as_str() == id).unwrap()
}

fn close(a: Option<f64>, b: f64) {
    let a = a.unwrap();
    assert!((a - b).abs() < 1e-6, "{a} != {b}");
}

#[test]
fn facade_wall_quantities() {
    let (_, t) = house();
    let w = row(&t, "L00/wall/1.A-C");
    // 9000 + 2 x 150 at the L corners, 2.9 high, door 1.0x2.2 and window 1.2x1.4
    close(w.get(Measure::Length), 9.3);
    close(w.get(Measure::Height), 2.9);
    close(w.get(Measure::GrossSideArea), 9.3 * 2.9);
    close(w.get(Measure::NetSideArea), 9.3 * 2.9 - 2.2 - 1.68);
    close(w.get(Measure::Volume), (9.3 * 2.9 - 2.2 - 1.68) * 0.3);
    assert_eq!(w.type_name, "W30");
}

#[test]
fn slab_with_stair_void() {
    let (_, t) = house();
    let s = row(&t, "L01/slab/A-1.C-3");
    close(s.get(Measure::Area), 9.0 * 8.0 - 3.24 * 2.0);
    close(s.get(Measure::Perimeter), 34.0);
    close(s.get(Measure::Volume), (9.0 * 8.0 - 3.24 * 2.0) * 0.2);
}

#[test]
fn a_room_counts_with_its_flat() {
    let src = "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\n\
               region flat within A/1 .. B/2\ntemplate t\n  space flat within flat\n  \
               rooms in flat along x: bath 2000, hall rest\n";
    let l = bimowl_core::resolve::MemLoader([("m".to_string(), src.to_string())].into());
    let (p, d) = bimowl_core::resolve::load("m", &l);
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let t = takeoff(&p, &bimowl_geom::build(&p));
    let area = |hit: &dyn Fn(&Row) -> bool| -> f64 {
        t.outer(hit).filter_map(|r| r.get(Measure::Area)).sum()
    };
    close(Some(area(&|r| r.kind == Kind::Space)), 30.0);
    close(Some(area(&|r| r.type_name == "bath")), 10.0);
}

#[test]
fn totals_are_sums_of_rows() {
    let (p, t) = house();
    let by_type = t.by_type();
    let walls: f64 = t
        .rows
        .iter()
        .filter(|r| r.kind == Kind::Wall)
        .map(|r| r.get(Measure::Volume).unwrap())
        .sum();
    let typed: f64 = by_type
        .iter()
        .filter(|((k, _), _)| *k == Kind::Wall)
        .map(|(_, v)| v.q[&Measure::Volume])
        .sum();
    assert!((walls - typed).abs() < 1e-9);
    let n: usize = t.by_level(&p).iter().map(|(_, v)| v.elements).sum();
    assert_eq!(n, p.elements.len());
    // heights are not summed
    assert!(
        by_type
            .iter()
            .all(|(_, v)| !v.q.contains_key(&Measure::Height))
    );
    // doors: area by type
    let d100 = by_type
        .iter()
        .find(|((k, n), _)| *k == Kind::Door && n == "D100")
        .unwrap();
    let per = d100.1.q[&Measure::Area] / d100.1.q[&Measure::Count];
    assert!((per - 2.2).abs() < 1e-9);
}

/// Summary of a model given as text.
fn summed(src: &str) -> crate::summary::Summary {
    let l = bimowl_core::resolve::MemLoader([("m".to_string(), src.to_string())].into());
    let (p, d) = bimowl_core::resolve::load("m", &l);
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let g = bimowl_geom::build(&p);
    crate::summary::summary(&p, &g, &takeoff(&p, &g))
}

#[test]
fn facade_is_the_outside_above_ground() {
    let s = summed(
        "grid x A..C every 6000\ngrid y 1..2 every 5000\ntype wall W thickness 200 material concrete\n\
         type slab S thickness 200 material concrete\nlevel B at -3000 use t\nlevel L at 0 use t\n\
         level R at 3000 use r\nregion all within A/1 .. C/2\ntemplate r\n  slab S within all\n\
         template t\n  slab S within all\n  wall W loop all\n  wall W along B from 1 to 2\n  \
         space office within A/1 .. B/2\n",
    );
    // the basement and the wall between two rooms are not facade; the roof is not a floor
    close(Some(s.facade), 2.0 * (12.0 + 5.0) * 3.0);
    close(Some(s.gross), 2.0 * 60.0);
    close(Some(s.net), 2.0 * 30.0);
    assert_eq!(s.levels, 3);
}

#[test]
fn massing_side_by_side_has_no_facade_between() {
    let s = summed(
        "grid x A..C every 6000\ngrid y 1..2 every 5000\nlevel L at 0\nlevel R at 4000\n\
         massing shop within A/1 .. B/2 level L\nmassing office within B/1 .. C/2 level L\n",
    );
    close(Some(s.facade), 2.0 * (12.0 + 5.0) * 4.0);
    close(Some(s.gross), 60.0);
    close(Some(s.net), 0.0);
}

#[test]
fn a_balcony_is_not_floor_and_hides_no_facade() {
    let src = |balcony: &str| {
        format!(
            "grid x A..B every 6000\ngrid y 1..2 every 5000\ntype wall W thickness 200 material concrete\n\
             type slab S thickness 200 material concrete\ntype slab P thickness 150 material concrete\n\
             level L at 0 use t\nlevel R at 3000 use r\nregion all within A/1 .. B/2\n\
             template r\n  slab S within all\ntemplate t\n  slab S within all\n  wall W loop all\n{balcony}"
        )
    };
    let (plain, with) = (
        summed(&src("")),
        summed(&src("  balcony P on 1 between A and B depth 1500\n")),
    );
    assert_eq!((plain.gross, plain.facade), (with.gross, with.facade));
    // 1500 from the outer face of the wall, which is 100 beyond the axis
    close(Some(with.balcony), 6.0 * 1.6);
}

#[test]
fn a_curtain_wall_counts_its_glass_and_mullions() {
    // 12 m on three axes, 3 m high, panels of 1500 at most, a door 1000 x 2100
    let src = "grid x A..C every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\n\
               type wall W thickness 150 material glass mullion 50 every 1500 spandrel 600\n\
               level R at 3000 use r\ntemplate r\ntemplate t\n  wall W along 1\n";
    let l = MemLoader([("m.bimowl".to_string(), src.to_string())].into());
    let p = load("m.bimowl", &l).0.unwrap();
    let t = takeoff(&p, &bimowl_geom::build(&p));
    let w = &t.rows[0];
    // each half: 25 at the end, 4 panels to the axis; 9 mullions in all, 8 panels between them
    let clear = 12.0 - 9.0 * 0.05;
    // foot transom, transom under the spandrel, head transom
    close(w.get(Measure::GlassArea), clear * (3.0 - 0.6 - 2.0 * 0.05));
    close(w.get(Measure::MullionLength), 9.0 * 3.0 + 3.0 * clear);
    close(w.get(Measure::GrossSideArea), 12.0 * 3.0);
}

/// A room of 6 x 5 m between centre lines, walls of 315 mm, slab of 260 mm above.
const LAYERED: &str = "building \"L\"\ngrid x A..B every 6000\ngrid y 1..2 every 5000\n\
    level L00 at 0 use t\nlevel RF at 3260 use r\n\
    type wall W layers render 20, wool 80, masonry 200, plaster 15\n\
    type slab S layers tile 10, screed 50, concrete 200\n\
    type door D size 1000x2100\n\
    finish bath floor stone walls tile skirting wood ceiling board drop 500\n\
    template t\n  slab S within A/1 .. B/2\n  wall W along *\n  door D on 1 between A and B\n  \
    space bath within A/1 .. B/2\n\
    template r\n  slab S within A/1 .. B/2\n";

#[test]
fn layers_and_finishes_by_hand() {
    let l = MemLoader([("t.bimowl".to_string(), LAYERED.to_string())].into());
    let (p, d) = load("t.bimowl", &l);
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let t = takeoff(&p, &bimowl_geom::build(&p));
    // the core is what the wall and the slab are made of
    let w = row(&t, "L00/wall/1.A-B");
    let net = w.get(Measure::NetSideArea).unwrap();
    assert_eq!(w.material, "masonry");
    close(w.get(Measure::Volume), net * 0.315);
    close(w.get(Measure::CoreVolume), net * 0.2);
    close(
        row(&t, "L00/slab/A-1.B-2").of_material(Measure::Volume),
        30.0 * 0.2,
    );
    let on = |id: &str, face: Face, material: &str| {
        let hit =
            |r: &&(Face, Row)| r.0 == face && r.1.id.as_str() == id && r.1.material == material;
        t.layers.iter().find(hit).map(|r| r.1.clone())
    };
    let wool = on("L00/wall/1.A-B", Face::Wall, "wool").unwrap();
    close(wool.get(Measure::Area), net);
    close(wool.get(Measure::Volume), net * 0.08);
    assert_eq!(on("L00/wall/1.A-B", Face::Wall, "masonry"), None);
    let screed = on("L00/slab/A-1.B-2", Face::Slab, "screed").unwrap();
    close(screed.get(Measure::Volume), 30.0 * 0.05);
    let room = "L00/space/A-1.B-2";
    close(
        on(room, Face::Floor, "stone").unwrap().get(Measure::Area),
        30.0,
    );
    close(
        on(room, Face::Ceiling, "board").unwrap().get(Measure::Area),
        30.0,
    );
    // a border of 600 from the faces of the walls hangs 200 lower: its upright edge comes on top
    let src = LAYERED.replace("drop 500", "drop 500 border 600 drop 700");
    let l = MemLoader([("t.bimowl".to_string(), src)].into());
    let edged = load("t.bimowl", &l).0.unwrap();
    let edged = takeoff(&edged, &bimowl_geom::build(&edged));
    let board = edged.layers.iter().find(|r| r.0 == Face::Ceiling).unwrap();
    let edge = 2.0 * (5.685 - 1.2 + 4.685 - 1.2) * 0.2;
    close(board.1.get(Measure::Area), 30.0 + edge);
    // with light: the field goes 120 on over the trough, whose back is as high as the edge and whose lip is
    // half of that
    let src = LAYERED.replace("drop 500", "drop 500 border 600 drop 700 cove");
    let l = MemLoader([("t.bimowl".to_string(), src)].into());
    let lit = load("t.bimowl", &l).0.unwrap();
    let lit = takeoff(&lit, &bimowl_geom::build(&lit));
    let of = |what: &str| {
        let mut all = lit.layers.iter();
        all.find(|r| r.0 == Face::Ceiling && r.1.material == what)
            .unwrap()
    };
    let round = |d: f64| 2.0 * (5.685 - 2.0 * d + 4.685 - 2.0 * d);
    let trough = (5.685 - 0.96) * (4.685 - 0.96) - (5.685 - 1.2) * (4.685 - 1.2);
    let upright = round(0.48) * 0.2 + round(0.6) * 0.1;
    close(of("board").1.get(Measure::Area), 30.0 + trough + upright);
    close(of("light-strip").1.get(Measure::Length), round(0.48));
    // 3260 less the slab above and the drop; the four faces inside less the door
    let high = 3.26 - 0.26 - 0.5;
    let tile = on(room, Face::Walls, "tile").unwrap();
    close(tile.get(Measure::Area), 2.0 * (5.685 + 4.685) * high - 2.1);
    let foot = on(room, Face::Skirting, "wood").unwrap();
    close(foot.get(Measure::Length), 2.0 * (5.685 + 4.685) - 1.0);
    assert_eq!(foot.get(Measure::Area), None);
}

#[test]
fn studs_carry_their_fill_and_sheets_add_up() {
    let src = LAYERED.replace(
        "render 20, wool 80, masonry 200, plaster 15",
        "board 12.5 x2, stud 75 wool, board 12.5",
    );
    let l = MemLoader([("t.bimowl".to_string(), src)].into());
    let (p, d) = load("t.bimowl", &l);
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let t = takeoff(&p, &bimowl_geom::build(&p));
    let w = row(&t, "L00/wall/A.1-2");
    let net = w.get(Measure::NetSideArea).unwrap();
    let mine: Vec<&Row> = t
        .layers
        .iter()
        .map(|x| &x.1)
        .filter(|r| r.id == w.id)
        .collect();
    assert_eq!(w.material, "stud");
    let [board, wool] = mine[..] else {
        panic!("{mine:?}")
    };
    close(board.get(Measure::Area), net * 3.0);
    close(board.get(Measure::Volume), net * 0.0375);
    close(wool.get(Measure::Volume), net * 0.075);
}

#[test]
fn studs_that_say_what_they_are_of_take_their_part() {
    let of = |word: &str| {
        let made = format!("board 12.5, stud 160 {word} wool, board 12.5");
        let src = LAYERED.replace("render 20, wool 80, masonry 200, plaster 15", &made);
        let p = load(
            "t.bimowl",
            &MemLoader([("t.bimowl".to_string(), src)].into()),
        );
        let p = p.0.unwrap_or_else(|| panic!("{:?}", p.1));
        let t = takeoff(&p, &bimowl_geom::build(&p));
        let id = row(&t, "L00/wall/A.1-2").id.clone();
        let rows = t.layers.iter().filter(|x| x.1.id == id);
        let v = |m: &str| {
            let r = rows.clone().find(|x| x.1.material == m).unwrap();
            r.1.get(Measure::Volume).unwrap()
        };
        v(word) / (v(word) + v("wool"))
    };
    close(Some(of("timber")), 0.15);
    close(Some(of("steel")), 40.0 / 7850.0);
}

#[test]
fn panels_in_a_row_move_on_with_every_storey() {
    let src = "building \"P\"\ngrid x A..C every 6000\ngrid y 1..2 every 5000\n\
               look clear colour \"9ec9e2\" opacity 0.4\nlook dark colour \"2a3a44\" opacity 0.8\n\
               type wall W thickness 150 material glass mullion 50 every 1500 \
               spandrel 600 aluminium panels clear x2, stone, dark x2 shift 1\n\
               level L00 at 0 use t\nlevel L01 at 3000 use t\nlevel RF at 6000 use r\n\
               template r\ntemplate t\n  wall W along 1\n";
    let l = MemLoader([("m.bimowl".to_string(), src.to_string())].into());
    let p = load("m.bimowl", &l).0.unwrap();
    let t = takeoff(&p, &bimowl_geom::build(&p));
    // eight panels a storey, as long as in the test above
    let one = (12.0 - 9.0 * 0.05) / 8.0 * (3.0 - 0.6 - 2.0 * 0.05);
    let area = |level: &str, word: &str| {
        let mut rows = t.layers.iter().filter(|(_, r)| r.level == level);
        let (face, r) = rows.find(|(_, r)| r.material == word).unwrap();
        (*face, r.get(Measure::Area).unwrap() / one)
    };
    // c c s d d c c s, then c s d d c c s d
    for (level, word, face, n) in [
        ("L00", "clear", Face::Glass, 4.0),
        ("L00", "stone", Face::Panel, 2.0),
        ("L00", "dark", Face::Glass, 2.0),
        ("L01", "clear", Face::Glass, 3.0),
        ("L01", "stone", Face::Panel, 2.0),
        ("L01", "dark", Face::Glass, 3.0),
    ] {
        let (f, k) = area(level, word);
        assert_eq!(f, face, "{level} {word}");
        assert!((k - n).abs() < 0.01, "{level} {word}: {k}");
    }
    // the ends of the row are not wider than the rest by more than the bars
    close(t.rows[0].get(Measure::GlassArea), 6.0 * one);
}

#[test]
fn the_facade_by_side() {
    use bimowl_core::model::Look;
    let l = MemLoader([("t.bimowl".to_string(), LAYERED.to_string())].into());
    let p = load("t.bimowl", &l).0.unwrap();
    let g = bimowl_geom::build(&p);
    let t = takeoff(&p, &g);
    let f = facade::facade(&p, &g, &t.rows);
    let gross: f64 = t
        .rows
        .iter()
        .filter_map(|r| r.get(Measure::GrossSideArea))
        .sum();
    let all = f.total();
    close(Some(all.area), gross);
    // axis 1 is south, and has the door
    let south = f.side(Look::South);
    close(south.solid.get("doors").copied(), 2.1);
    assert!(!f.side(Look::North).solid.contains_key("doors"));
    close(all.solid.get("render").copied(), gross - 2.1);
    close(Some(all.glass), 0.0);
}

/// A round tower shows the same to each side, whole panels or not.
#[test]
fn a_round_facade_turns_to_all_sides() {
    use bimowl_core::model::Look;
    let src = "building \"R\"\ngrid x A..C every 9000\ngrid y 1..3 every 9000\n\
               type wall W thickness 150 material glass every 1500\n\
               type slab S thickness 250 material concrete\n\
               level L00 at 0 use t\nlevel RF at 3500 use r\n\
               template t\n  slab S circle B/2 radius 8925\n  wall W circle B/2 radius 9000\n\
               template r\n  slab S circle B/2 radius 8925\n";
    let l = MemLoader([("m.bimowl".to_string(), src.to_string())].into());
    let p = load("m.bimowl", &l).0.unwrap();
    let g = bimowl_geom::build(&p);
    let t = takeoff(&p, &g);
    let f = facade::facade(&p, &g, &t.rows);
    let quarter = std::f64::consts::TAU * 9.0 * 3.5 / 4.0;
    let glass: f64 = t
        .rows
        .iter()
        .filter_map(|r| r.get(Measure::GlassArea))
        .sum();
    for side in Look::ALL {
        let s = f.side(side);
        assert!((s.area - quarter).abs() < 0.01, "{side:?} {}", s.area);
        assert!((s.glass - glass / 4.0).abs() < 0.01, "{side:?} {}", s.glass);
    }
}

/// What the rooms of a model wear on that face, in m2 (skirting in m).
fn worn(src: &str, face: Face, material: &str) -> f64 {
    let l = MemLoader([("t.bimowl".to_string(), src.to_string())].into());
    let (p, d) = load("t.bimowl", &l);
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let t = takeoff(&p, &bimowl_geom::build(&p));
    let of = t
        .layers
        .iter()
        .filter(|r| r.0 == face && r.1.material == material);
    let much = of.map(|r| r.1.get(Measure::Area).or(r.1.get(Measure::Length)));
    much.map(Option::unwrap).sum()
}

fn near(a: f64, b: f64, by: f64) {
    assert!((a - b).abs() < by, "{a} != {b}");
}

/// Between two gables 200 thick a room of 7800 x 7000 under 60 %: its ceiling is 1.166 times that, its walls are two triangles
/// 7000 wide and 2100 high. A skylight of 600 x 600 is not ceiling; a board 12.5 thick makes all a little smaller.
#[test]
fn the_inside_of_a_loft_by_hand() {
    let loft = include_str!("../../../tests/fixtures/loft/main.bimowl");
    let with = |more: &str, on: &str| {
        format!("{loft}  {on}\ntype window SK size 600x600\nfinish attic {more}\n")
    };
    let bare = with("walls paint skirting wood", "");
    near(worn(&bare, Face::Walls, "paint"), 14.7, 0.01);
    near(worn(&bare, Face::Skirting, "wood"), 14.0, 0.02);
    let steep = 1.36_f64.sqrt();
    // the board meets the floor 12.5 / 0.6 before the edge of the roof
    let board = 7.8 * (7.0 - 2.0 * 0.0125 / 0.6) * steep;
    near(
        worn(&with("ceiling board", ""), Face::Ceiling, "board"),
        board,
        0.02,
    );
    let hole = with("ceiling board", "window SK at A/1+(4000,1500) as light");
    near(worn(&hole, Face::Ceiling, "board"), board - 0.36, 0.02);
}

/// By hand, for a storey under 80 % with its knee walls 1000 high (faces 125 from the axes, there the slope is 1100 high)
/// and the ceiling 12.5 under it:
/// the bath, 2315 x 8750, without a dormer; the living room with two gabled dormers and a wide one.
#[test]
fn the_inside_of_an_attic_by_hand() {
    let src = include_str!("../../../tests/fixtures/dormers/main.bimowl");
    let (low, high) = (1.0875, 4.5875);
    let gable = 8.75 * (low + high) / 2.0;
    let door = 0.9 * 2.1;
    let bath = 2.0 * 2.315 * low + 2.0 * gable - door;
    near(worn(src, Face::Walls, "tile"), bath, 0.01);
    // inside a dormer the knee wall ends at 1000 and its front begins there
    let knees = 2.0 * 9.315 * low - (1.6 + 1.6 + 2.9) * (low - 1.0);
    // fronts: 1600 wide, 1700 high and 0.6 x (150 to 950) more; 2900 wide, 1800 + 0.15 x 75 high; less the windows
    let front = |wide: f64, high: f64, window: f64| wide * (high - 0.0125) - window;
    let fronts = 2.0 * front(1.6, 1.7 + 0.6 * 0.55, 1.44) + front(2.9, 1.8 + 0.011, 2.4);
    // cheeks: triangles from 75 behind the axis to where both roofs meet
    let cheek = |high: f64, steeper: f64| {
        let end = high / steeper;
        (end - 0.075) * (high - 0.075 * steeper) / 2.0
    };
    let cheeks = 4.0 * cheek(1.7 + 0.6 * 0.15, 0.8) + 2.0 * cheek(1.8, 0.65);
    let living = knees + fronts + cheeks + 2.0 * gable - door;
    near(worn(src, Face::Walls, "paint"), living, 0.05);
    near(
        worn(src, Face::Skirting, "wood"),
        2.0 * (9.315 + 8.75) - 0.9,
        0.02,
    );
}
