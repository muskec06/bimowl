// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli

use super::*;
use crate::own::CLEAR;
use bimowl_core::resolve::{MemLoader, load_sources};

/// A room 4000 x 3000 inside, its first corner at (100, 100); a door 900 wide in the south, 1000 from
/// the west face, a window over 1000 in the north.
const ROOM: &str = "building \"T\"
grid x A B at 0 4200
grid y 1 2 at 0 3200
level L00 at 0
level RF at 3000
type wall W200 thickness 200 material masonry
type slab S20 thickness 200 material concrete
type door D90 size 900x2100
type window F10 size 1000x1000 sill 1000
override RF
  slab S20 within A/1 .. B/2
override L00
  wall W200 from A/1 to B/1 to B/2 to A/2 to A/1 as w
  door D90 on 1 between A and B at 1000 as d
  window F10 on 2 between A and B at 1600 as f
  space bath within A/1 .. B/2 as bath
";

fn found(more: &str) -> (Project, Found, Vec<Diagnostic>) {
    let src = format!("{ROOM}{more}\n");
    let of = MemLoader([("m.bimowl".to_string(), src)].into());
    let l = load_sources("m.bimowl", &of);
    let p = l.project.unwrap_or_else(|| panic!("{:?}", l.diags));
    let g = bimowl_geom::build(&p);
    let (f, w) = (points(&p, &g), warnings(&p, &g));
    (p, f, w)
}

/// The ends of their names, places and heights.
fn told(f: &Found) -> Vec<String> {
    let each = f.points.iter().map(|x| {
        let name = x.id.rsplit("bath.").next().unwrap_or_default();
        format!("{name} {:.0},{:.0} {:.0}", x.at.x, x.at.y, x.z)
    });
    each.collect()
}

fn has(f: &Found, what: &str) {
    let all = told(f);
    assert!(all.iter().any(|x| x == what), "{what} in {all:?}");
}

/// By hand: a basin 600 wide with 500 to the south wall has its middle 100 + 500 + 300 from there; cold
/// water comes 75 to the right of who looks at the west wall, that is further north.
#[test]
fn a_basin_brings_its_points() {
    let (_, f, _) = found("  furnish bath: basin on west from south 500");
    for x in [
        "basin.water 100,975 550",
        "basin.hot 100,825 550",
        "basin.waste 100,900 500",
        "basin.light 100,900 1900",
    ] {
        has(&f, x);
    }
    let of = f.points.iter().filter(|x| x.of.is_some());
    assert!(of.clone().all(|x| x.out == Some(Point2::new(1.0, 0.0))));
    assert_eq!(of.count(), 5);
}

/// The room's own: a light in the middle under the slab, a switch 150 beside the opening at the handle.
#[test]
fn a_room_has_a_light_a_switch_and_a_socket() {
    let (_, f, _) = found("");
    has(&f, "light 2100,1600 2800");
    // the door goes from 1100 or so on; its hinge is west, so the switch is east of it
    let x = f.points.iter().find(|x| x.sort == "switch").expect("one");
    let socket = f.points.iter().find(|x| x.sort == "socket").expect("one");
    assert_eq!((x.at, x.z, socket.z), (socket.at, 1100.0, 300.0));
    assert_eq!(x.at.y, 100.0);
    assert!((2000.0..2300.0).contains(&x.at.x), "{}", x.at.x);
    let (_, f, _) = found("  furnish bath: toilet on east, pendant centre");
    assert!(!f.points.iter().any(|x| x.id.ends_with("bath.socket")));
    let lights: Vec<_> = f.points.iter().filter(|x| x.sort == "light").collect();
    assert_eq!(lights.len(), 1);
    assert!(lights[0].of.is_some());
}

#[test]
fn lines_add_move_and_take_away() {
    let more = "  furnish bath: basin on west from south 500
points bath: water of basin height 600, no socket of basin, no socket, socket x2 on east from south 700 as shaver";
    let (_, f, w) = found(more);
    assert!(w.is_empty(), "{w:?}");
    has(&f, "basin.water 100,975 600");
    has(&f, "basin.hot 100,825 550");
    has(&f, "shaver 4100,800 300");
    let sockets: Vec<_> = f.points.iter().filter(|x| x.sort == "socket").collect();
    assert_eq!((sockets.len(), sockets[0].count), (1, 2));
}

#[test]
fn a_point_needs_a_wall_and_a_socket_keeps_off_the_bath() {
    let codes = |more: &str| -> Vec<&str> { found(more).2.iter().map(|d| d.code).collect() };
    // the window goes from 1000 to 2000 over the floor
    assert_eq!(
        codes("points bath: socket on north from west 2000 height 1500"),
        ["W0575"]
    );
    assert!(codes("points bath: socket on north from west 2000 height 300").is_empty());
    assert_eq!(
        codes("points bath: socket on north from west 4500"),
        ["W0575"]
    );
    assert_eq!(
        codes("points bath: socket on north from north 100"),
        ["W0575"]
    );
    let bath = "  furnish bath: bath on west from south 0\n";
    // the bath is 1700 long: 2200 is 500 from it, 2400 is 700
    let at = |y: u32| format!("{bath}points bath: socket on west from south {y} height 1100");
    assert_eq!(codes(&at(2200)), ["W0576"]);
    assert!(codes(&at(2400)).is_empty());
    // what is fixed, such as a towel heater, may be near it but not over it
    let heater = |y: u32| format!("{bath}points bath: heater on west from south {y} height 1100");
    assert_eq!(codes(&heater(1000)), ["W0576"]);
    assert!(codes(&heater(2000)).is_empty());
}

/// Lengths of a kitchen 2400 long: sink and hob a quarter of it from its ends, sockets clear of both.
#[test]
fn a_kitchen_has_sockets_over_the_worktop() {
    let (_, f, _) = found("  furnish bath: kitchen on east from south 200");
    let all: Vec<&Point> = f.points.iter().filter(|x| x.of.is_some()).collect();
    let sink = all
        .iter()
        .find(|x| x.sort == "waste")
        .expect("a drain")
        .at
        .y;
    let hob = all.iter().find(|x| x.sort == "power").expect("a hob").at.y;
    assert!((sink - hob).abs() > 600.0);
    let sockets: Vec<_> = all.iter().filter(|x| x.sort == "socket").collect();
    assert!(!sockets.is_empty());
    for x in sockets {
        assert_eq!((x.z, x.count, x.at.x), (1100.0, 2, 4100.0));
        assert!((x.at.y - sink).abs() >= CLEAR && (x.at.y - hob).abs() >= CLEAR);
    }
}

#[test]
fn errors_name_what_is_there() {
    let codes = |more: &str| -> Vec<String> {
        let src = format!("{ROOM}{more}\n");
        let of = MemLoader([("m.bimowl".to_string(), src)].into());
        let l = load_sources("m.bimowl", &of);
        l.diags.iter().map(|d| d.code.to_string()).collect()
    };
    assert_eq!(codes("points attic"), ["E0111"]);
    assert_eq!(codes("points bath: no water of basin"), ["E0142"]);
    assert_eq!(codes("points bath: gas on north"), ["E0031"]);
    assert_eq!(codes("points bath: water centre"), ["E0011"]);
    assert_eq!(codes("points bath: socket x9 on north"), ["E0011"]);
}

/// Where the lights of a room without furniture hang, in mm from its south-west corner.
fn hung(finish: &str, line: &str) -> Vec<(i64, i64)> {
    let src = format!(
        "building \"R\"
grid x A B at 0 8200
grid y 1 2 at 0 5200
level L00 at 0
level RF at 3000
type wall W20 thickness 200 material masonry
type slab S20 thickness 200 material concrete
type lamp SPOT lumens 600 watts 7
{finish}
override L00
  slab S20 within A/1 .. B/2
  wall W20 along 1, 2
  wall W20 along A, B
  space hall within A/1 .. B/2 as hall
points hall: {line}
override RF
  slab S20 within A/1 .. B/2
"
    );
    let l = bimowl_core::resolve::load_sources(
        "m.bimowl",
        &bimowl_core::resolve::MemLoader([("m.bimowl".into(), src)].into()),
    );
    let p = l.project.unwrap_or_else(|| panic!("{:?}", l.diags));
    let g = bimowl_geom::build(&p);
    assert!(crate::warnings(&p, &g).is_empty());
    let all = crate::points(&p, &g).points.into_iter();
    let all = all.filter(|x| x.sort == "light" && x.out.is_none() && !x.id.ends_with(".cove"));
    all.map(|x| {
        (
            (x.at.x - 100.0).round() as i64,
            (x.at.y - 100.0).round() as i64,
        )
    })
    .collect()
}

#[test]
fn rows_of_lamps() {
    // 8000 x 5000 between the walls: three by two, half a step of 2667 and of 2500 from them
    let six = [
        (1333, 1250),
        (4000, 1250),
        (6667, 1250),
        (1333, 3750),
        (4000, 3750),
        (6667, 3750),
    ];
    assert_eq!(hung("", "SPOT x6"), six);
    // by hand: 40 m2, 2050 over the table, so that 0.7502 of the light comes there; 100 lux take 6665 lm
    // or 12 of 600; four by three
    let many = hung("", "SPOT for 100 lux");
    assert_eq!(
        (many.len(), many[0], many[11]),
        (12, (1000, 833), (7000, 4167))
    );
    // what hangs there already counts: with a light of 1500 lm nine are missing; three by three would meet
    // it in the middle, ten do not
    assert_eq!(hung("", "SPOT for 100 lux, light centre").len(), 1 + 10);
    // inside a border of 500, the trough of its light beside it
    let in_field = hung(
        "finish hall ceiling board drop 60 border 500 drop 240 cove",
        "SPOT x6",
    );
    assert_eq!(in_field.len(), 6);
    assert!(in_field[0].0 > 1500 && in_field[0].1 > 1375, "{in_field:?}");
}

/// The light a basin has is the lamp over it; one word alone hangs one lamp; `no light` that finds none but
/// that of a piece says so.
#[test]
fn a_lamp_over_a_basin_is_its_light() {
    let more = "type lamp WASH lumens 800 watts 9
type lamp RING lumens 2000 watts 18
override L00
  furnish bath: basin on west from south 500
points bath: WASH over basin, RING";
    let (_, f, w) = found(more);
    assert!(w.is_empty(), "{w:?}");
    let lights = f.points.iter().filter(|x| x.sort == "light");
    let lights: Vec<_> = lights.map(|x| (x.lamp.as_deref(), x.z)).collect();
    assert_eq!(lights, [(Some("WASH"), 1900.0), (Some("RING"), 2800.0)]);
    let more = more.replace("WASH over basin, RING", "no light");
    let (_, _, w) = found(&more);
    assert!(w.is_empty(), "the light of the room is gone: {w:?}");
    let twice = more.replace("no light", "no light, no light");
    let (_, _, w) = found(&twice);
    assert!(w[0].message.contains("that of basin"), "{w:?}");
    assert_eq!(w[0].hint.as_deref(), Some("no light of basin"));
}

/// The slab above has a hole over the east half of the room: rows keep to the west.
#[test]
fn no_lamp_in_a_void() {
    let more = "type lamp SPOT lumens 600 watts 7
points bath: SPOT x4";
    let (_, all, _) = found(more);
    assert!(
        all.points
            .iter()
            .any(|x| x.at.x > 2300.0 && x.sort == "light")
    );
    let hole =
        format!("override RF\n  void within A/1+(2200,100) .. B/2+(-100,-100) as hole\n{more}");
    let (_, f, w) = found(&hole);
    assert!(w.is_empty(), "{w:?}");
    let lights: Vec<_> = f.points.iter().filter(|x| x.sort == "light").collect();
    assert_eq!(lights.len(), 4);
    assert!(
        lights.iter().all(|x| x.at.x < 2200.0 - 149.0),
        "{:?}",
        told(&f)
    );
}

/// A beam under the slab where rows would hang: another count of rows, a word where none was asked for.
#[test]
fn rows_keep_off_beams() {
    let all = |many: &str, y: u32| {
        let more = format!(
            "type lamp SPOT lumens 600 watts 7
type beam B30 section 300x500 material concrete
points bath: SPOT {many}
override RF
  beam B30 from A/1+(0,{y}) to B/1+(0,{y}) as low"
        );
        let (_, f, w) = found(&more);
        let lights = f
            .points
            .iter()
            .filter(|x| x.sort == "light" && x.out.is_none());
        let ys: Vec<i64> = lights.map(|x| x.at.y.round() as i64).collect();
        (ys, w)
    };
    let (free, w) = all("x4", 100);
    assert!(w.is_empty() && free.len() == 4, "{free:?} {w:?}");
    // a beam right where the first of them hangs
    let (_, w) = all("x4", free[0] as u32);
    assert_eq!(w.len(), 1, "{w:?}");
    assert!(w[0].message.contains("beside a beam"), "{w:?}");
}
