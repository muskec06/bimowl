// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
use super::*;
use bimowl_core::resolve::{MemLoader, load_sources};

/// A bath over a hall with a beam: its waste crosses the hall to the shaft, and the duct of the wc beside the hall
/// goes under a beam and under that waste.
const HOUSE: &str = r#"building "Over"
grid x A B C at 0 3000 8000
grid y 1 2 at 0 4000
level L00 at 0
level L01 at 3000
level L02 at 6000
type wall W20 thickness 200 material masonry
type slab S20 thickness 200 material concrete
type beam B40 section 300x500 material concrete
type door D90 size 900x2100
shaft soil within C/1+(-500,2600) .. C/1+(-100,3000) levels L00..L02 for drain
shaft vent within C/1+(-500,1800) .. C/1+(-100,2200) levels L00..L02 for air
MORE
override L00..L02
  slab S20 within A/1 .. C/2
override L00..L01
  wall W20 loop A/1 C/1 C/2 A/2 as ring
  wall W20 along B from 1 to 2 as b
override L00
  door D90 on B between 1 and 2 at 2500 as wc
  space wc within A/1 .. B/2 as wc
  space hall within B/1 .. C/2 as hall
override L01
  beam B40 from B/1+(2000,0) to B/2+(2000,0) as cross
  door D90 on B between 1 and 2 at 2500 as bath
  space bath within A/1 .. B/2 as bath
  space bed within B/1 .. C/2 as bedroom
  furnish bath: toilet on west from south 600
"#;

fn read(more: &str) -> (Project, Vec<Over>) {
    let src = HOUSE.replace("MORE", more);
    let l = load_sources("m.bimowl", &MemLoader([("m.bimowl".into(), src)].into()));
    let p = l.project.unwrap_or_else(|| panic!("{:?}", l.diags));
    let all = over(&p, &bimowl_geom::build(&p));
    (p, all)
}

fn of<'a>(p: &Project, all: &'a [Over], name: &str) -> &'a Over {
    let is = |o: &&Over| p.elements[o.room].name == name;
    all.iter().find(is).unwrap_or_else(|| panic!("{all:#?}"))
}

fn low(o: &Over, sort: Sort) -> Option<Mm> {
    let all = o.things.iter().filter(|t| t.sort == sort);
    all.map(|t| t.low).reduce(Mm::max)
}

#[test]
fn as_counted_by_hand() {
    let (p, all) = read("rule room extract min 60 for wc");
    let hall = of(&p, &all, "hall");
    assert!((hall.high - 2800.0).abs() < 0.5, "{hall:#?}");
    // 500 deep with the slab of 200
    assert_eq!(low(hall, Sort::Beam), Some(300.0), "{hall:#?}");
    let waste = low(hall, Sort::Waste).unwrap();
    // 110 thick and 2 cm down on each metre: 7.3 m across and 2.2 m along are 300
    assert_eq!(waste, 300.0, "{hall:#?}");
    // 60 m3/h at 3 m/s: 84 mm across, so 100; under the beam, with 25 above and below it
    let duct = low(hall, Sort::Duct).unwrap();
    assert_eq!(duct, 450.0, "{hall:#?}");
    assert_eq!((hall.needs, hall.has, hall.may), (duct, None, None));
    let met: Vec<&str> = hall.under.iter().map(|u| u.what.as_str()).collect();
    assert_eq!(met, ["B40", "waste-110x2.7"], "{hall:#?}");
    assert!(hall.bare() && !hall.low());
}

#[test]
fn a_duct_alone_and_a_ceiling() {
    // no bath above: only the beam and the duct; in the wc only the duct
    let (p, all) = read(
        "rule room extract min 60 for wc\nrule room height min 2400 for hall\nfinish wc ceiling board drop 200",
    );
    let wc = of(&p, &all, "wc");
    assert_eq!(low(wc, Sort::Beam), None);
    assert_eq!(wc.has, Some(200.0));
    assert!(!wc.bare());
    let hall = of(&p, &all, "hall");
    assert_eq!(hall.may, Some(400.0));
    assert!(hall.low(), "{hall:#?}");
}

/// The hall of so much ceiling, as `check` tells it.
fn told(ceiling: &str) -> Vec<String> {
    let rule = "rule room extract min 60 for wc";
    let src = HOUSE.replace("MORE", &format!("{rule}\n{ceiling}"));
    let l = load_sources("m.bimowl", &MemLoader([("m.bimowl".into(), src)].into()));
    let p = l.project.unwrap();
    let g = bimowl_geom::build(&p);
    let all = warnings(&p, &g, &over(&p, &g), &l.origins);
    all.iter().map(|d| d.to_string()).collect()
}

#[test]
fn a_ceiling_too_high_for_what_is_over_it() {
    let low = told("finish hall ceiling board drop 300");
    assert_eq!(low.len(), 1, "{low:?}");
    for says in [
        "W0599 L00/space/hall: extract-100 goes under B40 and needs 450 mm under the slab, its ceiling hangs 300",
        "finish hall levels L00 ceiling board drop 450",
    ] {
        assert!(low[0].contains(says), "{low:?}");
    }
    assert!(told("finish hall ceiling board drop 450").is_empty());
    let tight = told("rule room height min 2400 for hall\nfinish hall ceiling board drop 300");
    assert!(tight[0].contains("hall may lose 400 mm"), "{tight:?}");
}

#[test]
fn a_border_without_a_place() {
    let hall = "finish hall ceiling board drop 450";
    let fits = told(&format!("{hall} border 600 drop 600"));
    assert!(fits.is_empty(), "{fits:?}");
    let wide = told(&format!("{hall} border 2500 drop 600"));
    assert_eq!(wide.len(), 1, "{wide:?}");
    for says in [
        "W0600 L00/space/hall: no room for a border of 2500 mm in its ceiling, it has none",
        "hint: 1850 wide it fits; or leave it out there: finish hall levels L00 ceiling board drop 450",
    ] {
        assert!(wide[0].contains(says), "{wide:?}");
    }
}

#[test]
fn nothing_over_a_room_is_nothing_to_say() {
    let (p, all) = read("");
    assert!(
        all.iter().all(|o| p.elements[o.room].level == "L00"),
        "{all:#?}"
    );
    let hall = of(&p, &all, "hall");
    assert_eq!(low(hall, Sort::Beam), Some(300.0));
    assert_eq!(low(hall, Sort::Duct), None);
    assert!(hall.under.is_empty());
}

/// The toilet and its shaft at the north wall: 5 m of pipe along it, and nothing else.
#[test]
fn a_strip_along_one_wall_hides_it() {
    let hall = |finish: &str| {
        let src = HOUSE.replace(
            "(-500,2600) .. C/1+(-100,3000)",
            "(-500,3400) .. C/1+(-100,3800)",
        );
        let src = src.replace("from south 600", "from north 100");
        let src = src.replace(
            "  beam B40 from B/1+(2000,0) to B/2+(2000,0) as cross\n",
            "",
        );
        let src = src.replace(
            "MORE",
            &format!("rule room height min 2600 for hall\n{finish}"),
        );
        let l = load_sources("m.bimowl", &MemLoader([("m.bimowl".into(), src)].into()));
        let p = l.project.unwrap_or_else(|| panic!("{:?}", l.diags));
        let g = bimowl_geom::build(&p);
        let all = over(&p, &g);
        let told = bimowl_pipes::warnings(&p, &g, &l.origins, &drops(&all));
        (of(&p, &all, "hall").clone(), told)
    };
    let (bare, _) = hall("");
    let (side, wide) = bare.strip.unwrap_or_else(|| panic!("{bare:#?}"));
    // the toilet, 360 wide, has its middle 280 from the wall; half a pipe of 110 more is 335;
    // the hole of the shaft ends 500 from it and is not to lie across the edge
    assert_eq!((side.word(), wide), ("north", 550.0));
    assert!(bare.low() && !bare.hidden());
    // with it all is hidden, and the room is high enough beside it
    let needs = bare.needs;
    let (done, told) = hall(&format!(
        "finish hall ceiling board border north {wide} drop {needs}"
    ));
    assert!(done.hidden() && !done.low(), "{done:#?}");
    assert!(told.is_empty(), "{told:?}");
    // on the other side it hides nothing, and one is told which would
    let (_, told) = hall(&format!(
        "finish hall ceiling board border south {wide} drop {needs}"
    ));
    let hint = format!("ceiling board border north {wide} drop {needs}");
    let said = told.iter().any(|d| d.to_string().contains(&hint));
    assert!(said, "{told:?}");
}
