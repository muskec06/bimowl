// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Every rule on one small model, and the examples lint clean.

use super::*;
use bimowl_core::resolve::{FsLoader, MemLoader, load_sources};

const BAD: &str = r#"building "Lint"
grid x A B C at 0 5000 10000
grid y 1 2 at 0 5000
level L00 at 0 use g
level L01 at 3000 use u
type wall W20 thickness 200 material concrete
type column C40 section 400x400 material concrete
type slab S20 thickness 200 material concrete
type door D90 size 900x2100
template g
  wall W20 along 1 from A to C
  wall W20 along 1 from B to C as dup
  wall W20 along A from 1 to 2
  door D90 in A.1-2 at 0 as d
  space room within A/1 .. B/2 as small
  space room within A/1 .. C/2 as big
  stair width 1000 from A/1+(1000,1000) to A/1+(3000,1000) as st
  column C40 at C/2+(3000,0) as far
template u
  slab S20 within A/1 .. C/2
  column C40 at B/2 as top
"#;

fn run(src: &str) -> Vec<Diagnostic> {
    let l = MemLoader([("m.bimowl".to_string(), src.to_string())].into());
    let loaded = load_sources("m.bimowl", &l);
    let p = loaded
        .project
        .unwrap_or_else(|| panic!("{:?}", loaded.diags));
    lint(&p, &bimowl_geom::build(&p), &loaded.origins)
}

/// Four walls that lean inwards are shorter at the head: a window that fits at the foot may not.
#[test]
fn a_window_stays_clear_of_a_corner_that_closes_in() {
    let src = |at: u32, way: &str| {
        format!(
            "building \"L\"\ngrid x A..B every 6000\ngrid y 1..2 every 6000\nlevel L00 at 0 use t\n\
             level RF at 3000\ntype wall W20 thickness 200 material concrete\n\
             type window F12 size 1200x1200 sill 900\ntemplate t\n  \
             wall W20 loop A/1 B/1 B/2 A/2 lean 900 {way} as box\n  window F12 in box.1 at {at} as w\n"
        )
    };
    let past = |at, way| run(&src(at, way)).iter().any(|d| d.code == "W0503");
    assert!(past(300, "in"));
    assert!(!past(900, "in") && !past(300, "out"));
}

#[test]
fn every_rule_fires_on_its_line() {
    let d = run(BAD);
    let got: Vec<String> = d.iter().map(|d| format!("{} {}", d.line, d.code)).collect();
    for want in [
        "12 W0501", // dup overlaps 1.A-C
        "13 W0502", // A.1-2 ends at A/2 on nothing
        "14 W0503", // door at 0 on A.1-2, which is trimmed at A/1
        "16 W0505", // big overlaps small
        "17 W0506", // no slab opening on L01
        "18 W0507", // 3 m east of axis C
    ] {
        assert!(got.iter().any(|g| g == want), "{want} missing in {got:?}");
    }
}

#[test]
fn a_room_may_lie_in_a_flat() {
    let nested = |usage: &str| {
        let src = format!(
            "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\n\
             region flat within A/1 .. B/2\ntemplate t\n  space flat within flat\n  \
             rooms in flat along x: {usage} 2000, hall rest\n"
        );
        run(&src).iter().filter(|d| d.code == "W0505").count()
    };
    assert_eq!(nested("bath"), 0);
    assert_eq!(nested("flat"), 1, "same usage twice is an overlap");
}

#[test]
fn examples_lint_clean() {
    for ex in [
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
        let path = format!(
            "{}/../../examples/{ex}/main.bimowl",
            env!("CARGO_MANIFEST_DIR")
        );
        let loaded = load_sources(&path, &FsLoader);
        let p = loaded.project.unwrap();
        let d = lint(&p, &bimowl_geom::build(&p), &loaded.origins);
        assert!(d.is_empty(), "{ex}: {d:?}");
    }
}

const CLASH: &str = r#"building "Clash"
grid x A B C at 0 5000 10000
grid y 1 2 3 at 0 5000 10000
level L00 at 0 use g
level L01 at 3000 use g
type wall W20 thickness 200 material masonry
type column C40 section 400x400 material concrete
type beam B30 section 300x500 material concrete
type slab S20 thickness 200 material concrete
template g
  slab S20 within A/1 .. C/3
  column C40 at */*
  column C40 at B/2 as twin
  wall W20 along 1, 3
  wall W20 along A, C
  wall W20 from A/2+(0,2500) to C/2+(0,2500) as part
  wall W20 from B/2+(150,500) to B/2+(150,2000) as beside
  beam B30 along A, B, C
"#;

fn clash_ids(src: &str) -> Vec<(String, String)> {
    let l = MemLoader([("m.bimowl".to_string(), src.to_string())].into());
    let p = load_sources("m.bimowl", &l)
        .project
        .expect("clash model resolves");
    let g = bimowl_geom::build(&p);
    clashes(&p, &g)
        .iter()
        .map(|c| {
            (
                p.elements[c.a].id().to_string(),
                p.elements[c.b].id().to_string(),
            )
        })
        .collect()
}

#[test]
fn clashes_found_and_contacts_skipped() {
    let got = clash_ids(CLASH);
    for (a, b) in [
        ("L00/column/B-2", "L00/column/twin"),
        ("L01/column/B-2", "L01/column/twin"),
        ("L00/wall/beside", "L01/beam/B.2-3"),
    ] {
        assert!(
            got.iter().any(|g| g.0 == a && g.1 == b),
            "{a} x {b} missing in {got:?}"
        );
    }
    // a wall is built round the beam that crosses over it; wall joins, slabs on walls and columns, beams framing into columns and
    // bearing on walls are not clashes
    assert!(
        got.iter()
            .all(|g| !g.0.contains("/slab/") && !g.1.contains("/slab/"))
    );
    assert!(
        !got.iter()
            .any(|g| g.1.contains("beam/A.") || g.1.contains("beam/C."))
    );
    assert_eq!(got.len(), 3, "{got:?}");
    assert!(
        !got.iter()
            .any(|g| g.0.contains("wall/1.") || g.0.contains("wall/A."))
    );
}

#[test]
fn examples_are_clash_free() {
    for ex in [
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
        let path = format!(
            "{}/../../examples/{ex}/main.bimowl",
            env!("CARGO_MANIFEST_DIR")
        );
        let p = load_sources(&path, &FsLoader)
            .project
            .expect("example resolves");
        let g = bimowl_geom::build(&p);
        let c = clashes(&p, &g);
        assert!(
            c.is_empty(),
            "{ex}: {} clashes, first {:?}",
            c.len(),
            c.first()
        );
    }
}

#[test]
fn a_railing_needs_floor_beside_it() {
    let found = run(
        "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\n\
         type slab S thickness 200 material concrete\ntype railing R height 1100\n\
         region all within A/1 .. B/2\nregion hole of all inset 1500\ntemplate t\n  slab S within all\n  \
         void within hole\n  railing R loop all\n  railing R loop hole\n  \
         railing R along 1 offset -500 as out\n",
    );
    let got: Vec<String> = found
        .iter()
        .map(|d| format!("{} {}", d.line, d.code))
        .collect();
    assert_eq!(got, ["13 W0508"]);
}

#[test]
fn a_balcony_needs_a_door() {
    let model = |door: &str| {
        format!(
            "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\n\
             type slab S thickness 200 material concrete\ntype wall W thickness 200 material concrete\n\
             type door D size 900x2100\ntemplate t\n  slab S within A/1 .. B/2\n  \
             wall W along 1, 2\n  wall W along A, B\n{door}  \
             balcony S on 1 between A and B at 500 width 3000 depth 1500\n"
        )
    };
    let codes =
        |src: &str| -> Vec<String> { run(src).into_iter().map(|d| d.code.to_string()).collect() };
    assert_eq!(codes(&model("")), ["W0509"]);
    assert_eq!(
        codes(&model("  door D on 1 between A and B at 4500\n")),
        ["W0509"]
    );
    assert!(codes(&model("  door D on 1 between A and B at 1500\n")).is_empty());
    // a room behind it needs glass to that side: in the door, beside it, or the wall itself
    let room = "  space living within A/1 .. B/2 as living\n";
    let with = |more: &str| {
        let types =
            "type door G size 900x2100 infill glass\ntype window F size 1200x1200 sill 900\n";
        codes(&format!("{types}{}", model(&format!("{room}{more}"))))
    };
    let shut = "  door D on 1 between A and B at 1500\n";
    assert_eq!(with(shut), ["W0557"]);
    assert_eq!(
        with(&format!("{shut}  window F on 2 between A and B\n")),
        ["W0557"]
    );
    assert!(with(&format!("{shut}  window F on 1 between A and B at 4500\n")).is_empty());
    assert!(with("  door G on 1 between A and B at 1500\n").is_empty());
    // or a skylight over it
    let roof = "level R at 3000 use r\ntype window K size 900x900\ntemplate r\n  \
                slab S within A/1 .. B/2\n";
    let under = |more: &str| {
        codes(&format!(
            "type window F size 1200x1200 sill 900\n{}{roof}{more}",
            model(&format!("{room}{shut}"))
        ))
    };
    assert_eq!(under(""), ["W0557"]);
    assert!(under("  window K at A/1+(3000,2500)\n").is_empty());
}

#[test]
fn a_skylight_lies_in_one_face() {
    let codes = |line: &str| -> Vec<String> {
        let src = format!(
            "grid x A..C every 5000\ngrid y 1..3 every 4000\nlevel L at 0\n\
             type slab R thickness 200 material concrete\ntype window SK size 900x1400\n\
             override L\n  {line}\n"
        );
        let all = run(&src).into_iter().map(|d| d.code.to_string());
        all.filter(|c| c == "W0559").collect()
    };
    let roof = "slab R within A/1 .. C/3 fall 50 north south as roof\n  window SK at B/2";
    assert!(codes(&format!("{roof}+(0,-1500)")).is_empty());
    assert_eq!(codes(roof), ["W0559"]);
    assert_eq!(codes(&format!("{roof}+(0,-3800)")), ["W0559"]);
    let flat = "slab R within A/1 .. C/3 as roof\n  window SK at";
    assert!(codes(&format!("{flat} B/2")).is_empty());
    assert_eq!(codes(&format!("{flat} A/2+(200,0)")), ["W0559"]);
}

#[test]
fn a_plot_smaller_than_the_building_is_reported() {
    let src = |margin: u32| {
        format!(
            "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\nsite ground {margin}\n\
             type slab S thickness 200\ntype column C section 400x400\n\
             template t\n  slab S within A/1 .. B/2\n  column C at A/1\n"
        )
    };
    let codes = |s: &str| run(s).iter().map(|d| (d.line, d.code)).collect::<Vec<_>>();
    // the column stands half outside the slab
    assert_eq!(codes(&src(100)), [(9, "W0510")]);
    assert_eq!(codes(&src(200)), []);
}

/// A plot that ends at the axes the walls stand on is one matter, not one for each of them.
#[test]
fn a_plot_that_ends_at_the_axes_is_said_once() {
    let src = "grid x A..C every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\nsite ground 0\n\
               type slab S thickness 200\ntype wall W thickness 300\n\
               template t\n  slab S within A/1 .. C/2\n  wall W along 1, 2\n  wall W along A, C\n";
    let all = run(src);
    let all: Vec<_> = all.iter().filter(|d| d.code == "W0510").collect();
    let said = (all[0].message.clone(), all[0].hint.clone().unwrap());
    assert_eq!(
        (all.len(), said.0.as_str()),
        (
            1,
            "L/wall/1.A-C and 3 more reach up to 150 mm beyond the plot"
        )
    );
    assert!(said.1.contains("150 mm more on the sides"), "{}", said.1);
}

/// `at` taken for the height on the low side: the floor lies in the air there.
#[test]
fn a_floor_in_the_air_is_reported() {
    let src = |at: &str, more: &str| {
        format!(
            "grid x A..B every 9000\ngrid y 1..2 every 9000\nlevel L at 0 use t\nlevel R at 3000\n\
             site ground 6000 at {at} falls 7000 south\ntype slab S thickness 200\ntype wall W thickness 300\n{more}\
             template t\n  slab S within A/1 .. B/2\n"
        )
    };
    let said = |s: &str| {
        let all = run(s).into_iter().filter(|d| d.code == "W0644");
        all.map(|d| d.message).collect::<Vec<_>>()
    };
    // 9 m of 21 m that fall 7 m
    let high = "L/slab/A-1.B-2 lies 2.9 m above the ground in the south, and nothing of the building is below it";
    assert_eq!(said(&src("-100", "")), [high]);
    assert_eq!(said(&src("2900", "")), Vec::<String>::new());
    let cellar =
        "level K at -3200\noverride K\n  wall W loop A/1 .. B/2 as k\n  slab S within A/1 .. B/2\n";
    assert_eq!(said(&src("-100", cellar)), Vec::<String>::new());
}

#[test]
fn trees_in_the_building_are_reported_once_a_row() {
    let src = |trees: &str| {
        format!(
            "grid x A..C every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\nlevel R at 4000\n\
             site ground 5000\nsite trees south {trees}\ntype wall W thickness 200\n\
             template t\n  wall W along *\n"
        )
    };
    let codes = |s: &str| run(s).iter().map(|d| (d.line, d.code)).collect::<Vec<_>>();
    assert_eq!(codes(&src("")), []);
    assert_eq!(codes(&src("gap 4000")), [(9, "W0514")]);
    assert_eq!(codes(&src("gap 2700 height 7000")), []);
}

#[test]
fn a_wardrobe_before_a_camera_is_reported() {
    let src = |shot: &str| {
        format!(
            "grid x A..B every 4000\ngrid y 1..2 every 4000\nlevel L at 0 use t\nlevel R at 2800\n\
             shot a {shot}\ntype wall W thickness 200 material concrete\n\
             template t\n  wall W along *\n  space bedroom within A/1 .. B/2 as bedroom\n  \
             furnish bedroom: wardrobe on east from south 0\n"
        )
    };
    let told = |s: &str| run(&src(s)).iter().any(|d| d.code == "W0643");
    assert!(told("at B/1+(-1200,1000) level L look e"));
    // a shot of the room steps beside it
    assert!(!told("in L/space/bedroom look nw"));
    assert!(!told("in L/space/bedroom look ne"));
}

#[test]
fn cameras_in_walls_looking_away_or_at_night_are_reported() {
    let src = "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\n\
               site latitude 41 longitude 29 zone 3\n\
               shot good from sw sun 06-21 12:00\n\
               shot wall at A/1 level L look ne\n\
               shot away at A/1+(-900,0) level L look w\n\
               shot night from sw sun 06-21 23:00\n\
               type wall W thickness 200 material concrete\n\
               template t\n  wall W along *\n";
    let got: Vec<(u32, &str)> = run(src).iter().map(|d| (d.line, d.code)).collect();
    assert_eq!(got, [(6, "W0511"), (7, "W0512"), (8, "W0513")]);
}

#[test]
fn trees_before_the_building_are_told() {
    let src = |trees: &str| {
        format!(
            "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\nlevel R at 6000\n\
             site latitude 41 longitude 29 zone 3\nsite ground 8000\nsite trees {trees}\nshot garden from s\n\
             type wall W thickness 200 material concrete\ntemplate t\n  wall W along *\n"
        )
    };
    let told = |trees: &str| {
        let all = run(&src(trees));
        all.into_iter().find(|d| d.code == "W0635")
    };
    let d = told("south every 2500 height 5000 gap 5000").unwrap();
    assert!(
        d.message.contains("of the building in garden"),
        "{}",
        d.message
    );
    let hint = d.hint.unwrap();
    assert!(hint.contains("(`eye "), "{hint}");
    assert_eq!(told("north every 2500 height 5000 gap 5000"), None);
    // a hedge that leaves the house in sight, and hides the terrace before it
    let garden = |hedge: &str| {
        told(&format!(
            "north every 9000\nsite paving south size 5000x3000\n{hedge}"
        ))
    };
    assert_eq!(garden(""), None);
    // trees hide it as well, less than most of it
    let text = src("south every 1000 height 2200 gap 1000\nsite paving south size 5000x3000");
    let l = MemLoader([("t.bimowl".to_string(), text)].into());
    let p = load_sources("t.bimowl", &l).project.unwrap();
    let g = bimowl_geom::build(&p);
    let c = bimowl_geom::shots::camera(&p, &g, &p.shots[0]).unwrap();
    let much = bimowl_geom::shots::behind_hedges(&p, &g, &c);
    assert!((0.1..0.67).contains(&much), "{much}");
    let d = garden("site hedge south height 1550").unwrap();
    assert!(
        d.message.contains("% of the terrace or pool"),
        "{}",
        d.message
    );
}

#[test]
fn a_plot_closed_by_hedges_has_a_way_in() {
    let told = |more: &str| {
        let src = format!(
            "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\nlevel R at 6000\n\
             site ground 8000\nsite street south width 7000\n{more}\n\
             type wall W thickness 200 material concrete\ntemplate t\n  wall W along *\n"
        );
        let all = run(&src);
        let d = all.into_iter().find(|d| d.code == "W0636");
        d.map(|d| d.line)
    };
    assert_eq!(told("site hedge south"), Some(7));
    assert_eq!(told("site hedge south gate 800"), Some(7));
    assert_eq!(told("site hedge south gate 1000"), None);
    assert_eq!(told("site hedge south length 9000"), None);
    assert_eq!(told("site hedge north"), None);
    assert_eq!(told("site bed south"), None);
    // the path to the door goes through, and a fence behind the gate closes it again
    let path = "site paving south size 1500x8000";
    assert_eq!(told(&format!("site hedge south\n{path}")), None);
    assert_eq!(
        told("site hedge south gate 1000 at 2000\nsite fence south gap 1500"),
        Some(7)
    );
}

/// One basement with a ramp of 24 m up 3 m, `void` over it and `more` lines.
fn ramp(void: &str, more: &str) -> Vec<String> {
    let src = format!(
        "building \"R\"\ngrid x A..D every 8000\ngrid y 1..2 every 8000\n\
         level B1 at -3000 use base\nlevel L00 at 0 use up\n\
         type slab S20 thickness 200 material concrete\n\
         type beam B50 section 300x500 material concrete\n{more}\n\
         template base\n  slab S20 within A/1 .. D/2\n  \
         ramp width 3500 from A/1+(0,4000) to D/1+(0,4000) as car\n\
         template up\n  slab S20 within A/1 .. D/2\n{void}"
    );
    let d = run(&src);
    d.iter()
        // its guards are looked at elsewhere
        .filter(|d| d.message.contains("ramp") && d.code != "W0577")
        .map(|d| format!("{} {} {}", d.line, d.code, d.message))
        .collect()
}

#[test]
fn a_ramp_needs_height_and_a_gentle_slope() {
    let open = "  void within A/1+(5000,2000) .. D/1+(0,6000) as car\n";
    assert_eq!(ramp(open, ""), Vec::<String>::new());
    // 2800 clear at the foot, 2100 after 5.6 m, 1300 after 12 m
    let short = "  void within A/1+(12000,2000) .. D/1+(0,6000) as car\n";
    let got = ramp(short, "");
    assert_eq!(got.len(), 1, "{got:?}");
    assert!(got[0].contains("W0521 ramp B1/ramp/car has 1") && got[0].contains("L00/slab"));
    assert_eq!(
        ramp(short, "rule ramp headroom min 1200"),
        Vec::<String>::new()
    );
    // a beam across the void
    let beam = format!("{open}  beam B50 along B from 1 to 2\n");
    let got = ramp(&beam, "");
    assert!(
        got.len() == 1 && got[0].contains("under L00/beam"),
        "{got:?}"
    );
    let got = ramp(open, "rule ramp slope max 12");
    assert_eq!(got, ["11 W0520 ramp B1/ramp/car climbs 12.5 %, max 12"]);
}

/// 3200 up on 19 m, half as steep for 3 m at both ends: 20 % between them, 10 % there, so 300 after
/// 3 m and 1000 after 6.5 m; under a slab 250 thick whose hole begins just behind that, 1950 are left.
#[test]
fn a_ramp_with_an_ease_breaks_less() {
    let said = |ease: &str, more: &str| {
        let src = format!(
            "building \"R\"\ngrid x A..D every 8000\ngrid y 1..2 at 0 8000\nlevel B1 at -3200\nlevel L00 at 0\n\
             rule ramp slope max 20\ntype slab S25 thickness 250 material concrete\n{more}\n\
             override B1\n  slab S25 within A/1 .. D/2\n  ramp width 3500 from A/1+(0,4000) to C/1+(3000,4000) {ease} as car\n\
             override L00\n  slab S25 within A/1 .. D/2\n  void within A/1+(6510,2000) .. C/1+(3000,6000) as car\n"
        );
        let l = MemLoader([("m.bimowl".to_string(), src)].into());
        let m = load_sources("m.bimowl", &l);
        let p = m.project.expect("resolves");
        let all = lint(&p, &bimowl_geom::build(&p), &m.origins);
        let all = all
            .iter()
            .filter(|d| ["W0520", "W0521", "W0626"].contains(&d.code));
        all.map(|d| format!("{} {}", d.code, d.message))
            .collect::<Vec<_>>()
    };
    let low = "W0521 ramp B1/ramp/car has 1950 mm under L00/slab/A-1.D-2, min 2100";
    assert_eq!(said("ease 3000", ""), [low]);
    assert_eq!(
        said("ease 3000", "rule ramp headroom min 1950"),
        Vec::<String>::new()
    );
    let bare = "rule ramp headroom min 1000\nrule ramp break max 16";
    assert_eq!(
        said("", bare),
        ["W0626 ramp B1/ramp/car breaks by 16.8 % at its ends, max 16"]
    );
    assert_eq!(said("ease 3000", bare), Vec::<String>::new());
}

/// A 32 x 18 m floor with walls on 1 and A, columns 600x600 every 8 m, and `more` lines.
/// Bays of every row, and what the lint says about them.
fn park(more: &str) -> (Vec<usize>, Vec<String>) {
    let src = format!(
        "building \"P\"\ngrid x A..E every 8000\ngrid y 1..3 at 0 9000 18000\n\
         level B1 at -3000 use base\nlevel L00 at 0\n\
         type slab S20 thickness 200 material concrete\n\
         type wall W20 thickness 200 material concrete\n\
         type column C60 section 600x600 material concrete\n\
         rule parking aisle min 3000\n\
         template base\n  slab S20 within A/1 .. E/3\n  wall W20 along 1\n  wall W20 along A\n{more}"
    );
    let l = MemLoader([("m.bimowl".to_string(), src)].into());
    let m = load_sources("m.bimowl", &l);
    let p = m.project.unwrap_or_else(|| panic!("{:?}", m.diags));
    let g = bimowl_geom::build(&p);
    let rows = g.items.iter().filter(|i| i.kind == Kind::Parking);
    let said = lint(&p, &g, &m.origins);
    let said = said.iter().filter(|d| d.message.contains("parking"));
    (
        rows.map(|i| i.solids.len()).collect(),
        said.map(|d| format!("{} {}", d.code, d.message)).collect(),
    )
}

#[test]
fn bays_stand_between_what_is_there() {
    // 31.9 m from the face of the wall on A: 12 bays of 2.5 m
    let (n, said) = park("  parking along 1 from A to E aisle north\n");
    assert_eq!((n, said), (vec![12], vec![]));
    // columns on the line leave 7.4 m in every field: 2 bays, or 3 narrow ones
    let columns = "  column C60 at */1..2\n";
    let row = "  parking along 1 from A to E aisle north 3000";
    assert_eq!(park(&format!("{columns}{row}\n")).0, [8]);
    assert_eq!(park(&format!("{columns}{row} size 2400x5000\n")).0, [12]);
    // a void takes bays away, and so does the row that was there first
    let void = "  void within B/1 .. C/2 as lift\n";
    assert_eq!(park(&format!("{void}{row}\n")).0, [3 + 6]);
    let cross = "  parking along A from 1 to 3 aisle east 3000\n";
    let (n, _) = park(&format!("{row}\n{cross}"));
    assert_eq!(n, [12, 5]);
    // cars do not turn into a bay from 2.5 m
    let (_, said) = park("  parking along 1 from A to E aisle north 2500\n");
    assert_eq!(
        said,
        ["W0522 aisle of B1/parking/1.A-E is 2500 mm wide, min 3000"]
    );
    // no floor beyond axis E, and none south of 1
    let out = "  parking along 3 from A to E aisle north as out\n";
    let (n, said) = park(out);
    assert_eq!(n, [0]);
    assert_eq!(said, ["W0523 no parking bay fits in B1/parking/out"]);
}

#[test]
fn an_aisle_keeps_its_width() {
    // 5.1 m of wall and bay, columns from 8.7 m: 3.6 m
    let columns = "  column C60 at */1..2\n";
    let (_, said) = park(&format!(
        "{columns}  parking along 1 from A to E aisle north\n"
    ));
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].starts_with("W0522 aisle of B1/parking/1.A-E is 3600 mm wide at B1/column/"));
    assert!(said[0].ends_with("asked 6000"));
    let (_, said) = park(&format!(
        "{columns}  parking along 1 from A to E aisle north 3600\n"
    ));
    assert_eq!(said, Vec::<String>::new());
    // two rows share the aisle between them
    let rows = "  parking along 1 from A to E aisle north\n  \
                parking along 3 from A to E aisle south\n";
    assert_eq!(park(rows), (vec![12, 12], vec![]));
}

#[test]
fn a_wall_may_end_with_the_ramp_it_guards() {
    let codes = |y: u32| {
        let src = format!(
            "building \"P\"\ngrid x A..E every 8000\ngrid y 1..2 every 9000\n\
             level B1 at -3000 use base\nlevel L00 at 0\n\
             type slab S20 thickness 200 material concrete\n\
             type wall W20 thickness 200 material concrete\n\
             template base\n  slab S20 within A/1 .. E/2\n\
             \x20 ramp width 3000 from A/1+(500,3000) to D/1+(0,3000) as car\n\
             \x20 wall W20 from A/1+(500,{y}) to D/1+(0,{y}) as side\n"
        );
        let l = MemLoader([("m.bimowl".to_string(), src)].into());
        let m = load_sources("m.bimowl", &l);
        let p = m.project.unwrap_or_else(|| panic!("{:?}", m.diags));
        let said = lint(&p, &bimowl_geom::build(&p), &m.origins);
        said.iter().filter(|d| d.code == "W0502").count()
    };
    assert_eq!(codes(4600), 0);
    // both ends, in one line (×2)
    assert_eq!(codes(5000), 1);
}

/// A floor whose front bows 2.5 m beyond axis 1, and `more` lines on it.
fn bowed(more: &str) -> String {
    format!(
        "building \"B\"\ngrid x A..E every 8000\ngrid y 1..2 every 8000\n\
         level L00 at 0 use hall\nlevel L01 at 4500 use top\n\
         type slab S20 thickness 200 material concrete\n\
         type wall CW thickness 150 material glass mullion 50 every 1500\n\
         type wall W20 thickness 200 material masonry\n\
         type column R45 diameter 450 material concrete\n\
         type beam B40 section 400x700 material concrete\n\
         type door D90 size 900x2100\n\
         template hall\n  slab S20 outline A/1 arc 2500 E/1 E/2 A/2 as floor\n  \
         wall CW from A/1 arc 2500 to E/1 height 3800 as front\n  \
         door D90 in front at 15000 as main\n{more}\
         template top\n  beam B40 from A/1 arc 1200 to E/1 as bow\n  \
         beam B40 from B/1+(0,-900) to B/2 as rib\n"
    )
}

#[test]
fn what_stands_on_a_bowed_floor_is_not_outside() {
    let columns = "  column R45 at B/1+(0,600), D/1+(0,600) lean 1500 south as side\n";
    let src = bowed(columns);
    let l = MemLoader([("m.bimowl".to_string(), src.clone())].into());
    let said = load_sources("m.bimowl", &l).diags;
    assert!(said.iter().all(|d| d.code != "W0102"), "{said:?}");
    let outside = |src: &str| -> Vec<String> {
        let v = run(src).into_iter().filter(|d| d.code == "W0507");
        v.map(|d| d.message).collect()
    };
    assert_eq!(outside(&src), Vec::<String>::new());
    // the bow ends before this one
    let far = bowed("  column R45 at B/1+(0,-3500) as far\n");
    assert_eq!(
        outside(&far),
        ["L00/column/far lies more than 1 m outside the grid"]
    );
    // heads 2 mm off the line of the beam meet it all the same
    assert_eq!(clash_ids(&src), []);
}

#[test]
fn a_wall_into_a_beam_says_how_high_it_may_be() {
    let src = bowed("  wall W20 from B/1+(200,1000) to B/1+(200,4000) as wall\n");
    let l = MemLoader([("m.bimowl".to_string(), src)].into());
    let p = load_sources("m.bimowl", &l).project.expect("resolves");
    let found = clashes(&p, &bimowl_geom::build(&p));
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].under, Some(3800.0));
    // one that crosses it is built round it
    let over = bowed("  wall W20 from A/1+(0,4000) to C/1+(0,4000) as wall\n");
    assert_eq!(clash_ids(&over), []);
}

#[test]
fn a_ceiling_hides_beams_and_clears_doors() {
    let src = |drop: u32| {
        format!(
            "building \"C\"\ngrid x A..C every 5000\ngrid y 1..2 every 5000\n\
             level L00 at 0 use t\nlevel RF at 3000 use r\n\
             type wall W thickness 200 material masonry\n\
             type slab S thickness 200 material concrete\n\
             type beam B section 300x500 material concrete\ntype door D size 900x2400\n\
             finish office ceiling board drop {drop}\n\
             template t\n  slab S within A/1 .. C/2\n  wall W along 1, 2\n  wall W along A, C\n  \
             door D on 1 between A and B\n  space office within A/1 .. C/2\n\
             template r\n  slab S within A/1 .. C/2\n  beam B along *\n"
        )
    };
    let said = |drop: u32| {
        let all = run(&src(drop)).into_iter().filter(|d| d.code == "W0526");
        all.map(|d| d.message).collect::<Vec<_>>()
    };
    // the beam ends at 2500, the door at 2400
    assert_eq!(
        said(100),
        ["beam RF/beam/B.1-2 shows 200 mm below the ceiling of L00/space/A-1.C-2"]
    );
    assert_eq!(said(350), Vec::<String>::new());
    assert_eq!(
        said(500),
        ["ceiling of L00/space/A-1.C-2 at 2300 is below the head of L00/door/1.A-B at 2400"]
    );
}

#[test]
fn glass_reaches_the_slab() {
    let src = |high: &str| {
        format!(
            "building \"G\"\ngrid x A..B every 6000\ngrid y 1..2 every 6000\n\
             level L00 at 0 use t\nlevel RF at 3500 use r\n\
             type wall CW thickness 150 material glass every 1500\n\
             type slab S thickness 250 material concrete\n\
             template t\n  slab S within A/1 .. B/2\n  wall CW along * {high}\n\
             template r\n  slab S within A/1 .. B/2\n"
        )
    };
    let said = |high: &str| {
        let mut all = run(&src(high)).into_iter().filter(|d| d.code == "W0527");
        all.next().map(|d| (d.message, d.hint.unwrap_or_default()))
    };
    let (msg, hint) = said("height 3000").unwrap();
    assert!(msg.contains("stops 250 mm below RF/slab/"), "{msg}");
    assert_eq!(hint, "leave `height` out, or height 3250");
    // up to the slab, past it, and a parapet
    for high in ["height 3250", "", "height 1100"] {
        assert_eq!(said(high), None, "{high}");
    }
}

const SHAFT: &str = r#"building "Shaft"
grid x A B C at 0 6000 12000
grid y 1 2 3 at 0 6000 12000
type wall W20 thickness 200 material concrete
type slab S20 thickness 200 material concrete
type column C40 section 400x400 material concrete
type beam B30 section 300x500 material concrete
type door D80 size 800x2100
levels L00..L02 from 0 step 3000 use typical
level RF at 9000 use roof
region bay within A/1 .. B/2 east 1200 inset 0x2000
shaft riser within bay levels L00..RF for air, water
template typical
  slab S20 within A/1 .. C/3
  wall W20 loop bay as r
  door D80 in r.4 at 600 as hatch
template roof
  slab S20 within A/1 .. C/3
override L01
"#;

#[test]
fn a_blocked_shaft_gives_one_warning() {
    let of = |line: &str| -> Vec<String> {
        let d = run(&format!("{SHAFT}  {line}\n")).into_iter();
        d.map(|d| format!("{} {}", d.code, d.message)).collect()
    };
    assert_eq!(of("space office within A/1 .. C/3"), Vec::<String>::new());
    // on its edge, or beside it
    assert_eq!(of("beam B30 along B from 1 to 3"), Vec::<String>::new());
    let in_it = |line: &str| {
        let shaft = of(line).into_iter();
        shaft.filter(|m| m.contains("shaft")).collect::<Vec<_>>()
    };
    for (line, want) in [
        (
            "beam B30 from A/1+(0,3000) to C/1+(0,3000) as low",
            "W0528 L01/beam/low stands in shaft riser",
        ),
        (
            "wall W20 from A/1+(0,3000) to C/1+(0,3000) as low",
            "W0528 L01/wall/low stands in shaft riser",
        ),
        (
            "column C40 at B/1+(-600,3000) as mid",
            "W0528 L01/column/mid stands in shaft riser",
        ),
        (
            "stair width 900 from B/1+(-600,2100) to B/1+(-600,3900) as st",
            "W0528 L01/stair/st stands in shaft riser",
        ),
        (
            "slab S20 within B/1+(-500,0) .. C/3 as two",
            "W0528 L01/slab/two covers a part of shaft riser",
        ),
        (
            "void within bay as again",
            "W0528 L01/opening/again opens the floor again in shaft riser",
        ),
        (
            "remove door hatch",
            "W0529 shaft riser has no door or opening into it on L01",
        ),
    ] {
        assert_eq!(in_it(line), [want], "{line}");
    }
    // one stack that stands open where people work, and the end of its line that boxes it in
    let stack = |end: &str| {
        let line = format!(
            "shaft riser within A/1+(600,3000) .. A/1+(900,3300) levels L00..RF for drain{end}"
        );
        let old = "shaft riser within bay levels L00..RF for air, water";
        let text = format!("{SHAFT}  space office within A/1 .. C/3 as desks\n");
        let l = MemLoader([("m.bimowl".to_string(), text.replace(old, &line))].into());
        let loaded = load_sources("m.bimowl", &l);
        let p = loaded.project.unwrap();
        let d = lint(&p, &bimowl_geom::build(&p), &loaded.origins);
        assert_eq!(d.len(), 0, "{d:?}");
        super::bare_stacks(&p)
    };
    let open = stack("").unwrap();
    assert!(
        open.contains("riser in L01/space/desks; `cased W20`"),
        "{open}"
    );
    assert_eq!(stack(" cased W20"), None);
    let bath = open.replace("desks", "tub");
    let bath_says = |usage: &str| {
        let line = "shaft riser within A/1+(600,3000) .. A/1+(900,3300) levels L00..RF for drain";
        let old = "shaft riser within bay levels L00..RF for air, water";
        let text = format!("{SHAFT}  space {usage} within A/1 .. C/3 as tub\n");
        let l = MemLoader([("m.bimowl".to_string(), text.replace(old, line))].into());
        super::bare_stacks(&load_sources("m.bimowl", &l).project.unwrap())
    };
    assert_eq!(bath_says("bath"), Some(bath));
    assert_eq!(bath_says("storage"), None);
    // a stair well has no media: its stair stands in it and nobody reaches into it
    let well = SHAFT.replace(" for air, water", "");
    let d = run(&format!("{well}  remove door hatch\n"));
    assert_eq!(d.len(), 0, "{d:?}");
}

/// Two shafts side by side, one deeper than the other: their casings meet, whatever the difference.
#[test]
fn casings_of_two_shafts_meet() {
    for (deep, second) in [(500, 550), (900, 550), (450, 550), (900, 650)] {
        let src = format!(
            "building \"Two\"\ngrid x A B at 0 6000\ngrid y 1 2 at 0 5000\nlevel L00 at 0 use low\n\
             level RF at 3000\ntype wall W20 thickness 200 material masonry\n\
             type wall IW thickness 100 material board\n\
             shaft soil within A/1+(100,100) .. A/1+(450,450) levels L00..RF for drain cased IW\n\
             shaft vent within A/1+({second},100) .. A/1+(900,{deep}) levels L00..RF for air cased IW\n\
             template low\n  wall W20 loop A/1 .. B/2 as w\n"
        );
        let l = MemLoader([("m.bimowl".to_string(), src)].into());
        let loaded = load_sources("m.bimowl", &l);
        let p = loaded
            .project
            .unwrap_or_else(|| panic!("{:?}", loaded.diags));
        let d = lint(&p, &bimowl_geom::build(&p), &loaded.origins);
        let ends: Vec<_> = d.iter().filter(|d| d.code == "W0502").collect();
        assert!(ends.is_empty(), "{deep} {second}: {ends:?}");
        let cases = p
            .elements
            .iter()
            .filter(|e| e.name.contains('.') && e.kind() == Kind::Wall);
        // one wall between them, not two
        let n = cases.filter(|e| !e.name.starts_with("w.")).count();
        assert_eq!(n, 4, "{deep} {second}");
    }
}

/// Columns, beams, walls and the ground (W0536 to W0538), and which side of a wall is outside.
#[test]
fn members_fit_each_other_and_the_ground() {
    let base = "grid x A B at 0 6000\ngrid y 1 2 at 0 6000\n\
        type slab S20 thickness 200 material concrete\n\
        type wall W20 thickness 200 material masonry\ntype wall W30 thickness 300 material masonry\n\
        type column C30 section 300x300 material concrete\n\
        type beam N30 section 300x500 material concrete\n\
        type beam W50 section 500x500 material concrete\n\
        type beam W90 section 900x400 material concrete\n\
        level L00 at 0 use low\nlevel L01 at 3500 use up\nsite ground 5000 at -100\n";
    let src = |low: &str, beam: &str, more: &str| {
        format!(
            "{base}template low\n  {low}\n  column C30 at */*\n{more}\
             template up\n  slab S20 within A/1 .. B/2\n  beam {beam} along 1, 2\n"
        )
    };
    let floor = "slab S20 within A/1 .. B/2 as s";
    let codes = |s: &str| -> Vec<String> {
        let all = run(s).into_iter().filter(|d| d.code >= "W0536");
        all.map(|d| format!("{} {}", d.code, d.message)).collect()
    };
    assert!(codes(&src(floor, "N30", "")).is_empty());
    let small = "slab S20 outline A/1 B/1 B/2+(0,-2000) B/2+(-2000,-2000) B/2+(-2000,0) A/2 as s";
    let loose = "W0536 1 column on L00 end 100 mm above the ground with no floor under them: B-2";
    assert_eq!(codes(&src(small, "N30", "")), [loose]);
    // without a word about the ground nobody knows
    let quiet = src(small, "N30", "").replace("site ground 5000 at -100\n", "");
    assert!(codes(&quiet).is_empty());
    let wide = "W0538 2 beams of type W90 are far wider than column C30 under them: 1.A-B, 2.A-B";
    assert_eq!(codes(&src(floor, "W90", "")), [wide]);
    assert!(
        codes(&src(floor, "W50", "")).is_empty(),
        "a little wider is built"
    );
    let ring =
        |w: &str| format!("  wall {w} along 1, 2 from A to B\n  wall {w} along A, B from 1 to 2\n");
    let proud = codes(&src(floor, "N30", &ring("W20")));
    assert_eq!(proud.len(), 0, "50 mm is meant: {proud:?}");
    let mid =
        src(floor, "N30", &ring("W20")).replace("wall W20 thickness 200", "wall W20 thickness 240");
    let proud = codes(&mid);
    assert!(
        proud.len() == 1
            && proud[0].starts_with(
                "W0537 4 columns of type C30 stand 30 mm proud of the outside of wall W20"
            ),
        "{proud:?}"
    );
    assert!(codes(&src(floor, "N30", &ring("W30"))).is_empty());

    // a room under a floor that reaches out over a terrace on all sides
    let room = "  wall W20 from A/1+(1500,1500) to B/1+(-1500,1500) as s1\n  \
        wall W20 from B/1+(-1500,1500) to B/2+(-1500,-1500) as e1\n  \
        wall W20 from B/2+(-1500,-1500) to A/2+(1500,-1500) as n1\n  \
        wall W20 from A/2+(1500,-1500) to A/1+(1500,1500) as w1\n  \
        wall W20 from A/1+(3000,1500) to A/2+(3000,-1500) as mid\n";
    let text = src(floor, "N30", room);
    let l = MemLoader([("m.bimowl".to_string(), text)].into());
    let p = load_sources("m.bimowl", &l).project.unwrap();
    let g = bimowl_geom::build(&p);
    let faces = outward(&p, &g);
    let of = |n: &str| faces[p.elements.iter().position(|e| e.name == n).unwrap()];
    // drawn counter-clockwise: outside is on the right
    for n in ["s1", "e1", "n1", "w1"] {
        assert_eq!(of(n), Some(false), "{n}");
    }
    assert_eq!(of("mid"), None);
}

/// 3000 mm are 18 risers of 166.7: under a slab of 200 the fifth step has 1967 mm, the fourth 2133.
#[test]
fn stairs_have_headroom() {
    let told = |from: u32, more: &str| {
        let all = run(&format!(
            "grid x A..B every 9000\ngrid y 1..2 every 4000\nlevel L00 at 0\nlevel L01 at 3000\n\
             type slab S20 thickness 200 material concrete\n{more}override L00\n  \
             slab S20 within A/1 .. B/2\n  stair from A/1+(1000,2000) to A/1+(6040,2000) as st\n\
             override L01\n  slab S20 within A/1 .. B/2 as floor\n  \
             void in floor within A/1+({from},1300) .. A/1+(6800,2700) as hole\n"
        ));
        let all = all.into_iter().filter(|d| d.code == "W0554");
        all.map(|d| d.message).collect::<Vec<_>>()
    };
    let four = 1000 + 4 * 280;
    assert_eq!(told(four, ""), [""; 0]);
    let said = told(four + 280, "");
    let want = "stair L00/stair/st has 1967 mm over its steps under L01/slab/floor, min 2000";
    assert_eq!(said, [want]);
    assert_eq!(told(four + 280, "rule stair headroom min 1900\n"), [""; 0]);
    assert_eq!(told(four, "rule stair headroom min 2200\n").len(), 1);
}

/// A corridor behind an office (W0553), and with a door of its own to the outside.
#[test]
fn a_corridor_behind_a_room_is_told() {
    let house = |door: &str| {
        run(&format!(
            "grid x A..D every 5000\ngrid y 1..2 every 4000\nlevel L00 at 0\nlevel L01 at 3000\n\
             type wall W20 thickness 200 material masonry\ntype door D90 size 900x2100\n\
             type slab S20 thickness 200 material concrete\noverride L00\n  \
             slab S20 within A/1 .. D/2\n  wall W20 along 1, 2\n  wall W20 along A..D\n  \
             door D90 on 1 between A and B\n  door D90 on B between 1 and 2\n  \
             door D90 on C between 1 and 2\n  {door}\n  space office within A/1 .. B/2\n  \
             space corridor within B/1 .. C/2\n  space wc within C/1 .. D/2\n"
        ))
    };
    let told = |door: &str| {
        let all = house(door).into_iter().filter(|d| d.code == "W0553");
        all.map(|d| d.message).collect::<Vec<_>>()
    };
    let said = told("");
    assert_eq!(said.len(), 1);
    assert!(
        said[0].ends_with("is reached only through L00/space/A-1.B-2"),
        "{said:?}"
    );
    assert!(told("door D90 on 2 between B and C").is_empty());
}

/// Rooms nobody can enter (W0539).
#[test]
fn rooms_can_be_entered() {
    let src = |level: &str, more: &str| {
        format!(
            "building \"T\"\ngrid x A..D every 5000\ngrid y 1..2 every 5000\nlevel L00 at 0\n{level}\n\
             type wall W20 thickness 200 material concrete\ntype slab S20 thickness 200 material concrete\n\
             type door D90 size 900x2100\ntype window F size 900x2100 sill 0\ntemplate t\n  slab S20 within A/1 .. D/2\n  \
             wall W20 along 1, 2\n  wall W20 along A..D\n  space office within A/1 .. B/2 as west\n  \
             space store within B/1 .. C/2 as mid\n  space office within C/1 .. D/2 as east\n{more}"
        )
    };
    let w = |s: String| -> Vec<String> {
        run(&s)
            .iter()
            .filter(|d| d.code == "W0539")
            .map(|d| d.message.clone())
            .collect()
    };
    let shut = |s: &str| format!("L00/space/{s} cannot be entered from a stair, a ramp or outside");
    let low = |more: &str| src("", more).replace("level L00 at 0\n", "level L00 at 0 use t\n");
    // one door outside, one between: the third room is shut; a window is no way in
    let two = "  door D90 on 1 between A and B\n  door D90 on B between 1 and 2\n  window F on 1 between C and D\n";
    assert_eq!(w(low(two)), [shut("east")]);
    // an opening to the floor will do, a hatch will not
    let hole =
        |sill: u32| format!("{two}  opening on C between 1 and 2 size 900x2100 sill {sill}\n");
    assert_eq!(w(low(&hole(0))), [""; 0]);
    assert_eq!(w(low(&hole(900))), [shut("east")]);
    // an open plan is one room
    let open = |s: String| s.replace("along A..D", "along A, B, D");
    assert_eq!(w(open(low(two))), [""; 0]);
    // upstairs a door to the air is no way out, a stair is
    let up = |core: &str| {
        let s = src("level L01 at 3000 use t\nlevel L02 at 6000", two);
        s.replace("level L00 at 0\n", "level L00 at 0 use t\n")
            + &format!("  stair width 1000 from {core} as st\n")
    };
    let west = w(up("A/1+(1000,2500) to A/1+(4000,2500)"));
    assert_eq!(west, [shut("east") + " (×2)"]);
    let east = w(up("C/1+(1000,2500) to C/1+(4000,2500)"));
    let both = "L01/space/west and 1 more cannot be entered from a stair, a ramp or outside";
    assert_eq!(east, [both]);
}

/// The furnished flat is clean; a piece without a place is reported.
#[test]
fn furniture_without_a_place() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/flat/main.bimowl"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let said = |text: String| {
        let mut l = MemLoader::default();
        l.0.insert("t.bimowl".to_string(), text);
        let p = load_sources("t.bimowl", &l).project.expect("resolves");
        let found = lint(&p, &bimowl_geom::build(&p), &[]).into_iter();
        found
            .map(|d| format!("{} {}", d.code, d.message))
            .collect::<Vec<_>>()
    };
    assert_eq!(said(text.clone()), [""; 0]);
    let many = text.replace("chair x6 around table", "chair x7 around table");
    let many = said(many);
    assert_eq!(many.len(), 1, "{many:?}");
    assert!(
        many[0].starts_with("W0540 L00/piece/kitchen.chair.1 has no place: a table of 1600x900 has room for 6 of them"),
        "{many:?}"
    );
}

/// Each way a room cannot be used, wrong and right (W0541 to W0544).
#[test]
fn rooms_can_be_used() {
    let said = |pieces: &str| {
        let text = format!(
            "building \"Use\"\ngrid x A B C at 0 5000 9000\ngrid y 1 2 at 0 5000\n\
             level L0 at 0 use t\nlevel L1 at 3000\n\
             type wall W20 thickness 200 material masonry\n\
             type column C40 section 400x400 material concrete\n\
             type door D90 size 900x2100\ntype window F18 size 1800x1500 sill 900\ntemplate t\n  \
             slab S20 within A/1 .. C/2\n  wall W20 along 1, 2 from A to C\n  \
             wall W20 along A, B, C from 1 to 2\n  \
             door D90 on 1 between A and B at 700 as entry\n  \
             door D90 on B between 1 and 2 at 700 as inner\n  \
             window F18 on 2 between A and B\n  \
             space living within A/1 .. B/2 as living\n  \
             space bath within B/1 .. C/2 as bath\n{pieces}"
        );
        let text = format!("type slab S20 thickness 200 material concrete\n{text}");
        let mut l = MemLoader::default();
        l.0.insert("t.bimowl".to_string(), text);
        let loaded = load_sources("t.bimowl", &l);
        let p = loaded
            .project
            .unwrap_or_else(|| panic!("{:?}", loaded.diags));
        let d = lint(&p, &bimowl_geom::build(&p), &loaded.origins).into_iter();
        let d = d.filter(|d| ("W0541".."W0545").contains(&d.code));
        d.map(|d| format!("{} {}", d.code, d.message))
            .collect::<Vec<_>>()
    };
    let none: [&str; 0] = [];
    for (wrong, says, right) in [
        // in a wall, a column, another piece, out of the room
        (
            "furnish bath: basin on south, shelf before basin gap 4200",
            "W0541 L0/piece/bath.shelf stands in L0/wall/2.A-C",
            "furnish bath: basin on south from east 300",
        ),
        (
            "furnish living: panel along east",
            "W0541 L0/piece/living.panel covers L0/door/",
            "furnish living: panel along west, sofa on west, curtain along north",
        ),
        (
            "column C40 at A/1+(2500,2500) as mid\n  furnish living: table centre",
            "W0541 L0/piece/living.table stands in L0/column/mid",
            "column C40 at A/1+(4600,2500) as mid\n  furnish living: table centre",
        ),
        (
            "furnish bath: bath along north, basin on west from north 200",
            "W0541 L0/piece/bath.basin stands in L0/piece/bath.bath",
            "furnish bath: bath along north, basin on west from north 1000",
        ),
        // the leaf of a door
        (
            "furnish living: wardrobe on south from west 300",
            "W0542 L0/door/entry opens against L0/piece/living.wardrobe",
            "furnish living: wardrobe on west from north 300",
        ),
        // right before a door, on the side it does not open to
        (
            "furnish bath: shelf on west from south 800",
            "W0542 L0/piece/bath.shelf stands in the way of L0/door/inner",
            "furnish bath: basin on south from east 300",
        ),
        // the way to the other door
        (
            "furnish living: bed on south from west 1900 gap 200 as a, bed on north from west 1900 as b",
            "W0543 the way in L0/space/living to L0/door/inner is about 400 mm wide at L0/piece/living.a, min 600",
            "furnish living: bed on north from west 1900",
        ),
        // a shaft in the corner of a room; one in walls of its own has a door that opens into it
        (
            "furnish bath: basin on south from east 150\nshaft s within C/1+(-700,100) .. C/1+(-200,500) levels L0..L1 for drain",
            "W0541 L0/piece/bath.basin stands in shaft s",
            "furnish bath: basin on south from east 800\nshaft s within C/1+(-700,100) .. C/1+(-200,500) levels L0..L1 for drain",
        ),
        (
            "furnish living: sofa on west\nshaft s within A/1+(800,200) .. A/1+(1200,600) levels L0..L1 for air",
            "W0542 L0/door/entry opens against shaft s",
            "wall W20 from C/1+(-1300,0) to C/1+(-1300,1300) as bx\n  wall W20 from C/1+(-1300,1300) to C/1+(0,1300) as by\n  door D90 in by at 200 as hatch\nshaft s within C/1+(-1200,100) .. C/1+(-100,1200) levels L0..L1 for air",
        ),
        // before a toilet, behind a chair
        (
            "furnish bath: toilet on north, basin before toilet gap 300",
            "W0544 L0/piece/bath.toilet has 300 mm free before it, min 530: L0/piece/bath.basin is there",
            "furnish bath: toilet on north, basin before toilet gap 600",
        ),
        (
            "furnish living: table on west from north 800, chair x6 around table",
            "W0541 L0/piece/living.chair.1 stands in L0/wall/A.1-2",
            "furnish living: table centre look east, chair x6 around table",
        ),
        (
            "furnish living: table on north gap 700, chair x4 around table",
            "W0544 L0/piece/living.chair.1 has 130 mm free behind it, min 240: L0/wall/2.A-C is there",
            "furnish living: table on north gap 900, chair x4 around table",
        ),
        (
            // the short arm stands at the end it is placed from; the notch is free
            "furnish living: corner-sofa on north from west 0, armchair on west from north 1200",
            "W0541 L0/piece/living.armchair stands in L0/piece/living.corner-sofa",
            "furnish living: corner-sofa on north from east 0, armchair on west from north 1200, coffee-table before corner-sofa",
        ),
    ] {
        let found = said(&format!("  {wrong}\n"));
        assert!(
            found.iter().any(|x| x.starts_with(says)),
            "{wrong}: {found:#?}"
        );
        assert_eq!(said(&format!("  {right}\n")), none, "{right}");
    }
}

const HOME: &str = r#"building "Rules"
grid x A B C at 0 3000 7000
grid y 1 2 at 0 3000
level L00 at 0 use g
level L01 at 3000 use r
type wall W20 thickness 200 material concrete
type slab S20 thickness 200 material concrete
type door D90 size 900x2100
type railing R9 height 900
template g
  slab S20 within A/1 .. C/2
  wall W20 along 1, 2
  wall W20 along A, B, C
  door D90 on 1 between A and B as front
  door D90 on B between 1 and 2 as inner
  railing R9 along 1 offset -500 as rail
  space bedroom within A/1 .. B/2 as a.small
  space bedroom within B/1 .. C/2 as a.large
template r
  slab S20 within A/1 .. C/2
"#;

fn rules(lines: &str) -> Vec<String> {
    let d = run(&format!("{HOME}{lines}\n"));
    let d = d.into_iter().filter(|d| d.code == "W0547");
    d.map(|d| format!("{} | {}", d.message, d.hint.unwrap_or_default()))
        .collect()
}

/// 3000 x 3000 and 4000 x 3000 between axes, walls of 200 all round: 7.84 and 10.64 m², 2800 wide.
#[test]
fn rooms_are_measured_between_their_walls() {
    let said = rules("rule room area min 9 for bedroom");
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(
        said[0].starts_with("L00/space/a.small misses its rules: net area 7.84 m2 (min 9) |"),
        "{said:?}"
    );
    // one of them is enough for a home
    assert!(rules("rule room area min 9 for one bedroom").is_empty());
    let said = rules("rule room area min 11 for one bedroom");
    assert!(
        said[0]
            .starts_with("L00/space/a.large, the largest of 2, misses its rules: net area 10.64"),
        "{said:?}"
    );
    assert!(rules("rule room width min 2800").is_empty());
    let said = rules("rule room width min 2810");
    assert!(
        said.len() == 2 && said[0].contains("narrow side 2800 mm (min 2810)"),
        "{said:?}"
    );
}

#[test]
fn types_are_told_once_and_a_rule_says_where_it_is_from() {
    let said = rules("rule door width min 900 by \"our book 4\"\nrule railing height min 1100");
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(
        said[0].starts_with(
            "door type D90 (2, first L00/door/front) misses its rules: clear width 800 mm (min 900)"
        ),
        "{said:?}"
    );
    assert!(
        said[0].ends_with("rule door width min … (our book 4)"),
        "{said:?}"
    );
    assert!(said[1].contains("height 900 mm (min 1100)"), "{said:?}");
}

/// The pack speaks about uses that are there, and a line of the model goes before its own.
#[test]
fn a_pack_gives_way_to_the_model() {
    let said = rules("rules tr");
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said.iter().all(|s| s.contains("rules tr)")), "{said:?}");
    let own =
        "rules tr\nrule door width min 800\nrule door height min 2000\nrule railing height min 900";
    assert!(rules(own).is_empty());
    for p in bimowl_core::model::PACKS {
        let (file, said) = bimowl_core::lang::parse(p.name, p.text);
        assert!(said.is_empty(), "{said:?}");
        assert_eq!(file.stmts.len(), p.rules().len());
        let by = |k: &bimowl_core::lang::ast::StmtKind| {
            matches!(k, bimowl_core::lang::ast::StmtKind::By { .. })
        };
        assert!(p.rules().iter().all(by), "every line says where it is from");
    }
    let l = MemLoader([("m.bimowl".to_string(), format!("{HOME}rules xx\n"))].into());
    let d = load_sources("m.bimowl", &l).diags;
    assert!(d.iter().any(|d| d.code == "E0144"), "{d:?}");
}

/// Two rooms of 10 x 8 m, a door in the middle between them, a stair 6 m behind it.
fn two_rooms(more: &str) -> String {
    let model = r#"building "Way"
grid x A B C at 0 10000 20000
grid y 1 2 at 0 8000
level L00 at -3000 use low
level L01 at 3000 use t
level L02 at 6000 use low
type wall W20 thickness 200 material concrete
type slab S20 thickness 200 material concrete
type door D100 size 1000x2200
template low
  slab S20 within A/1 .. C/2
template t
  slab S20 within A/1 .. C/2
  wall W20 along 1, 2
  wall W20 along A, B, C
  door D100 on B between 1 and 2 as mid
  space office within A/1 .. B/2 as west
  space office within B/1 .. C/2 as east
  stair width 1000 from B/1+(6000,4000) to B/1+(9000,4000) as st
"#;
    format!("{model}{more}")
}

/// From 400 mm off the walls of the corner, (500, 500), to the side of the door, about
/// (10000, 3750), and on to the first step at x = 16000: 10041 + 6000 mm.
#[test]
fn a_way_out_is_as_long_as_by_hand() {
    let l = MemLoader([("m.bimowl".to_string(), two_rooms(""))].into());
    let p = load_sources("m.bimowl", &l).project.unwrap();
    let w = ways(&p, &bimowl_geom::build(&p));
    let west = w
        .iter()
        .find(|w| p.elements[w.room].name == "west")
        .unwrap();
    let (far, at, to) = west.far.clone().unwrap();
    assert!((far - 16_041.0).abs() < 150.0, "{far}");
    assert!(
        (at.x - 500.0).abs() < 100.0 && to == "st" && west.exits == 1,
        "{west:?}"
    );
    let said = |more: &str| {
        run(&two_rooms(more))
            .into_iter()
            .filter(|d| d.code == "W0547")
            .count()
    };
    assert_eq!(said("rule room way max 17000\n"), 0);
    assert_eq!(said("rule room way max 15000 for office\n"), 1);
}

#[test]
fn a_stair_needs_a_door() {
    let round =
        "  wall W20 loop B/1+(5000,3000) C/1+(-500,3000) C/1+(-500,5000) B/1+(5000,5000) as w\n";
    let said = |more: &str| -> Vec<String> {
        let d = run(&two_rooms(more))
            .into_iter()
            .filter(|d| d.code == "W0548");
        d.map(|d| d.message).collect()
    };
    assert_eq!(said(round), ["no door leads to stair L01/stair/st on L01"]);
    assert!(said(&format!("{round}  door D100 in w.4 as st\n")).is_empty());
    assert!(said("").is_empty());
}

/// A shaft at an angle is its own shape, not the box round it; the plot reaches round a wing.
#[test]
fn a_shaft_at_an_angle_is_no_box() {
    let of = |line: &str| -> Vec<String> {
        let src = format!(
            "building \"Wing\"\ngrid x A..B every 6000\ngrid y 1..2 every 6000\n\
             grid x P..R every 6000 turned 30 at B/2\n\
             grid y 11..12 every 6000 from -6000 turned 30 at B/2\n\
             site ground 1000\n\
             levels L00..L02 from 0 step 3000 use t\n\
             type wall W20 thickness 200 material concrete\n\
             type slab S20 thickness 200 material concrete\n\
             shaft lift within Q/11 .. Q/11+(2000,6000) levels L00..L02\n\
             template t\n  slab S20 within P/11 .. R/12\n\
             override L01\n  {line}\n"
        );
        let all = run(&src).into_iter();
        let mine = all.filter(|d| ["W0528", "W0510"].contains(&d.code));
        mine.map(|d| format!("{} {}", d.code, d.message)).collect()
    };
    for beside in [
        "wall W20 along Q from 11 to 12",
        "wall W20 along 12 from P to R",
        "wall W20 from Q/11+(2300,0) to Q/12+(2300,0) as next",
    ] {
        assert_eq!(of(beside), Vec::<String>::new(), "{beside}");
    }
    let got = of("wall W20 from P/11+(0,3000) to R/11+(0,3000) as low");
    assert_eq!(got, ["W0528 L01/wall/low stands in shaft lift"]);
}

/// Lifts: room in the shaft, a door on every level with rooms, and rules for half of them (W0549, W0547).
#[test]
fn lifts_fit_their_shaft_and_open_on_every_level() {
    let base = "grid x A B at 0 6000\ngrid y 1 2 at 0 6000\n\
        level L00 at 0 use typ\nlevel L01 at 3000 use typ\nlevel RF at 6000 use top\n\
        type wall W20 thickness 200 material concrete\n\
        type slab S20 thickness 200 material concrete\n\
        type door L90 size 1000x2150 opens slide\ntype door L70 size 800x2150 opens slide\n\
        type lift P8 size 1200x1500 door L90 persons 8 speed 1.0\n\
        type lift P4 size 900x1200 door L70 persons 4 speed 1.0\n\
        region strip within A/1 .. B/2 west 4000\nregion well of strip south 2200\n\
        template top\n  slab S20 within A/1 .. B/2\n\
        template typ\n  slab S20 within A/1 .. B/2\n  wall W20 loop well as core\n\
        \x20 space hall within strip.sw+(0,2200) .. strip.ne as hall\n";
    let said = |shaft: &str, more: &str| {
        let d = run(&format!(
            "{base}{more}\nshaft lift within well levels {shaft}\n"
        ));
        let d = d
            .into_iter()
            .filter(|d| matches!(d.code, "W0549" | "W0547"));
        d.map(|d| d.message).collect::<Vec<_>>()
    };
    assert_eq!(said("L00..L01 cars 2 P8 doors north", ""), [""; 0]);
    let tight = said("L00..L01 cars 3 P8 doors north", "");
    assert!(
        tight.iter().any(|m| m.contains("in the shaft")),
        "{tight:?}"
    );
    // the wall before the car is gone on one level
    let open = said(
        "L00..L01 cars P8 doors north",
        "override L01\n  remove wall core.3",
    );
    assert_eq!(open.len(), 1, "{open:?}");
    assert!(open[0].contains("has no door on L01"), "{open:?}");
    // a small lift is told, and beside a large one it may be small
    let half = "rule lift width min 1200 for half\nrule lift door min 900 for half";
    let small = said("L00..L01 cars P4 doors north", half);
    assert_eq!(small.len(), 1, "{small:?}");
    assert!(small[0].contains("900 mm (min 1200)"), "{small:?}");
    let two = format!(
        "{half}\nregion east within A/1 .. B/2 east 1900\nregion other of east south 2200\n\
         shaft small within other levels L00..L01 cars P4 doors north"
    );
    let two = said("L00..L01 cars P8 doors north", &two);
    assert!(two.iter().all(|m| !m.contains("min 1200")), "{two:?}");
}

/// A block of `n` storeys of 3 m, 12 x 6 m of office, one stair and, if asked, a lift.
fn block(n: usize, lift: &str, lines: &str) -> String {
    let lift = match lift {
        "" => String::new(),
        cars => format!("shaft lift within well levels L00..L{:02} {cars}\n", n - 1),
    };
    format!(
        "grid x A B C at 0 6000 12000\ngrid y 1 2 at 0 6000\n\
         level L00 at 0 use typ\nlevels L01..L{:02} from 3000 step 3000 use typ\n\
         level RF at {} use top\n\
         type wall W20 thickness 200 material concrete\n\
         type slab S20 thickness 200 material concrete\n\
         type door L90 size 1000x2150 opens slide\n\
         type lift P10 size 1200x1500 door L90 persons 10 speed 1.0\n\
         region strip within A/1 .. C/2 east 2000\nregion well of strip south 2200\n\
         {lift}{lines}\n\
         template top\n  slab S20 within A/1 .. C/2\n\
         template typ\n  slab S20 within A/1 .. C/2\n  wall W20 loop well as core\n\
         \x20 stair width 1200 from A/1+(700,300) to A/1+(700,5000) as st\n\
         \x20 space office within A/1 .. B/2\n",
        n - 1,
        n * 3000
    )
}

fn misses(src: &str) -> Vec<String> {
    let d = run(src).into_iter().filter(|d| d.code == "W0547");
    d.map(|d| d.message).collect()
}

#[test]
fn rules_hang_on_storeys_and_on_having_a_lift() {
    let count = "rule lift count min 1 from 4 storeys\nrule lift count min 2 from 10 storeys";
    assert_eq!(misses(&block(3, "", count)), [""; 0]);
    let four = misses(&block(4, "", count));
    assert_eq!(four.len(), 1, "{four:?}");
    assert!(
        four[0].contains("4 storeys, misses its rules: lifts 0 (min 1)"),
        "{four:?}"
    );
    assert_eq!(misses(&block(9, "cars P10 doors west", count)), [""; 0]);
    let ten = misses(&block(10, "cars P10 doors west", count));
    assert!(ten[0].contains("lifts 1 (min 2)"), "{ten:?}");
    // 3000 in 18 risers of 167 at a run without a landing
    let riser = "rule stair riser max 180\nrule stair riser max 160 without lift";
    let walk = misses(&block(4, "", riser));
    assert!(walk[0].contains("riser 167 mm (max 160)"), "{walk:?}");
    assert_eq!(misses(&block(4, "cars P10 doors west", riser)), [""; 0]);
    let flight = misses(&block(2, "", "rule stair flight max 17"));
    assert!(
        flight[0].contains("risers without a landing 18 (max 17)"),
        "{flight:?}"
    );
}

#[test]
fn free_floor_before_a_lift() {
    let ask = |more: &str| {
        misses(&(block(3, "cars P10 doors west", "rule lift landing min 1200") + more))
    };
    assert_eq!(ask(""), [""; 0]);
    // a wall whose near face stands 900 before the face of the shaft wall
    let near = ask("  wall W20 from C/1+(-3100,0) to C/2+(-3100,0) as near\n");
    assert_eq!(near.len(), 1, "{near:?}");
    assert!(
        near[0].contains("free before the door 900 mm (min 1200)"),
        "{near:?}"
    );
}

/// The round trip by hand: 5 floors over the ground, 3 m apart, 10 persons at 80 %, 1 m/s.
#[test]
fn a_morning_in_the_lifts() {
    let src = block(6, "cars P10 doors west", "people 10 m2 for office");
    let l = MemLoader([("m.bimowl".to_string(), src)].into());
    let p = load_sources("m.bimowl", &l).project.expect("resolves");
    let t = crate::people::traffic(&p, &bimowl_geom::build(&p));
    // 36 m2 a storey: 3.6 persons, on five of them 18
    assert!((t.above() - 18.0).abs() < 1e-6, "{}", t.above());
    // S = 5 (1 - 0.8^8) = 4.1611; H = 5 - (0.2^8 + 0.4^8 + 0.6^8 + 0.8^8) = 4.8148 storeys = 14.444 m
    // 2 x 14.444 + 5.1611 x 7 + 2 x 8 x 1.2 = 28.889 + 36.128 + 19.2 = 84.217 s
    let g = &t.groups[0];
    assert!((g.trip - 84.217).abs() < 0.01, "{}", g.trip);
    assert!((g.carries(&p) - 28.498).abs() < 0.01);
    let w = &t.walks[0];
    assert_eq!((w.storeys, w.steps), (6, 108));
}

/// Two shafts for different floors: the share is that of the floors with the least, not of all together.
#[test]
fn floors_with_few_lifts_count() {
    let src = block(
        6,
        "cars P10 doors west stops L00..L02",
        "people 10 m2 for office\nregion other of strip north 2200\n\
         shaft far within other levels L00..L05 cars P10 doors west stops L00, L03..L05 walls W20",
    );
    let l = MemLoader([("m.bimowl".to_string(), src.clone())].into());
    let p = load_sources("m.bimowl", &l).project.expect("resolves");
    let t = crate::people::traffic(&p, &bimowl_geom::build(&p));
    let far = t.groups.iter().find(|g| g.name == "far").unwrap();
    assert_eq!(far.up, ["L03", "L04", "L05"]);
    // three floors of 3.6 persons have only this one
    let want = 100.0 * far.carries(&p) / 10.8;
    assert!((t.peak(&p).unwrap() - want).abs() < 1e-6);
    let quiet = run(&src).into_iter().filter(|d| d.code == "W0549");
    assert_eq!(quiet.count(), 0, "a level it passes on purpose is no fault");
}

/// Two homes of one type that are not the same (W0555), and a bedroom of nobody (W0556).
#[test]
fn homes_of_a_type_are_the_same() {
    let told = |line: &str| {
        let all = run(&format!(
            "grid x A B C at 0 6000 12000\ngrid y 1 2 at 0 8000\nlevel L00 at 0\nlevel L01 at 3000\n\
             {line}override L00\n  space living within A/1 .. B/1+(0,5000) as f-1.living\n  \
             space bedroom within A/1+(0,5000) .. B/2 as f-1.bed\n  \
             space living within B/1 .. C/1+(0,4000) as f-2.living\n  \
             space bedroom within B/1+(0,4000) .. C/1+(0,7000) as f-2.bed\n  \
             space bedroom within B/1+(0,7000) .. C/2 as spare\n"
        ));
        let all = all
            .into_iter()
            .filter(|d| ["W0555", "W0556"].contains(&d.code));
        all.map(|d| d.message).collect::<Vec<_>>()
    };
    assert_eq!(told(""), [""; 0]);
    let stray = "spare belongs to no home";
    let differ = "f-2 and L00/f-1 are both type A: living 24.0 m2, there 30.0";
    assert_eq!(told("home f-1, f-2 type A\n"), [differ, stray]);
    assert_eq!(told("home f-1 type A\nhome f-2 type B\n"), [stray]);
}

/// Codes of a model of two levels and a roof, 12 by 10 m, with outer walls and a stair in a hall.
fn storeys(ground: &str, upper: &str, roof: &str) -> Vec<String> {
    let src = format!(
        "grid x A..C every 6000\ngrid y 1..3 every 5000\nlevel L at 0 use t\nlevel U at 3000 use u\n\
         level R at 6000 use r\ntype slab S thickness 200 material concrete\n\
         type wall W thickness 200 material masonry\ntype door D size 900x2100\n\
         type window F size 1200x1200 sill 900\ntype window G size 1200x500 sill 2150\n\
         region all within A/1 .. C/3\nregion light within B/2+(500,500) .. B/2+(2500,2500)\n\
         region well within A/1 .. B/2 inset 300x1200\n\
         template t\n  slab S within A/1 .. C/3\n  wall W loop all as out\n\
         \x20 stair width 1000 within well from east turn left as st\n{ground}\
         template u\n  slab S within A/1 .. C/3\n  void within well\n\
         \x20 wall W loop all as out\n{upper}\
         template r\n  slab S within A/1 .. C/3\n{roof}"
    );
    let codes = run(&src).into_iter().map(|d| d.code.to_string());
    let mut codes: Vec<String> = codes
        .filter(|c| ("W0561".."W0570").contains(&c.as_str()))
        .collect();
    codes.dedup();
    codes
}

const HALL: &str = "  space hall within A/1 .. C/3 as hall\n";
const DOOR: &str = "  door D in out.3 at 500 as o1\n";

#[test]
fn a_building_has_an_entrance() {
    assert_eq!(storeys(HALL, HALL, ""), ["W0562"]);
    assert!(storeys(&format!("{HALL}{DOOR}"), HALL, "").is_empty());
    // two homes on the ground floor: their garden doors are no entrance
    let homes = |more: &str| {
        format!(
            "  wall W along 2\n  wall W along B from 2 to 3\n  space hall within A/1 .. C/2 as hall\n\
             \x20 space living within A/2 .. B/3 as one.living\n  space living within B/2 .. C/3 as two.living\n\
             \x20 door D on 2 between A and B at 4000\n  door D on 2 between B and C at 4000\n{DOOR}{more}"
        )
    };
    assert_eq!(storeys(&homes(""), HALL, ""), ["W0562"]);
    assert!(storeys(&homes("  door D in out.1 at 9000 as o2\n"), HALL, "").is_empty());
}

#[test]
fn a_bedroom_is_no_corridor() {
    let ground = format!("{HALL}{DOOR}");
    let rooms = |doors: &str, last: &str| {
        let upper = format!(
            "  wall W along 2\n  wall W along B from 2 to 3\n  space hall within A/1 .. C/2 as hall\n\
             \x20 space bedroom within A/2 .. B/3 as one\n  space {last} within B/2 .. C/3 as two\n{doors}"
        );
        storeys(&ground, &upper, "")
    };
    let through = "  door D on 2 between A and B at 4000\n  door D on B between 2 and 3\n";
    assert_eq!(rooms(through, "bedroom"), ["W0563"]);
    assert!(rooms(through, "bath").is_empty());
    let own = "  door D on 2 between A and B at 4000\n  door D on 2 between B and C at 4000\n";
    assert!(rooms(own, "bedroom").is_empty());
    // the first room behind the bath
    let back = "  door D on 2 between B and C at 4000\n  door D on B between 2 and 3\n";
    assert_eq!(rooms(back, "bath"), ["W0563"]);
}

#[test]
fn it_does_not_rain_in() {
    let ground = format!("{HALL}{DOOR}");
    let roof = |more: &str| storeys(&ground, HALL, more);
    let hole = "  void within light\n";
    assert_eq!(roof(hole), ["W0564"]);
    // over the well of the stair as well: no stair comes up here
    assert_eq!(roof("  void within well\n"), ["W0564"]);
    let walls = "  wall W loop light height 1000\n";
    assert!(roof(&format!("{hole}{walls}")).is_empty());
}

#[test]
fn two_windows_need_two_places() {
    let ground = |more: &str| storeys(&format!("{HALL}{DOOR}{more}"), HALL, "");
    let one = "  window F in out.1 at 7000 as o3\n";
    assert_eq!(
        ground(&format!("{one}  window F in out.1 at 8100 as o4\n")),
        ["W0561"]
    );
    // side by side, and one over the other
    assert!(ground(&format!("{one}  window F in out.1 at 8200 as o5\n")).is_empty());
    let over = "  window G in out.1 at 7000 as o6\n";
    assert!(ground(&format!("{one}{over}")).is_empty());
}

#[test]
fn a_column_on_the_roof_carries_something() {
    let model = |room: &str, more: &str| -> Vec<String> {
        let src = format!(
            "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\nlevel R at 3000 use r\n\
             type slab S thickness 200 material concrete\ntype column C section 300x300 material concrete\n\
             template t\n  slab S within A/1 .. B/2\n  column C at */*\n{room}\
             template r\n  slab S within A/1 .. B/2\n{more}"
        );
        run(&src).into_iter().map(|d| d.code.to_string()).collect()
    };
    let codes = |more: &str| model("  space office within A/1 .. B/2 as off\n", more);
    assert!(codes("").is_empty());
    assert!(
        model("", "  column C at */*\n").is_empty(),
        "a frame, no roof yet"
    );
    // four columns of one statement: said once
    assert_eq!(codes("  column C at */*\n"), ["W0560"]);
    let roof = "  column C at */*\nlevel Q at 6000\noverride Q\n  slab S within A/1 .. B/2\n";
    assert!(codes(roof).is_empty());
}

/// Ground 3 m lower at the axis 1 than at 3, where it is level with the ground floor.
#[test]
fn a_cellar_on_a_slope_opens_to_one_side() {
    let codes = |fall: &str, more: &str| -> Vec<String> {
        let src = format!(
            "site ground 8000 {fall}\ngrid x A..C every 5000\ngrid y 1..3 every 4000\nlevel B1 at -3000 use c\n\
             level L00 at 0 use f\ntype wall W thickness 250 material concrete\n\
             type slab S thickness 300 material concrete\ntype door D size 900x2100\n\
             type window F size 1500x1300 sill 900\ntemplate c\n  slab S within A/1 .. C/3\n\
             \x20 wall W along 1 from A to C as s\n  wall W along 3 from A to C as n\n\
             \x20 wall W along A from 1 to 3 as w\n  wall W along C from 1 to 3 as e\n\
             \x20 space living within A/1 .. C/3 as den\n{more}template f\n  slab S within A/1 .. C/3\n"
        );
        run(&src)
            .into_iter()
            .map(|d| format!("{} {}", d.code, d.message))
            .filter(|t| t.starts_with("W0539") || t.starts_with("W0565"))
            .collect()
    };
    let slope = "at -150 falls 9000 south";
    // out to the low side
    let low = "  door D on 1 between A and B\n  window F on C between 1 and 2\n";
    assert!(codes(slope, low).is_empty(), "{:?}", codes(slope, low));
    let high = codes(slope, "  door D on 3 between A and B\n");
    assert!(high.iter().any(|t| t.starts_with("W0539")), "{high:?}");
    // 125 mm of wall and 100 mm more up a slope of 3 in 8
    let deep = "W0565 B1/door/3.A-B opens into the ground: its sill is 2934 mm under it";
    assert!(high.iter().any(|t| t == deep), "{high:?}");
    // a court with a floor of its own
    let court = "  door D on 3 between A and B\n  slab S within A/3 .. C/3+(0,2000) as court\n";
    assert!(!codes(slope, court).iter().any(|t| t.starts_with("W0565")));
}

/// W0542 and W0566 to W0568 with their message, of the building of `storeys`.
fn blocked(well: &str, ground: &str) -> Vec<String> {
    let src = format!(
        "grid x A..C every 6000\ngrid y 1..3 every 5000\nlevel L at 0 use t\nlevel U at 3000 use u\n\
         type slab S thickness 200 material concrete\ntype wall W thickness 200 material masonry\n\
         type door D size 900x2100\ntype window F size 1200x1200 sill 900\ntype window G size 3000x1200 sill 900\n\
         region all within A/1 .. C/3\nregion well within {well}\n\
         template t\n  slab S within A/1 .. C/3\n  wall W loop all as out\n\
         \x20 stair width 1000 within well from east turn left as st\n{ground}\
         template u\n  slab S within A/1 .. C/3\n  void within well\n  wall W loop all as out\n"
    );
    let all = run(&src).into_iter();
    all.filter(|d| ["W0542", "W0566", "W0567", "W0568"].contains(&&*d.code.to_string()))
        .map(|d| format!("{} {}", d.code, d.message))
        .collect()
}

#[test]
fn a_stair_needs_floor_at_its_ends() {
    // from 300 to 5700 east of A, 6300 short of the wall on C
    assert!(blocked("A/1 .. B/2 inset 300x1200", "").is_empty());
    // the first step 400 before the inside of the wall on C (100 of 200 is on its axis)
    let near = blocked("B/1 .. C/2 inset 500x1200", "");
    // and as much after the last step on U
    let first = "W0566 L/stair/st has 400 mm of floor before its first step on L: L/wall/out.2 is there (×2)";
    assert_eq!(near, [first]);
    // 800 are enough
    assert!(blocked("B/1 .. C/2 inset 900x1200", "").is_empty());
}

#[test]
fn doors_and_stairs_keep_apart() {
    let well = "A/1 .. B/2 inset 300x1200";
    // the landing lies right behind that wall, 1500 high
    let wall = |at: u32| {
        format!("  wall W from A/1+(0,3900) to C/1+(0,3900) as in\n  door D in in at {at}\n")
    };
    let under = blocked(well, &wall(2500).replace("at 2500", "at 2500 as x"));
    assert_eq!(under.len(), 1, "{under:?}");
    assert!(under[0].contains("L/stair/st") && under[0].contains("L/door/x"));
    let clear = blocked(well, &wall(8000).replace("at 8000", "at 8000 as x"));
    assert!(clear.is_empty(), "{clear:?}");
}

#[test]
fn a_leaf_opens_to_the_room_one_names() {
    let well = "A/1 .. B/2 inset 300x1200";
    let rooms = |into: &str| {
        let more = format!(
            "  wall W along B from 2 to 3\n  wall W along 2 from A to C\n\
             \x20 space hall within A/2 .. B/3 as hall\n  space bath within B/2 .. C/3 as bath\n\
             \x20 space hall within A/1 .. C/2 as way\n\
             \x20 door D on 2 between A and B at 4900\n\
             \x20 door D between hall and bath at 100{into}\n"
        );
        blocked(well, &more)
    };
    let meet = "W0542 L/door/hall-bath opens against L/door/2.A-B";
    assert_eq!(rooms(""), [meet]);
    assert!(rooms(" into bath").is_empty());
    assert_eq!(rooms(" into hall"), [meet]);
}

/// What the hint of W0542 says holds: written into the line, or the door moved so far, it is gone.
#[test]
fn a_door_is_told_how_it_would_be_free() {
    // a room of 5800 x 4800 with what stands in it, and a door in its south wall
    let says = |door: &str, more: &str| -> Option<String> {
        let all = run(&format!(
            "grid x A B C at 0 6000 12000\ngrid y 1 2 at 0 5000\nlevel L at 0\nlevel U at 3000\n\
             type wall W thickness 200 material masonry\ntype door D size 900x2100\n\
             type column C section 300x300 material concrete\n\
             override L\n  wall W loop A/1 C/1 C/2 A/2 as out\n  wall W along B from 1 to 2 as mid\n\
             \x20 space living within A/1 .. B/2 as r\n  space hall within B/1 .. C/2 as h\n\
             \x20 door D in mid {door}\n  {more}\n"
        ));
        let mut all = all.into_iter().filter(|d| d.code == "W0542");
        all.next().map(|d| d.hint.unwrap_or_default())
    };
    let mut seen = Vec::new();
    for column in [
        "+(-700,1000)",
        "+(-700,1700)",
        "+(-700,2000)",
        "+(700,1000)",
        "+(700,2000)",
    ] {
        for near in ["", " hinge south", " hinge north"] {
            let more = format!("column C at B/1{column} as x");
            let Some(hint) = says(&format!("at 1000 as d{near}"), &more) else {
                continue;
            };
            let words = hint.strip_prefix("the door is free ").expect(&hint);
            let right = match words.strip_prefix("with ") {
                Some(w) => {
                    let w = w.replace(" and ", " ").replace('`', "");
                    let hung = if w.contains("hinge") { "" } else { near };
                    format!("at 1000 as d {w}{hung}")
                }
                None => {
                    let by: i32 = words.split(' ').next().unwrap().parse().unwrap();
                    let by = if words.ends_with("north") { by } else { -by };
                    format!("at {} as d{near}", 1000 + by)
                }
            };
            assert_eq!(says(&right, &more), None, "{column} {near}: {hint}");
            seen.push(words.split(' ').nth(1).unwrap_or_default().to_string());
        }
    }
    for word in ["`hinge", "mm"] {
        assert!(seen.iter().any(|w| w == word), "{word}: {seen:?}");
    }
}

#[test]
fn walls_do_not_end_at_glass() {
    let well = "A/1 .. B/2 inset 300x1200";
    let at = |window: &str| {
        blocked(
            well,
            &format!("  wall W along B from 2 to 3\n  window {window}\n"),
        )
    };
    let glass = "W0567 L/wall/B.2-3 ends at the glass of L/window/w";
    assert_eq!(at("F in out.3 at 5400 as w"), [glass]);
    assert!(at("F in out.3 at 6300 as w").is_empty());
}

/// W0574: a worktop at 900 and a desk at 740 before windows with several sills.
#[test]
fn a_window_begins_over_the_worktop() {
    let at = |piece: &str, sill: u32| {
        run(&format!(
            "grid x A B at 0 5000\ngrid y 1 2 at 0 4000\nlevel L at 0\nlevel U at 3000\n\
             type wall W thickness 200 material masonry\ntype window F size 1200x1200 sill {sill}\n\
             override L\n  wall W loop A/1 B/1 B/2 A/2 as out\n  space living within A/1 .. B/2 as r\n\
             \x20 window F in out.1 at 1900 as w\n  furnish r: {piece} on south as k\n"
        ))
        .into_iter()
        .filter(|d| d.code == "W0574")
        .map(|d| d.message)
        .collect::<Vec<_>>()
    };
    let msg = "L/window/w begins 700 mm over the floor, lower than L/piece/r.k before it: 900";
    assert_eq!(at("kitchen", 700), [msg]);
    assert!(at("kitchen", 900).is_empty());
    assert!(at("sofa", 100).is_empty());
    assert!(at("desk", 750).is_empty());
    assert_eq!(at("desk", 500).len(), 1);
    // one sits before a wall of glass
    assert!(at("desk", 0).is_empty());
}

/// W0584, W0585: a roof of 80 % over 8000 on a level 1200 over the floor; its underside meets the axis of the eaves
/// there. The door at 500 has its low side at 500 + 25 (half a brick is not looked at): 1200 + 0.8 x 525 = 1620.
#[test]
fn walls_and_doors_under_a_slope() {
    let at = |wall: &str, door: u32| {
        run(&format!(
            "grid x A B C at 0 4500 9000\ngrid y 1 2 at 0 8000\nlevel L at 0\nlevel R at 1200\n\
             type wall W thickness 200 material masonry\ntype slab S thickness 160 material concrete\n\
             type door D size 900x2100\n\
             override L\n  wall W along 1, 2 from A to C\n  wall W along B from 1 to 2 {wall} as mid\n\
             \x20 door D on B between 1 and 2 at {door} as d\n\
             override R\n  slab S within A/1 .. C/2 fall 80 north south eaves 500 as house\n"
        ))
        .into_iter()
        .filter(|d| ["W0584", "W0585"].contains(&d.code))
        .map(|d| (d.code, d.message))
        .collect::<Vec<_>>()
    };
    assert!(at("under roof", 3500).is_empty());
    let low = at("under roof", 500);
    let msg = "door d goes up to 2100 over its floor and wall mid there to 1620";
    assert_eq!(low, [("W0584", msg.to_string())]);
    let msg = "door d goes up to 2100 over its floor and wall mid there to 1200";
    assert_eq!(at("", 3500), [("W0584", msg.to_string())]);
    let tall = at("height 6000", 3500);
    assert_eq!((tall.len(), tall[0].0), (1, "W0585"), "{tall:?}");
    // a wall between two houses may stand a little over the roof
    let party = at("height 1800", 3500);
    assert!(party.iter().all(|d| d.0 == "W0584"), "{party:?}");
}

/// W0586 and W0541 under a slope: a roof of 100 % on a level 1000 over the floor, 200 thick, 283 upright. The front stands
/// on its low edge, so before its outer face, 100 further out, the roof goes up to 183. A front of 1500 with a window of
/// 1200 begins 200 up, over that; one of 1350 only 50 up. At the inside of the wall the room is 1100 high.
#[test]
fn what_stands_under_a_slope() {
    let at = |eaves: u32, high: u32, piece: &str| {
        run(&format!(
            "grid x A B C at 0 4500 9000\ngrid y 1 2 at 0 8000\nlevel L at 0\nlevel R at 1000\n\
             type wall W thickness 200 material masonry\ntype slab S thickness 200 material concrete\n\
             type window F size 1200x1200 sill 900\n\
             override L\n  slab S within A/1 .. C/2\n  wall W loop A/1 .. C/2 as out\n  space room within A/1 .. C/2 as attic\n\
             \x20 furnish attic: {piece}\n\
             override R\n  slab S within A/1 .. C/2 fall 100 north south eaves {eaves} as house\n\
             \x20 dormer W on house to south at B width 1800 height {high} window F as d\n"
        ))
        .into_iter()
        .filter(|d| ["W0586", "W0541"].contains(&d.code))
        .map(|d| (d.code, d.message))
        .collect::<Vec<_>>()
    };
    assert_eq!(at(500, 1500, "table centre"), []);
    let sunk = at(500, 1350, "table centre");
    let msg = "window d-B.window begins 133 under the top of the roof before it";
    assert_eq!(sunk, [("W0586", msg.to_string())]);
    // without eaves nothing is before the glass
    assert_eq!(at(0, 1350, "table centre"), []);
    let high = at(500, 1500, "wardrobe on south from west 200");
    assert_eq!((high.len(), high[0].0), (1, "W0541"), "{high:?}");
    assert!(high[0].1.contains("the slope over it only"), "{high:?}");
}

/// W0542, W0587: a stair of 3000 with its landing half way, 1500 high, at the wall of axis 2, and its well from 2000 on.
#[test]
fn doors_and_windows_at_a_stair() {
    let at = |lower: &str, upper: &str| {
        run(&format!(
            "grid x A B C at 0 3000 8000\ngrid y 1 2 at 0 6000\nlevel L at 0\nlevel U at 3000\nlevel R at 6000\n\
             type wall W thickness 200 material masonry\ntype slab S thickness 200 material concrete\n\
             type door D size 900x2100\ntype window F size 1200x1400 sill 900\nregion st within A/1 .. B/2 north 4000\n\
             override L..R\n  slab S within A/1 .. C/2\n\
             override L..U\n  wall W loop A/1 .. C/2 as out\n  wall W along B from 1 to 2 as mid\n\
             override L\n  stair width 1200 within st from south turn right as st\n{lower}\
             override U\n  void within st as well\n{upper}\
             \x20 space hall within A/1 .. B/2 as hall\n  space bedroom within B/1 .. C/2 as bed\n"
        ))
        .into_iter()
        .filter(|d| ["W0542", "W0587"].contains(&d.code))
        .map(|d| format!("{} {}", d.code, d.message))
        .collect::<Vec<_>>()
    };
    let door = |to: &str| at("", &format!("  door D on B between 1 and 2 at {to} as d\n"));
    assert_eq!(
        door("1500 into hall"),
        ["W0542 U/door/d opens over the way down L/stair/st"]
    );
    assert!(door("1500 into bed").is_empty());
    assert!(door("200 into hall").is_empty());
    let window = |sill: &str| {
        at(
            &format!("  window F on 2 between A and B {sill} as f\n"),
            "",
        )
    };
    let msg =
        "W0587 the landing of L/stair/st runs across the glass of L/window/f, 1500 over its floor";
    assert_eq!(window(""), [msg]);
    // over it, and one that ends under it
    assert!(window("sill 1600").is_empty());
    assert!(window("sill 0").is_empty());
}

/// W0588: a roof of 60 % over 8000 with its low edges on the floor of the room is 1800 high 3000 in, of 4000: a quarter
/// of the floor. On a level of its own 1200 up it is so 1000 in.
#[test]
fn a_roof_on_the_floor_of_its_rooms() {
    let at = |up: u32| {
        run(&format!(
            "grid x A B at 0 9000\ngrid y 1 2 at 0 8000\nlevel L at 0\nlevel R at {up}\n\
             type wall W thickness 200 material masonry\ntype slab S thickness 160 material concrete\n\
             override L\n  slab S within A/1 .. B/2\n  wall W along A, B from 1 to 2 under roof\n  space bedroom within A/1 .. B/2 as bed\n\
             override R\n  slab S within A/1 .. B/2 fall 60 north south as house\n"
        ))
        .into_iter()
        .filter(|d| d.code == "W0588")
        .map(|d| d.message)
        .collect::<Vec<_>>()
    };
    let low = at(100);
    assert_eq!(low.len(), 1, "{low:?}");
    assert!(
        low[0].starts_with("L/space/bed is over 1.80 m high on "),
        "{low:?}"
    );
    assert!(at(1200).is_empty());
}

/// W0574: a lowboard hides the foot of a window that begins 100 over the floor, a sofa may stand there.
#[test]
fn a_lowboard_before_a_deep_window() {
    let at = |piece: &str| {
        let all = run(&format!(
            "grid x A B at 0 6000\ngrid y 1 2 at 0 8000\nlevel L at 0\nlevel R at 3000\n\
             type wall W thickness 200 material masonry\ntype slab S thickness 200 material concrete\n\
             type window F size 1600x2300 sill 100\n\
             override L..R\n  slab S within A/1 .. B/2\n\
             override L\n  wall W loop A/1 .. B/2 as out\n  space living within A/1 .. B/2 as living\n\
             \x20 window F on A between 1 and 2 at 500 as f\n  furnish living: {piece}\n"
        ));
        all.iter().filter(|d| d.code == "W0574").count()
    };
    assert_eq!(at("lowboard on west from south 500"), 1);
    assert_eq!(at("lowboard on west from south 4000"), 0);
    assert_eq!(at("sofa on west from south 300"), 0);
}

#[test]
fn a_stair_is_no_ladder() {
    let steps = |to: u32, rule: &str| {
        run(&format!(
            "{rule}grid x A B at 0 9000\ngrid y 1 2 at 0 5000\nlevel L at 0\nlevel U at 3000\n\
             override L\n  stair width 1000 from A/1+(1000,2000) to A/1+({to},2000) as st\n"
        ))
        .into_iter()
        .filter(|d| d.code == "W0568")
        .map(|d| d.message)
        .collect::<Vec<_>>()
    };
    // 18 risers of 167 on 2700 mm
    let msg = "L/stair/st is too steep to walk: steps 167 high and 150 deep";
    assert_eq!(steps(3700, ""), [msg]);
    assert!(steps(5700, "").is_empty());
    assert!(steps(3700, "rule stair tread min 140\n").is_empty());
}

/// W0566, W0571 to W0573 and W0577 with their message.
fn falls(src: &str) -> Vec<String> {
    let all = run(src).into_iter();
    all.filter(|d| ["W0566", "W0571", "W0572", "W0573", "W0577"].contains(&&*d.code.to_string()))
        .map(|d| format!("{} {}", d.code, d.message))
        .collect()
}

/// Two storeys of 12 x 10 m. The stair starts and ends in the east; its hole is 5000 x
/// 2200, from 2 m of the west wall.
fn over_a_stair(upper: &str) -> Vec<String> {
    falls(&format!(
        "grid x A..C every 6000\ngrid y 1..3 every 5000\nlevel L at 0 use t\nlevel U at 3000 use u\n\
         type slab S thickness 200 material concrete\ntype wall W thickness 200 material masonry\n\
         type door D size 900x2100\ntype railing R height 1000 infill bars material steel\n\
         region all within A/1 .. C/3\nregion well within A/1+(2000,3000) .. A/1+(7000,5200)\n\
         template t\n  slab S within A/1 .. C/3\n  wall W loop all as out\n\
         \x20 stair width 1000 within well from east turn left railing R both as st\n\
         template u\n  slab S within A/1 .. C/3\n  void within well as hole\n  wall W loop all as out\n\
         \x20 space hall within all as hall\n{upper}"
    ))
}

#[test]
fn a_hole_in_the_floor_has_a_guard() {
    // left of the way up is the south: one arrives in the south half of the east edge
    let round = "  railing R from well.se to well.sw to well.nw to well.ne as round\n";
    let end = "  railing R from well.ne to well.e as end\n";
    let bare = over_a_stair("");
    assert_eq!(bare.len(), 1, "{bare:?}");
    assert!(bare[0].starts_with("W0572 U/opening/hole on U has "));
    assert!(bare[0].ends_with(" one falls 2.8 m"), "{bare:?}");
    // 2.2 m less the arriving flight; between the flights one falls on the floor below
    assert_eq!(
        over_a_stair(round),
        [
            "W0572 U/opening/hole on U has 1.2 m of edge without a guard, mostly in the east: one falls 3.0 m"
        ]
    );
    assert!(over_a_stair(&format!("{round}{end}")).is_empty());
    // on the wrong half: the edge is open, and who comes up runs into the railing
    let wrong = over_a_stair(&format!(
        "{round}  railing R from well.se to well.e as end\n"
    ));
    assert_eq!(wrong.len(), 2, "{wrong:?}");
    assert!(
        wrong[0].starts_with(
            "W0566 L/stair/st has 0 mm of floor after its last step on U: U/railing/end"
        )
    );
    assert!(wrong[1].starts_with("W0572"));
}

#[test]
fn a_flight_has_a_guard() {
    let stair = |line: &str| {
        falls(&format!(
            "grid x A..C every 6000\ngrid y 1..3 every 5000\nlevel L at 0 use t\nlevel U at 3000 use u\n\
             type slab S thickness 200 material concrete\ntype wall W thickness 200 material masonry\n\
             type railing R height 1000 material steel\nregion well within A/1+(2000,3000) .. A/1+(7000,5200)\n\
             template t\n  slab S within A/1 .. C/3\n{line}\
             template u\n  slab S within A/1 .. C/3\n  void within well as hole\n"
        ))
    };
    let turning = |more: &str| {
        stair(&format!(
            "  stair width 1000 within well from east turn left {more} as st\n"
        ))
    };
    let bare = turning("");
    assert_eq!(bare.len(), 1, "{bare:?}");
    assert!(bare[0].starts_with("W0577 L/stair/st has no guard along "));
    assert!(bare[0].contains(" on the left (") && bare[0].contains(" on the right ("));
    // the well is on the left; outside one still falls
    let inner = turning("railing R");
    assert!(inner[0].contains(" on the right (") && !inner[0].contains(" on the left ("));
    assert_eq!(inner, turning("railing R left"));
    assert!(turning("railing R both").is_empty());
    // a wall does as well
    let wall = "  wall W from A/1+(2000,2900) to A/1+(7000,2900) as s\n  \
                wall W from A/1+(2000,5300) to A/1+(7000,5300) as n\n";
    let at_sides = |more: &str| {
        stair(&format!(
            "{wall}{more}  stair width 1000 within well from east turn left railing R as st\n"
        ))
    };
    // but the landing has a third side
    let end = &at_sides("")[0];
    assert!(end.contains(" along 2.2 m round the landing ("), "{end}");
    let walled = at_sides("  wall W from A/1+(1900,2900) to A/1+(1900,5300) as w\n");
    assert!(walled.is_empty(), "{walled:?}");
    // one flight has two sides
    let one = "  stair width 1000 from A/1+(7000,4000) to A/1+(2400,4000)";
    assert!(stair(&format!("{one} railing R as st\n")).is_empty());
    assert!(stair(&format!("{one} railing R right as st\n"))[0].contains(" on the left ("));
}

#[test]
fn a_door_leads_to_a_floor() {
    let round = "  railing R from well.se to well.sw to well.nw to well.ne to well.e as round\n";
    // a wall along the north of the hole, and a door in it at the foot of the lower flight
    let wall = "  wall W from A/1+(0,5300) to C/1+(0,5300) as mid\n";
    let door = |at: u32| over_a_stair(&format!("{round}{wall}  door D in mid at {at} as d\n"));
    let bad = door(5800);
    // the guard on the line of the hole stands 0 mm from the wall: it keeps one back
    assert!(bad.is_empty(), "{bad:?}");
    let open = "  railing R from well.se to well.sw to well.nw as round\n  railing R from well.ne to well.e as end\n";
    let all = over_a_stair(&format!("{open}{wall}  door D in mid at 5800 as d\n"));
    assert_eq!(all.len(), 1, "{all:?}");
    assert!(
        all[0].starts_with("W0571 U/door/d on U leads over the hole U/opening/hole: one falls ")
    );
    assert!(over_a_stair(&format!("{open}{wall}  door D in mid at 9000 as d\n")).is_empty());
    // and one through the outer wall, 3 m over the ground
    let out = over_a_stair(&format!(
        "{round}{}  door D in out.1 at 9000 as d\n",
        "  railing R from well.ne to well.e as end\n"
    ));
    assert_eq!(
        out,
        ["W0571 U/door/d on U leads over nothing: one falls 3.0 m"]
    );
}

#[test]
fn a_way_leads_from_the_street() {
    let house = |site: &str| {
        falls(&format!(
            "grid x A..B every 8000\ngrid y 1..2 every 6000\n{site}level L at 0 use t\n\
             type slab S thickness 200 material concrete\ntype wall W thickness 200 material masonry\n\
             type door D size 900x2100\nregion all within A/1 .. B/2\n\
             template t\n  slab S within A/1 .. B/2\n  wall W along 1, 2, A, B\n  space hall within all as hall\n\
             \x20 door D on 2 between A and B as front\n"
        ))
    };
    let street = "site street north width 6000\n";
    assert!(house(&format!("site ground 4000 at -150\n{street}")).is_empty());
    // no street, nothing to say
    assert!(house("site ground 4000 at -600\n").is_empty());
    let no = "W0573 no way leads from the street in the north to L/door/front on L";
    assert_eq!(
        house(&format!("site ground 4000 at -600\n{street}")),
        [format!("{no}: the street is 0.6 m below its floor")]
    );
    // steps of 150 mm from -150 down to -450, then the ground; and one step too few
    let step = |n: u32| {
        let (gap, z) = (n * 500, 150 * (n + 1));
        format!("site paving north gap {gap} size 2000x500 level -{z}\n")
    };
    let steps = |n: u32| (0..n).map(step).collect::<String>();
    assert!(house(&format!("site ground 4000 at -600\n{street}{}", steps(3))).is_empty());
    assert_eq!(
        house(&format!("site ground 4000 at -600\n{street}{}", steps(2))).len(),
        1
    );
    // the same as one line: 450 mm down in three risers
    let one = "site paving north size 2000x500 level -150 steps north to street\n";
    assert!(house(&format!("site ground 4000 at -600\n{street}{one}")).is_empty());
    // ground that climbs 0.3 m a metre is no path, though no step of it is high
    let slope = "site ground 4000 at -200 falls 4200 south\n";
    let high = [format!("{no}: the street is 1.0 m above its floor")];
    assert_eq!(house(&format!("{slope}{street}")), high);
    let up =
        "site paving north size 2000x1000 level -100 wall 200 guard 1000 steps north to street\n";
    assert!(house(&format!("{slope}{street}{up}")).is_empty());
}

/// The door of a lift that looks at the street is no front door.
#[test]
fn a_lift_is_no_street() {
    let house = |shaft: &str, hole: &str| {
        falls(&format!(
            "grid x A..B every 8000\ngrid y 1..2 every 6000\nsite ground 4000 at -600\nsite street north width 6000\n\
             site paving south size 2000x500 level -150 steps south to street\nlevel L at 0 use t\nlevel M at 3000 use t\n\
             type slab S thickness 200 material concrete\ntype wall W thickness 200 material masonry\n\
             type door D size 900x2100\nregion all within A/1 .. B/2\n\
             region well within A/1+(3000,4000) .. A/1+(5000,5900)\n{shaft}\
             template t\n  slab S within A/1 .. B/2\n  wall W along 1, 2, A, B\n  wall W from A/1+(0,3900) to B/1+(0,3900) as in\n\
             \x20 space hall within A/1 .. B/1+(0,3800) as hall\n  door D in in at 3500 as lift\n{hole}"
        ))
    };
    let front = |said: &[String]| said.iter().any(|x| x.contains("door/lift"));
    assert!(front(&house("", "  void within well as well\n")));
    assert!(!front(&house("shaft lift within well levels L..M\n", "")));
}

/// The hint has the place to write, and with it the room is fine; what no move mends says so.
#[test]
fn a_piece_in_the_way_is_told_a_place() {
    let said = |table: &str| {
        let text = format!(
            "building \"Use\"\ngrid x A B at 0 3900\ngrid y 1 2 at 0 4400\n\
             level L0 at 0 use t\nlevel L1 at 3000\n\
             type wall W20 thickness 200 material masonry\ntype door D90 size 900x2100\n\
             type piece TABLE2 shape table size 900x700\ntemplate t\n  \
             wall W20 along 1, 2 from A to B\n  wall W20 along A, B from 1 to 2\n  \
             door D90 on 1 between A and B at 200\n  \
             space kitchen within A/1 .. B/2 as kitchen\n  \
             furnish kitchen: kitchen along north, {table} as table, chair x2 around table"
        );
        let mut l = MemLoader::default();
        l.0.insert("t.bimowl".to_string(), text);
        let loaded = load_sources("t.bimowl", &l);
        let p = loaded
            .project
            .unwrap_or_else(|| panic!("{:?}", loaded.diags));
        let d = lint(&p, &bimowl_geom::build(&p), &loaded.origins).into_iter();
        let d = d.filter(|d| ("W0541".."W0545").contains(&d.code));
        d.map(|d| d.hint.unwrap_or_default()).collect::<Vec<_>>()
    };
    let hints = said("TABLE2 on north gap 700");
    let place = hints.iter().find_map(|h| {
        let h = h.strip_prefix("the room is fine with `")?;
        h.strip_suffix(" as table`")
    });
    let place = place.unwrap_or_else(|| panic!("{hints:?}"));
    assert_eq!(said(place), Vec::<String>::new(), "{place}");
    // where the pieces are too many, no place is made up
    let hints = said("TABLE2 on north gap 700 as other, table on west");
    assert!(!hints.is_empty() && hints.iter().all(|h| !h.contains("is fine")));
}

/// A stair in the hall of a home may be narrower than one that homes share; a line of the model for
/// all stairs holds for it too.
#[test]
fn a_stair_inside_a_home_has_limits_of_its_own() {
    let said = |hall: &str, more: &str| -> String {
        let src = format!(
            "building \"H\"
rules tr
{more}grid x A B at 0 7000
grid y 1 2 at 0 6000
level L00 at 0
level L01 at 3000
type wall W20 thickness 200 material masonry
type slab S20 thickness 200 material concrete
region side within A/1 .. B/2 east 2500
region rest within A/1 .. B/2 west 4500
region flight of side north 4200 inset 200x100
override L00
  slab S20 within A/1 .. B/2
  wall W20 along *
  space hall within side as {hall}
  space living within rest as flat.living
  stair width 1000 within flight from south turn right riser 160 tread 290 as st
override L01
  slab S20 within A/1 .. B/2
  void within flight
"
        );
        let d = run(&src);
        let mut d = d.into_iter().map(|d| d.message);
        let d = d.find(|m| m.starts_with("L00/stair/st misses"));
        d.unwrap_or_default()
    };
    assert_eq!(said("flat.hall", ""), "");
    let shared = said("hall", "");
    assert!(shared.contains("width 1000 mm (min 1200)"), "{shared}");
    let own = said("flat.hall", "rule stair width min 1100\n");
    assert!(own.contains("width 1000 mm (min 1100)"), "{own}");
}

/// Under a slope one stands up from a bed and sits at a desk, or is told.
#[test]
fn what_one_uses_under_a_slope_has_the_height() {
    let told = |furnish: &str| -> Vec<String> {
        let src = format!(
            "grid x A..C at 0 4000 8000\ngrid y 1..2 at 0 9000\nlevel L00 at 0\nlevel RF at 600\n\
             type wall W25 thickness 250 material masonry\ntype slab S20 thickness 200 material concrete\n\
             type piece LOW shape wardrobe size 1000x500 height 500\ntype piece SEAT shape armchair size 700x700 height 400\noverride L00\n\
             \x20 slab S20 within A/1 .. C/2 as floor\n  wall W25 loop A/1 .. C/2 height 600 as knee\n\
             \x20 space child within A/1 .. C/2 as child\n  furnish child: {furnish}\noverride RF\n\
             \x20 slab S20 within A/1 .. C/2 fall 40 north south eaves 500 as house\n\
             \x20 wall W25 along A, C from 1 to 2 under roof\n"
        );
        let all = run(&src);
        let all = all.iter().filter(|d| d.code == "W0595");
        all.map(|d| d.message.clone()).collect()
    };
    // 0.4 up for each metre in, from 0.4 over the eaves
    let low = told("LOW on south as low");
    assert_eq!(low.len(), 1, "{low:?}");
    assert!(low[0].starts_with("L00/piece/child.low is too low under the slope to stand at it: "));
    let seat = told("SEAT on south as seat");
    assert!(
        seat[0].contains("to sit there: ") && seat[0].ends_with("min 1300"),
        "{seat:?}"
    );
    assert_eq!(
        told("SEAT centre look south as seat, LOW on south gap 3500 as low"),
        [""; 0]
    );
}

const WELL: &str = "grid x A..B at 0 6000\ngrid y 1..2 at 0 6000\nlevel L00 at 0\nlevel L01 at 3000\n\
    type wall W20 thickness 200 material masonry\ntype slab S20 thickness 200 material concrete\n\
    type piece R06 shape radiator size 600x100 height 600\noverride L00\n  slab S20 within A/1 .. B/2\n\
    \x20 wall W20 loop A/1 .. B/2 as low\noverride L01\n  slab S20 within A/1 .. B/2 as floor\n\
    \x20 void within A/2+(100,-3000) .. A/2+(2500,-100) as well\n";

/// Nothing hangs or stands over the hole of a stair.
#[test]
fn a_radiator_over_a_well_is_told() {
    let told = |place: &str| -> Vec<String> {
        let all = run(&format!(
            "{WELL}  wall W20 loop A/1 .. B/2 as high\n  space hall within A/1 .. B/2 as hall\n  furnish hall: R06 on {place} as rad\n"
        ));
        let all = all.iter().filter(|d| d.code == "W0541");
        all.map(|d| d.message.clone()).collect()
    };
    let over = ["L01/piece/hall.rad is over a hole in L01/slab/floor"];
    assert_eq!(told("north from west 500"), over);
    assert_eq!(told("north from east 500"), [""; 0]);
}

/// A wall that all but reaches another one says so.
#[test]
fn a_wall_that_stops_short_says_by_how_much() {
    let src = "grid x A..B at 0 6000\ngrid y 1..2 at 0 6000\nlevel L00 at 0\nlevel L01 at 3000\n\
        type wall W20 thickness 200 material masonry\noverride L00\n  wall W20 loop A/1 .. B/2 as out\n\
        \x20 wall W20 from A/1+(3000,0) to A/1+(3000,5860) as mid\n";
    let all = run(src);
    let one = all.iter().find(|d| d.code == "W0502");
    let hint = one.and_then(|d| d.hint.clone()).unwrap_or_default();
    assert!(
        hint.starts_with("it stops 40 short of L00/wall/out"),
        "{hint} {all:?}"
    );
}

/// One room of 20 by 10 m on two storeys: doors at both ends of the south wall below, stairs at both
/// ends above.
const WIDE: &str = "building \"B\"\n\
grid x A B C D at 0 4000 16000 20000\ngrid y 1 2 at 0 10000\n\
level L00 at 0 use low\nlevel L01 at 3000 use high\n\
type wall W20 thickness 200 material masonry\ntype slab S20 thickness 200 material concrete\n\
type door D10 size 1000x2100\n\
template low\n  slab S20 within A/1 .. D/2\n  wall W20 along 1, 2, A, D\n\
\x20 door D10 on 1 between A and B as d-w\n  door D10 on 1 between C and D as d-e\n\
\x20 space office within A/1 .. D/2 as hall\n\
template high\n  slab S20 within A/1 .. D/2\n  wall W20 along 1, 2, A, D\n  space office within A/1 .. D/2 as hall\n";

fn flows(more: &str) -> (Vec<crate::flow::Floor>, Vec<String>) {
    let src = WIDE.to_string() + more;
    let loader = MemLoader([("m.bimowl".to_string(), src)].into());
    let (p, d) = bimowl_core::resolve::load("m.bimowl", &loader);
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let g = bimowl_geom::build(&p);
    let at = vec![("m.bimowl".into(), 1, 1); p.elements.len()];
    let said = crate::flow::warnings(&p, &g, &at);
    (
        crate::flow::floors(&p, &g),
        said.into_iter().map(|d| d.message).collect(),
    )
}

#[test]
fn people_part_between_two_doors() {
    // 200 m2 at 1 m2 each: 100 to each door of a plan that is the same on both halves
    let (f, said) = flows(
        "people 1 m2 for office\nrule exit door max 100\nrule exit count min 2 from 50 people\n",
    );
    let ground = &f[0];
    assert!(ground.ground && ground.outs.len() == 2, "{ground:?}");
    assert!((ground.persons - 200.0).abs() < 0.01);
    for o in &ground.outs {
        assert!(
            (o.takes - 100.0).abs() < 3.0 && o.carries == Some(200.0),
            "{o:?}"
        );
    }
    // one lost: all to the other
    assert!(ground.without.iter().all(|n| (n - 200.0).abs() < 0.01));
    // doors 16 m apart in a hall of 22.36 m from corner to corner
    let (far, wide) = ground.apart.unwrap();
    assert!((far - 16000.0).abs() < 300.0 && (wide - 22360.7).abs() < 1.0);
    // nothing leads down from the upper floor
    assert_eq!(said, ["L01: 0 exits for 200 persons (min 2)"]);
    let (_, said) = flows(
        "people 1 m2 for office\nrule exit door max 45 for office\nrule exit apart min 0.8\n",
    );
    assert_eq!(
        said,
        [
            "L00: 2000 mm of exits for 200 persons, 2222 needed (45 persons for 500 mm)",
            "L00: exits at most 16.0 m from each other, 0.72 of the diagonal of 22.4 m (min 0.8)"
        ]
    );
}

/// A corridor of 30 m with stairs at 10 and 20 m, or round a core.
#[test]
fn a_corridor_beyond_its_stair_is_a_dead_end() {
    let floor = |inner: &str| {
        let src = format!(
            "building \"B\"\ngrid x A B at 0 30000\ngrid y 1 2 at 0 10000\n\
level L00 at 0 use low\nlevel L01 at 3000 use high\n\
type wall W20 thickness 200 material masonry\ntype slab S20 thickness 200 material concrete\n\
template low\n  slab S20 within A/1 .. B/2\n  wall W20 along 1, 2, A, B\n\
\x20 stair from A/1+(9000,4500) to A/1+(9000,9000) width 1200 as st-w\n\
\x20 stair from A/1+(20000,4500) to A/1+(20000,9000) width 1200 as st-e\n\
template high\n  slab S20 within A/1 .. B/2\n  wall W20 along 1, 2, A, B\n{inner}\
rule exit dead max 5000\npeople 2 for corridor\n"
        );
        let loader = MemLoader([("m.bimowl".to_string(), src)].into());
        let (p, d) = bimowl_core::resolve::load("m.bimowl", &loader);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        let g = bimowl_geom::build(&p);
        let at = vec![("m.bimowl".into(), 1, 1); p.elements.len()];
        let said = crate::flow::warnings(&p, &g, &at);
        let said: Vec<String> = said.into_iter().map(|d| d.message).collect();
        (crate::flow::floor(&p, &g, "L01").unwrap(), said)
    };
    // 2 m wide along the south wall: the stairs come up behind it, through gaps in its wall
    let (f, said) = floor(
        "  wall W20 from A/1+(0,2000) to A/1+(8300,2000) as s1\n\
\x20 wall W20 from A/1+(9700,2000) to A/1+(19300,2000) as s2\n\
\x20 wall W20 from A/1+(20700,2000) to A/1+(30000,2000) as s3\n\
\x20 space corridor within A/1 .. A/1+(30000,2000)\n",
    );
    assert_eq!(f.outs.len(), 2, "{f:?}");
    let (far, ..) = f.dead.unwrap();
    // from either end to the gap at 9 or 20 m: about 8 to 10 m
    assert!((7500.0..10_500.0).contains(&far), "{far}");
    assert!(said[0].contains("a dead end of "), "{said:?}");
}

/// A door to the outside opens into the hall as drawn, and out of it with `into outside`.
#[test]
fn a_door_out_opens_the_right_way() {
    let rule = "people 1 m2 for office\nrule exit swing max 50\n";
    let (f, said) = flows(rule);
    assert!(f[0].outs.iter().all(|o| o.against), "{f:?}");
    assert_eq!(
        said[0],
        "L00: L00/door/d-w opens against 101 persons on their way out (max 50)"
    );
    let src = WIDE.replace(" as d-w", " into outside as d-w") + rule;
    let loader = MemLoader([("m.bimowl".to_string(), src)].into());
    let (p, d) = bimowl_core::resolve::load("m.bimowl", &loader);
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let f = crate::flow::floor(&p, &bimowl_geom::build(&p), "L00").unwrap();
    assert_eq!([f.outs[0].against, f.outs[1].against], [false, true]);
}

/// Two rooms with doors to one balcony, parted by a railing: the way does not lead through the next flat.
#[test]
fn nobody_climbs_over_a_railing() {
    let way = |parted: &str| {
        let src = format!(
            "building \"B\"\ngrid x A B C at 0 8000 16000\ngrid y 1 2 at 0 6000\n\
level L00 at 0 use low\nlevel L01 at 3000 use high\n\
type wall W20 thickness 200 material masonry\ntype slab S20 thickness 200 material concrete\n\
type door D90 size 900x2100\ntype railing R11 height 1100\n\
template low\n  slab S20 within A/1 .. C/2\n  wall W20 along 1, 2, A, B, C\n\
\x20 stair from A/1+(9500,1000) to A/1+(13000,1000) width 1000 as st\n\
template high\n  slab S20 within A/1 .. C/2\n  slab S20 within A/1+(0,-2000) .. C/1 as balcony\n\
\x20 wall W20 along 1, 2, A, B, C\n  door D90 on 1 between A and B at 600 as d-a\n\
\x20 door D90 on 1 between B and C at 600 as d-b\n  space office within A/1 .. B/2 as a\n\
\x20 space office within B/1 .. C/2 as b\n{parted}"
        );
        let loader = MemLoader([("m.bimowl".to_string(), src)].into());
        let (p, d) = bimowl_core::resolve::load("m.bimowl", &loader);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        let g = bimowl_geom::build(&p);
        let all = crate::ways::ways(&p, &g);
        all.iter().map(|w| w.far.is_some()).collect::<Vec<_>>()
    };
    assert_eq!(way(""), [true, true]);
    let rail = "  railing R11 from B/1+(0,-2000) to B/1 as r\n";
    assert_eq!(way(rail), [false, true]);
}

#[test]
fn a_row_through_trees_is_told_with_a_gap_that_frees_both() {
    let src = |trees: &str| {
        format!(
            "grid x A..C every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\nlevel R at 4000\n\
             site ground 5000\nsite trees south {trees}\nsite hedge south\ntype wall W thickness 200\n\
             template t\n  wall W along *\n"
        )
    };
    let told = |trees: &str| {
        run(&src(trees))
            .iter()
            .map(ToString::to_string)
            .collect::<String>()
    };
    let d = told("gap 700 height 3000");
    assert!(
        d.contains(":7:") && d.contains("W0641 the hedge on the south side"),
        "{d}"
    );
    assert!(d.contains("`gap 1300`"), "{d}");
    assert_eq!(told("gap 1300 height 3000"), "");
    // and crowns in a wall: how much nearer to the edge
    let d = told("gap 4000 height 6000");
    assert!(d.contains("W0514") && d.contains("`gap 3100`"), "{d}");
}
