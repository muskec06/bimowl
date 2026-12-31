// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli

use super::*;
use bimowl_core::resolve::{MemLoader, load_sources};

/// Two rooms with a door between them, on two levels.
const TWO: &str = "building \"T\"
grid x A B C at 0 4000 8000
grid y 1 2 at 0 4000
levels L00..L01 from 0 step 3000
level RF at 6000
type wall W200 thickness 200 material masonry
type slab S20 thickness 200 material concrete
type door D90 size 900x2100
type piece R shape radiator size 1000x100 height 600 watts 1500
override L00..L01
  slab S20 within A/1 .. C/2
  wall W200 from A/1 to C/1 to C/2 to A/2 to A/1 as w
  wall W200 along B from 1 to 2 as mid
  door D90 on B between 1 and 2 at 400 as d
  space living within A/1 .. B/2 as living
  space laundry within B/1 .. C/2 as laundry
  furnish living: R on west as radiator
";

fn of(more: &str) -> (Project, Geometry, Vec<Net>) {
    built(format!("{TWO}{more}\n"))
}

fn built(src: String) -> (Project, Geometry, Vec<Net>) {
    let of = MemLoader([("m.bimowl".to_string(), src)].into());
    let r = load_sources("m.bimowl", &of);
    let (p, d) = (r.project, r.diags);
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let g = bimowl_geom::build(&p);
    let n = nets(&p, &g);
    (p, g, n)
}

const BOILER: &str = "override L00\n  furnish laundry: boiler on east";
/// Both storeys are one house.
const HOUSE: &str = "home living joins L00..L01\n";

#[test]
fn a_pipe_carries_what_water_holds() {
    // 12 mm inside, 0.5 m/s: 204 l/h, 10 degrees
    assert!(
        (carries(SIZES[0]) - 2367.0).abs() < 1.0,
        "{}",
        carries(SIZES[0])
    );
    assert_eq!(name(size(2300.0)), "16x2");
    assert_eq!(name(size(2400.0)), "20x2");
    assert_eq!(name(size(1e9)), "over 63x4.5");
    assert_eq!(name(size(5000.0)), "25x2.5");
}

#[test]
fn through_the_door_and_along_the_walls() {
    let (p, _, all) = of(BOILER);
    assert_eq!(all.len(), 1);
    let n = &all[0];
    let on = &n.levels[0];
    assert_eq!((on.level.as_str(), on.holes), ("L00", 0));
    assert!(n.lost.is_empty() && n.watts >= 1500.0);
    let legs = &on.branches[0].legs;
    // one after the other, square to the axes
    for w in legs.windows(2) {
        assert_eq!(w[0].b, w[1].a);
    }
    assert!(legs.iter().all(|l| l.a.x == l.b.x || l.a.y == l.b.y));
    // the wall is crossed in the door: 400 to 1300 from the axis
    let over = legs
        .iter()
        .find(|l| (l.a.x - 4000.0) * (l.b.x - 4000.0) < 0.0);
    let y = over.expect("goes to the other room").a.y;
    assert!((400.0..1500.0).contains(&y), "{y}");
    // as long as the way in the plan, flow and return
    let long: f64 = legs.iter().map(Leg::length).sum();
    assert!((n.metres(Some("L00")).values().sum::<f64>() - 2.0 * long / 1000.0).abs() < 1e-9);
    let far = n
        .fed
        .iter()
        .find(|x| p.elements[x.0].level == "L00")
        .unwrap();
    assert!((far.1 - long).abs() < 1.0);
}

#[test]
fn up_over_the_boiler_or_in_its_shaft() {
    let (_, _, all) = of(&format!("{HOUSE}{BOILER}"));
    let r = &all[0].risers;
    assert_eq!((r.len(), r[0].height, r[0].watts), (1, 3000.0, 1500.0));
    assert_eq!(all[0].fed.len(), 2);
    // the leg from the boiler carries what lies on its level only
    assert_eq!(all[0].levels[0].branches[0].legs[0].watts, 1500.0);
    let shaft = "shaft up within B/1 .. C/2 levels L00..L01 for heating\n";
    let (_, _, all) = of(&format!("{HOUSE}{shaft}{BOILER}"));
    assert_eq!(all[0].risers[0].at, Point2::new(6000.0, 2000.0));
}

#[test]
fn each_home_has_its_own() {
    // without a boiler no pipes; one in the first home feeds only that
    assert!(of("").2.is_empty());
    let flats = format!("{TWO}{BOILER}\n");
    let flats = flats
        .replace("as living", "as flat.living")
        .replace("as laundry", "as flat.laundry");
    let flats = flats.replace("furnish ", "furnish flat.");
    let (p, _, all) = built(flats);
    assert_eq!(all[0].fed.len(), 1);
    let on = |x: &(usize, Mm)| p.elements[x.0].level.clone();
    assert!(all[0].fed.iter().map(on).all(|l| l == "L00"));
}

#[test]
fn no_way_is_told() {
    // the room over the boiler is a terrace: no pipe goes there
    let src = TWO.replace("space laundry within B/1 .. C/2 as laundry\n", "");
    let more = "override L00\n  space laundry within B/1 .. C/2 as laundry\n  furnish laundry: boiler on east\noverride L01\n  space terrace within B/1 .. C/2 as terrace\nhome living joins L00..L01\n";
    let (p, g, _) = built(format!("{src}{more}"));
    let found = warnings(&p, &g, &[], &BTreeMap::new());
    assert_eq!(found.len(), 2, "{found:?}");
    // nor is there a screed over them where they lie
    let floor = found[0].to_string();
    assert!(
        floor.contains("W0590") && floor.contains("slab S20 has no single layer of 50 mm"),
        "{floor}"
    );
    let msg = found[1].to_string();
    assert!(
        msg.contains("W0589") && msg.contains("L01/piece/living.radiator"),
        "{msg}"
    );
}

#[test]
fn parts_have_the_metres_of_the_nets() {
    let (p, g, all) = of(&format!("{HOUSE}{BOILER}"));
    let parts = parts(&p, &g);
    let long: f64 = parts.iter().map(|x| x.length / 1000.0).sum();
    let told: f64 = all[0].metres(None).values().sum();
    assert!((long - told).abs() < 1e-9, "{long} {told}");
    let ids: BTreeSet<_> = parts.iter().map(|x| x.id.as_str()).collect();
    assert_eq!(ids.len(), parts.len());
    assert!(ids.contains("L00/pipe/laundry.boiler.flow-16x2"), "{ids:?}");
    assert!(ids.contains("L00/pipe/laundry.boiler.riser-return-16x2"));
    // each line as long as the middle but for the corners
    for x in &parts {
        let drawn = |l: &Line| {
            let [(a, za), (b, zb)] = l;
            (a.x - b.x).abs() + (a.y - b.y).abs() + (za - zb).abs()
        };
        let drawn: f64 = x.lines.iter().map(drawn).sum();
        assert!(
            (drawn - x.length).abs() <= 8.0 * HALF,
            "{}: {drawn} {}",
            x.id,
            x.length
        );
    }
}

#[test]
fn a_floor_without_a_screed_is_told() {
    let (p, g, all) = of(BOILER);
    let found = bare(&p, &g, &all[0]);
    assert_eq!(found[0], ("L00".to_string(), "S20".to_string(), 50.0));
    let src = TWO.replace(
        "thickness 200 material concrete",
        "layers screed 60, concrete 200",
    );
    let (p, g, all) = built(format!("{src}{BOILER}\n"));
    assert!(bare(&p, &g, &all[0]).is_empty());
    // tiles over it are not what takes the pipes
    let src = src.replace("layers screed 60", "layers tile 10, screed 60");
    let (p, g, all) = built(format!("{src}{BOILER}\n"));
    assert!(bare(&p, &g, &all[0]).is_empty());
}

const WET: &str = "override L00
  furnish laundry: meter on east, washer on south
override L01
  furnish laundry: basin on east, toilet on south
";

fn wet(more: &str) -> (Project, Geometry, Vec<Net>) {
    let (p, g, _) = built(format!("{TWO}{HOUSE}{more}"));
    let all = water(&p, &g);
    (p, g, all)
}

#[test]
fn cold_from_the_meter_and_hot_from_the_boiler() {
    // no meter and no shaft: nobody asked for water
    let dry = WET.replace("meter on east, ", "");
    assert!(wet(&format!("{BOILER}\n{dry}")).2.is_empty());
    // no boiler: cold only
    let (p, _, all) = wet(WET);
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].medium, Medium::Cold);
    assert_eq!(all[0].source.label(&p), "L00/piece/laundry.meter");
    assert_eq!((all[0].fed.len(), all[0].lost.len()), (3, 0));
    let (_, _, all) = wet(&format!("{}\n{WET}", BOILER.replace("east", "north")));
    let media: Vec<Medium> = all.iter().map(|n| n.medium).collect();
    assert_eq!(media, [Medium::Cold, Medium::Hot]);
    // the boiler is one more tap, and the basin upstairs has the only hot one
    assert_eq!(all[0].fed.len(), 4);
    assert_eq!((all[1].fed.len(), all[1].risers.len()), (1, 1));
}

#[test]
fn a_shaft_feeds_each_home_and_level_by_itself() {
    let more = "shaft wet within B/1+(200,200) .. B/1+(700,700) levels L00..L01 for water\n";
    let more = format!("{more}{}", WET.replace("meter on east, ", ""));
    let (p, g, _) = built(format!("{TWO}{more}"));
    let all = water(&p, &g);
    assert!(!all.is_empty());
    assert!(all.iter().all(|n| n.risers.is_empty() && n.lost.is_empty()));
    assert!(all[0].source.label(&p).starts_with("shaft wet"));
    let on: usize = all.iter().map(|n| n.levels.len()).sum();
    assert_eq!(on, 2);
    // who writes a pipe into the home has it go on from its end
    let more = more.replace(
        "override L00\n",
        "type pipe WAT diameter 32 medium water material plastic\noverride L00\n  pipe WAT from B/2+(1000,-1000) to B/2+(2000,-1000) under slab as main\n",
    );
    let (p, g, _) = built(format!("{TWO}{more}"));
    let all = water(&p, &g);
    assert!(
        all.iter()
            .any(|n| n.source.label(&p).starts_with("L00/pipe/main")),
        "{:?}",
        all.iter().map(|n| n.source.label(&p)).collect::<Vec<_>>()
    );
}

#[test]
fn water_has_sizes_and_the_same_metres_everywhere() {
    // a basin, a shower, a bath and all of a house
    let named = |l: f64| name(Medium::Cold.size(l));
    assert_eq!(
        [0.07, 0.3, 1.0, 1.85, 2000.0].map(named),
        ["16x2", "20x2", "25x2.5", "32x3", "over 63x4.5"]
    );
    // each limit is where the curve reaches the flow of the pipe
    for (k, taps) in TAPS.iter().enumerate() {
        let (d, wall) = SIZES[k];
        let inside = (d - 2.0 * wall) / 1000.0;
        let flow = std::f64::consts::PI / 4.0 * inside * inside * RUNS * 1000.0;
        // sum^0.19 is x where x^100 = sum^19
        let x = (flow + 0.94) / 1.48;
        let (up, sum) = (x.powi(100), taps.powi(19));
        let ratio = sum / up;
        assert!((0.6..1.6).contains(&ratio), "{d}: {ratio}");
    }
    let (p, g, all) = wet(WET);
    let mine = parts(&p, &g)
        .into_iter()
        .filter(|x| x.medium != Medium::Heating);
    let mine: Vec<Part> = mine.collect();
    let long: f64 = mine.iter().map(|x| x.length / 1000.0).sum();
    let told: f64 = all.iter().flat_map(|n| n.metres(None).into_values()).sum();
    assert!((long - told).abs() < 1e-9, "{long} {told}");
    assert!(
        mine.iter()
            .any(|x| x.id.as_str() == "L00/pipe/laundry.meter.cold-16x2")
    );
    let drawn = |l: &Line| {
        let [(a, za), (b, zb)] = l;
        (a.x - b.x).abs() + (a.y - b.y).abs() + (za - zb).abs()
    };
    // up to the taps it begins in the floor
    let drawn: f64 = mine.iter().flat_map(|x| &x.lines).map(drawn).sum();
    assert!((drawn / 1000.0 - long).abs() < 0.2, "{drawn} {long}");
}

#[test]
fn a_tap_out_of_reach_is_told() {
    let more = "override L00\n  furnish laundry: meter on east\noverride L01\n  space terrace within B/1 .. C/2 as terrace\n  furnish living: basin on south\nhome living joins L00..L01\n";
    let src = TWO.replace("  space laundry within B/1 .. C/2 as laundry\n", "");
    let more = more.replace(
        "override L00\n",
        "override L00\n  space laundry within B/1 .. C/2 as laundry\n",
    );
    let (p, g, _) = built(format!("{src}{more}"));
    let found: Vec<String> = warnings(&p, &g, &[], &BTreeMap::new())
        .iter()
        .map(ToString::to_string)
        .collect();
    assert!(
        found.iter().any(|w| w.contains("W0591")
            && w.contains(
                "no way for cold water from L00/piece/laundry.meter to L01/piece/living.basin"
            )),
        "{found:?}"
    );
}

/// A shaft in the corner of the laundry, a toilet and a basin over it and a sink far away.
fn soil(drop: u32) -> (Project, Geometry, Vec<Net>) {
    let more = format!(
        "shaft soil within B/1+(200,200) .. B/1+(500,500) levels L00..L01 for drain
finish living ceiling board drop {drop}
finish laundry ceiling board drop {drop}
{}override L01
  furnish living: basin on west as far
",
        WET.replace("meter on east, ", "")
    );
    let (p, g, _) = built(format!("{TWO}{more}"));
    let all = water(&p, &g);
    (p, g, all)
}

#[test]
fn waste_goes_under_the_slab_to_the_next_shaft() {
    let (p, g, all) = soil(400);
    // no meter: waste alone
    assert!(
        all.iter()
            .all(|n| [Medium::Waste, Medium::Stack].contains(&n.medium) && n.lost.is_empty())
    );
    assert!(all[0].source.label(&p).starts_with("shaft soil"));
    let fed: usize = all.iter().map(|n| n.fed.len()).sum();
    assert_eq!(fed, 4);
    let named = |l: f64| Medium::Waste.name(Medium::Waste.size(l));
    assert_eq!(
        [0.5, 1.6, 2.0, 2.5, 30.0, 999.0].map(named),
        [
            "50x1.8",
            "75x1.9",
            "110x2.7",
            "110x2.7",
            "160x3.9",
            "over 160x3.9"
        ]
    );
    let mine = parts(&p, &g);
    let long: f64 = mine.iter().map(|x| x.length / 1000.0).sum();
    let told: f64 = all.iter().flat_map(|n| n.metres(None).into_values()).sum();
    assert!((long - told).abs() < 1e-9, "{long} {told}");
    // all of it hangs under the slab and goes up to its points
    let deep = all[0].levels[0].depth;
    assert!(deep >= 100.0);
    for x in &mine {
        assert!(x.type_name.starts_with("waste-"));
        if x.medium == Medium::Stack {
            continue;
        }
        for [(a, za), (b, zb)] in &x.lines {
            assert!(*za <= -deep - x.diameter / 2.0);
            // it falls to the shaft, 20 mm on each metre
            let long = (a.x - b.x).abs() + (a.y - b.y).abs();
            assert!(a == b && zb > za || (zb - za - FALL * long).abs() < 1e-6);
        }
    }
    // one stack for both levels, from under the lowest slab to over the roof
    let stack = all.last().expect("a stack");
    assert_eq!(
        (stack.medium, stack.watts),
        (
            Medium::Stack,
            all[..all.len() - 1].iter().map(|n| n.watts).sum()
        )
    );
    let named: Vec<_> = stack
        .risers
        .iter()
        .map(|r| (r.from.as_str(), r.to.as_str()))
        .collect();
    assert_eq!(named[0], ("L00", "L01"));
    let last = stack.risers.last().unwrap();
    assert_eq!((last.from.as_str(), last.height), ("L01", 3000.0 + OUT));
    let named = |l: f64| Medium::Stack.name(Medium::Stack.size(l));
    assert_eq!(
        [9.0, 9.1, 65.0, 366.6].map(named),
        ["75x1.9", "110x2.7", "160x3.9", "200x4.9"]
    );
    let warned = warnings(&p, &g, &[], &BTreeMap::new());
    assert!(warned.is_empty(), "{warned:?}");
}

#[test]
fn a_stack_over_a_room_is_told() {
    let src = format!(
        "{TWO}shaft soil within B/1+(200,200) .. B/1+(500,500) levels L01..RF for drain\noverride L01\n  furnish living: basin on west\n"
    );
    let (p, g, _) = built(src);
    let found: Vec<String> = warnings(&p, &g, &[], &BTreeMap::new())
        .iter()
        .map(ToString::to_string)
        .collect();
    let told = "W0593 the stack of shaft soil ends on L01 over L00/space/laundry";
    assert!(found.iter().any(|w| w.contains(told)), "{found:?}");
}

#[test]
fn a_fall_that_does_not_fit_is_told() {
    let (p, g, all) = soil(120);
    let found: Vec<Steep> = all.iter().flat_map(|n| steep(&p, &g, n)).collect();
    let x = found.last().expect("one is told");
    assert_eq!((x.level.as_str(), x.has), ("L01", 120.0));
    assert!(x.needs >= 110.0 + FALL * x.far && x.needs < 121.0 + FALL * x.far);
    let warned: Vec<String> = warnings(&p, &g, &[], &BTreeMap::new())
        .iter()
        .map(ToString::to_string)
        .collect();
    assert!(
        warned[0].contains("W0592") && warned[0].contains("there are 120"),
        "{warned:?}"
    );
    assert!(
        warned[0].contains("levels L00 ceiling board drop"),
        "{warned:?}"
    );
}

#[test]
fn two_boilers_share_a_home() {
    let more = format!("{}\n{WET}", BOILER.replace("east", "north"));
    let one = nets(&wet(&more).0, &wet(&more).1);
    assert_eq!(one.len(), 1);
    // another one upstairs takes the radiators and the taps there
    let more = more.replace("basin on east", "boiler on north, basin on east");
    let (p, g, all) = wet(&more);
    let two = nets(&p, &g);
    assert_eq!(two.len(), 2);
    let fed = |v: &[Net]| -> usize { v.iter().map(|n| n.fed.len()).sum() };
    assert_eq!(fed(&two), fed(&one));
    assert!(two.iter().all(|n| n.risers.is_empty()));
    let hot: Vec<&Net> = all.iter().filter(|n| n.medium == Medium::Hot).collect();
    assert_eq!(hot.len(), 1);
    assert!(hot[0].source.label(&p).starts_with("L01/"));
}

#[test]
fn a_ceiling_that_makes_a_room_too_low_is_not_asked_for() {
    let (p, g, all) = soil(120);
    let x = all.iter().flat_map(|n| steep(&p, &g, n)).last();
    let x = x.expect("one is told");
    let room = *x.under.first().expect("has a ceiling");
    assert!(may(&p, &g, room).is_none());
    assert!(cover(&p, &g, room, x.needs, None).starts_with("finish "));
    let mut low = p.clone();
    let ElementData::Space(s) = &p.elements[room].data else {
        panic!("no room");
    };
    let usage = s.usage.clone();
    let e = &p.elements[room];
    let slabs = bimowl_geom::layers::Slabs::new(&p, &g.items);
    let high = slabs.headroom(&e.level, &g.items[room]);
    low.services.height.push((vec![usage], high - 100.0));
    assert_eq!(may(&low, &g, room), Some(100.0));
    let hint = cover(&low, &g, room, x.needs, None);
    assert!(hint.contains("may lose 100 mm"), "{hint}");
}

/// A beam under the slab between the basin and the shaft: from wall to wall it is told, with the way
/// under it; a short one is gone round.
#[test]
fn waste_goes_round_a_beam_or_is_told() {
    let of = |to: &str| {
        let more = format!(
            "type beam B30 section 300x500 material concrete\nshaft soil within B/1+(200,200) .. B/1+(500,500) levels L00..L01 for drain\n{}override L01\n  furnish living: basin on west as far\n  beam B30 from A/1+(2500,0) to {to} as girder\n",
            WET.replace("meter on east, ", "")
        );
        let (p, g, _) = built(format!("{TWO}{more}"));
        let all = water(&p, &g);
        let met: Vec<Through> = all.iter().flat_map(|n| through(&p, &g, n)).collect();
        let long = parts(&p, &g).iter().map(|x| x.length).sum::<Mm>();
        let said: Vec<String> = (warnings(&p, &g, &[], &BTreeMap::new()).iter())
            .map(ToString::to_string)
            .filter(|w| w.contains("W0594"))
            .collect();
        (met, long, said)
    };
    let (met, straight, said) = of("A/2+(2500,0)");
    assert_eq!(met.len(), 1, "{met:?}");
    // 500 deep with its top on that of the slab of 200
    assert_eq!(met[0].deep, 300.0);
    assert_eq!(said.len(), 1);
    assert!(said[0].contains("L01/beam/girder, 300 mm deep"), "{said:?}");
    let (met, round, said) = of("A/1+(2500,2600)");
    assert!(met.is_empty() && said.is_empty(), "{met:?} {said:?}");
    assert!(round > straight - 1.0, "{round} {straight}");
}

/// The stack over the laundry goes on in the shaft of the garage beside it: one way under the slab where
/// they meet, sized by all that comes down.
#[test]
fn a_stack_moves_aside_into_the_next_shaft() {
    let foot = "shaft pit within A/1+(200,3500) .. A/1+(500,3800) levels L00..L01 for drain\n";
    let src = |foot: &str| {
        format!(
            "{TWO}level AT at 9000\nshaft soil within C/2+(-500,-500) .. C/2+(-200,-200) levels L01..RF for drain\n{foot}override RF\n  slab S20 within A/1 .. C/2\n  wall W200 from A/1 to C/1 to C/2 to A/2 to A/1 as w\n  wall W200 along B from 1 to 2 as mid\n  space bath within B/1 .. C/2 as bath\n  furnish bath: basin on east, toilet on south\n"
        )
    };
    let count = |v: &[Net], m: Medium| v.iter().filter(|n| n.medium == m).count();
    let (p, g, _) = built(src(""));
    assert_eq!(count(&water(&p, &g), Medium::Stack), 1);
    let (p, g, _) = built(src(foot));
    let all = water(&p, &g);
    assert_eq!(count(&all, Medium::Stack), 2);
    let ends = |v: &[Diagnostic]| v.iter().filter(|d| d.code == "W0593").count();
    assert_eq!(ends(&warnings(&p, &g, &[], &BTreeMap::new())), 0);
    let aside = all.iter().find(|n| {
        n.medium == Medium::Waste
            && n.levels.iter().any(|l| l.level == "L01")
            && n.source == Source::Shaft(1, None)
    });
    let aside = aside.expect("goes under L01");
    // 2.0 of the toilet and 0.5 of the basin, across from C/2 to A/2
    assert!((aside.watts - 2.5).abs() < 1e-9, "{}", aside.watts);
    let mine = parts_of(&p, std::slice::from_ref(aside));
    assert!(mine.iter().all(|x| x.type_name == "waste-110x2.7"));
    let long: Mm = mine.iter().map(|x| x.length).sum();
    assert!((7300.0..8500.0).contains(&long), "{long}");
}

/// Heating, cold and hot water pass each other in the floor, and each pipe still hangs together.
#[test]
fn pipes_go_under_each_other() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../evals/tasks/refit-pipes/start/main.bimowl"
    );
    let src = std::fs::read_to_string(path).unwrap();
    let l = load_sources("m.bimowl", &MemLoader([("m.bimowl".into(), src)].into()));
    let p = l.project.unwrap();
    let g = bimowl_geom::build(&p);
    let mut all = nets(&p, &g);
    all.extend(water(&p, &g));
    let level = |l: &Line| (l[0].1 - l[1].1).abs() < 1.0;
    // level pieces of two pipes nearer than they are thick
    let touch = |v: &[Part]| {
        let mut n = 0;
        for (i, a) in v.iter().enumerate() {
            for b in &v[i + 1..] {
                let wet = |x: &Part| matches!(x.medium, Medium::Waste | Medium::Stack);
                let one = (&a.source, a.medium, a.back) == (&b.source, b.medium, b.back);
                if one || a.level != b.level || wet(a) || wet(b) {
                    continue;
                }
                let need = (a.diameter + b.diameter) / 2.0 - 1.0;
                let off = |a: f64, b: f64, c: f64, d: f64| {
                    (c.min(d) - a.max(b)).max(a.min(b) - c.max(d)).max(0.0)
                };
                for s in a.lines.iter().filter(|l| level(l)) {
                    for t in b.lines.iter().filter(|l| level(l)) {
                        let x = off(s[0].0.x, s[1].0.x, t[0].0.x, t[1].0.x);
                        let y = off(s[0].0.y, s[1].0.y, t[0].0.y, t[1].0.y);
                        let z = s[0].1 - t[0].1;
                        n += usize::from(x * x + y * y + z * z < need * need);
                    }
                }
            }
        }
        n
    };
    // pieces of a pipe that hang together by their ends, over all its sizes
    let bits = |v: &[Part], medium: Medium, back: bool, on: &str| {
        let own = v
            .iter()
            .filter(|x| x.medium == medium && x.back == back && x.level == on);
        let own = own.filter(|x| !x.id.to_string().contains("riser"));
        let mut groups: Vec<Vec<(Point2, f64)>> = Vec::new();
        for l in own.flat_map(|x| &x.lines) {
            let near = |a: &(Point2, f64), b: &(Point2, f64)| {
                (a.0.x - b.0.x).abs() + (a.0.y - b.0.y).abs() < 1.0 && (a.1 - b.1).abs() < 8.0
            };
            let (with, rest): (Vec<_>, Vec<_>) = groups
                .into_iter()
                .partition(|g| g.iter().any(|q| l.iter().any(|e| near(q, e))));
            groups = rest;
            groups.push(with.into_iter().flatten().chain(*l).collect());
        }
        groups.len()
    };
    let (before, after) = (straight(&p, &all), parts_of(&p, &all));
    assert!(
        touch(&before) > 20 && touch(&after) == 0,
        "{}",
        touch(&after)
    );
    for (m, back) in [(Medium::Cold, false), (Medium::Hot, false)] {
        for on in ["L00", "L01"] {
            assert_eq!(
                bits(&after, m, back, on),
                bits(&before, m, back, on),
                "{m:?} {on}"
            );
        }
    }
    // upright pieces are told from their foot: IFC extrudes them
    let upright = after
        .iter()
        .flat_map(|x| &x.lines)
        .filter(|l| l[0].0 == l[1].0);
    assert!(upright.clone().count() > 20);
    assert!(upright.into_iter().all(|l| l[1].1 > l[0].1));
    let told = crossed(&p, &after);
    assert!(
        told[0].under > 0 && told[0].deep > 62.0 && told[0].deep < 130.0,
        "{told:?}"
    );
}

/// 12 mm inside, 0.5 m/s: by hand 0.0316 of the pressure of speed for each 12 mm. Quiet water by 64/Re.
#[test]
fn friction_by_hand() {
    use press::{DENSITY, VISCOSITY, friction};
    let kg = DENSITY * 0.5 * std::f64::consts::PI / 4.0 * 0.012 * 0.012;
    let re: f64 = 0.5 * 0.012 / VISCOSITY;
    let by_hand = 0.3164 / re.sqrt().sqrt() / 0.012 * DENSITY / 2.0 * 0.25;
    let pa = friction(0.012, kg, (DENSITY, VISCOSITY));
    assert!(
        (pa - by_hand).abs() < 1e-6 && (300.0..340.0).contains(&pa),
        "{pa}"
    );
    // Hagen and Poiseuille: 32 v eta / d2
    let slow = friction(0.012, kg / 10.0, (DENSITY, VISCOSITY));
    let quiet = 32.0 * 0.05 * VISCOSITY * DENSITY / (0.012 * 0.012);
    assert!((slow - quiet).abs() < 1e-6, "{slow} {quiet}");
}

/// The pump works for the way that takes most: the pieces of it one after the other, there and back.
#[test]
fn the_farthest_radiator_asks_for_the_pump() {
    use press::{BENDS, DENSITY, VALVE, VISCOSITY, flow, friction, ways};
    let (p, _, n) = of(&format!("{HOUSE}{BOILER}"));
    let all = ways(&n[0]);
    assert_eq!(all.len(), 2);
    assert_eq!(p.elements[all[0].to].level, "L01");
    let pa = |size: usize, watts: f64, mm: f64| {
        let (o, w) = SIZES[size];
        friction((o - 2.0 * w) / 1000.0, flow(watts), (DENSITY, VISCOSITY)) * mm / 1000.0
    };
    let there: f64 = (n[0].levels[1].branches.iter().flat_map(|b| &b.legs))
        .map(|l| pa(l.size(Medium::Heating), l.watts, l.length()))
        .sum();
    let up = pa(n[0].risers[0].size(Medium::Heating), 1500.0, 3000.0);
    let whole = (there + up) * 2.0 * (1.0 + BENDS);
    assert!(
        (all[0].pipes - whole).abs() < 1e-6,
        "{} {whole}",
        all[0].pipes
    );
    assert!((all[0].all() - whole - VALVE - press::BOILER).abs() < 1e-9);
}

/// One hot basin over the boiler: all its pipe is one way of 16x2 with 0.07 l/s, then height and 1 bar.
#[test]
fn a_tap_asks_for_friction_height_and_a_bar() {
    use press::{BENDS, TAP, at_once, friction, taps};
    let (p, _, all) = wet(&format!("{}\n{WET}", BOILER.replace("east", "north")));
    let one = taps(&p, &all[1]);
    assert_eq!(one.len(), 1);
    let metres: f64 = all[1].metres(None).values().sum();
    let pipes = friction(0.012, 0.07 * 0.9832, (983.2, 0.474e-6)) * metres * (1.0 + BENDS);
    assert!(
        (one[0].pipes - pipes).abs() < 0.5,
        "{} {pipes}",
        one[0].pipes
    );
    let up = all[1].levels.iter().flat_map(|l| &l.branches);
    let up = up.map(|b| b.up).fold(0.0, f64::max) / 1000.0;
    assert!((one[0].high - 3.0 - up).abs() < 1e-9);
    assert!((one[0].all() - pipes - (3.0 + up) * 9810.0 - TAP).abs() < 0.5);
    // of few taps all run, of many only some
    assert!((at_once(0.1) - 0.1).abs() < 1e-9);
    assert!((at_once(5.0) - 1.069).abs() < 0.01, "{}", at_once(5.0));
}

/// Loops of a warm floor: under the whole free floor, none longer than 100 m, none over itself or another.
#[test]
fn loops_cover_the_floor_and_never_cross() {
    let warm = |more: &str| {
        of(&format!(
            "finish living, laundry floor oak warm 100\n{HOUSE}{BOILER}{more}"
        ))
    };
    let (p, g, _) = warm("");
    assert!(floors::floors(&p, &g).loops.is_empty());
    assert!(
        warnings(&p, &g, &[], &Drops::new())
            .iter()
            .all(|d| d.code != "W0621")
    );
    let (p, g, n) = warm("\n  furnish living: manifold on south as manifold");
    let f = floors::floors(&p, &g);
    assert!(f.loops.len() > 1);
    let name = |i: usize| p.elements[i].name.as_str();
    assert!(n[0].fed.iter().any(|x| name(x.0) == "living.manifold"));
    let flat: Vec<(usize, Point2, Point2)> = (f.loops.iter().enumerate())
        .flat_map(|(k, l)| l.line.windows(2).map(move |w| (k, w[0], w[1])))
        .collect();
    let ring = |i: usize| way::outline(&g.items[i].solids[0].profile);
    for l in &f.loops {
        assert!(l.metres() <= floors::LONGEST, "{}", l.metres());
        assert!(l.lead.is_some());
        let room = ring(l.room);
        assert!(l.line.iter().all(|q| bimowl_geom::poly::inside(*q, &room)));
        // it comes back beside where it began
        let (a, b) = (l.line[0], l.line[l.line.len() - 1]);
        assert!(((a.x - b.x).abs() + (a.y - b.y).abs() - 100.0).abs() < 1.0);
    }
    // all lie along the walls: two of them never come nearer than their distance, but at a corner of both
    let gap = |a: &(usize, Point2, Point2), b: &(usize, Point2, Point2)| {
        let one = |a0: f64, a1: f64, b0: f64, b1: f64| {
            (a0.min(a1) - b0.max(b1))
                .max(b0.min(b1) - a0.max(a1))
                .max(0.0)
        };
        one(a.1.x, a.2.x, b.1.x, b.2.x) + one(a.1.y, a.2.y, b.1.y, b.2.y)
    };
    for (i, a) in flat.iter().enumerate() {
        for (j, b) in flat.iter().enumerate().skip(i + 1) {
            let next = a.0 == b.0 && j == i + 1;
            assert!(next || gap(a, b) > 99.0, "{a:?} {b:?}");
        }
    }
    // by hand: 5 K cooler, 50 W/m2, 12 mm inside
    let l = &f.loops[0];
    let long = l.metres() - 2.0 * l.lead.unwrap() / 1000.0;
    assert!((l.flow() - long * 0.1 * 50.0 / (4180.0 * 5.0)).abs() < 1e-9);
    assert!((5000.0..30_000.0).contains(&l.asks()), "{}", l.asks());
    // metres of the floor over the space between them, less what is too narrow at the walls
    let mut rooms: Vec<usize> = f.loops.iter().map(|l| l.room).collect();
    rooms.dedup();
    let area = |i: &usize| g.items[*i].solids[0].profile.area() / 1e6;
    let all: f64 = rooms.iter().map(area).sum::<f64>() * 10.0;
    let laid: f64 = (flat.iter())
        .map(|(_, a, b)| ((a.x - b.x).abs() + (a.y - b.y).abs()) / 1000.0)
        .sum();
    assert!(laid < all && laid > 0.75 * all, "{laid} of {all}");
    let metres: f64 = f.loops.iter().map(floors::Loop::metres).sum();
    let parts: f64 = floors::parts(&p, &f).iter().map(|x| x.length).sum();
    assert!((parts / 1000.0 - metres).abs() < 1e-6);
    let codes: Vec<_> = warnings(&p, &g, &[], &Drops::new());
    let told: Vec<_> = codes.iter().filter(|d| d.code == "W0621").collect();
    // a warm room on the level above has no manifold there
    assert_eq!(told.len(), f.without.len());
}

/// A manifold two rooms away: loops become shorter, so that none is longer than 100 m with its way.
#[test]
fn far_loops_are_shorter() {
    let long = "finish living floor oak warm 150\nhome living joins L00..L01\noverride L00\n  furnish laundry: boiler on east, manifold on east from south 100";
    let src = format!("{TWO}{long}\n").replace("0 4000 8000", "0 9000 24000");
    let (p, g, _) = built(src);
    let f = floors::floors(&p, &g);
    let lead = f.loops.iter().filter_map(|l| l.lead).fold(0.0, f64::max);
    assert!(lead > 15_000.0, "{lead}");
    for l in &f.loops {
        assert!(l.metres() <= floors::LONGEST, "{}", l.metres());
    }
}
