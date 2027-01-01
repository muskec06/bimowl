// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
use super::*;
use bimowl_core::resolve::{MemLoader, load_sources};

/// A house of one room of 6 x 5 m to the axes, 3 m high, with `more` lines.
fn house(more: &str) -> (Project, Envelope) {
    let src = format!(
        "building \"H\"
grid x A B at 0 6000
grid y 1 2 at 0 5000
level L0 at 0 use t
level RF at 3000 use r
type wall EW layers plaster 20, wool 100, masonry 190, plaster 15
type slab GF layers screed 50, xps 80, concrete 150
type slab RD layers membrane 5, eps 160, concrete 200
type window F size 2000x1500 sill 900 u 1.1
type door D size 1000x2100
{more}
template t
  slab GF within A/1 .. B/2
  wall EW along *
  window F on 1 between A and B at 2000
  door D on 2 between A and B at 500
  space living within A/1 .. B/2
template r
  slab RD within A/1 .. B/2
"
    );
    let of = MemLoader([("h.bimowl".to_string(), src)].into());
    let l = load_sources("h.bimowl", &of);
    let p = l.project.unwrap_or_else(|| panic!("{:?}", l.diags));
    let g = bimowl_geom::build(&p);
    let e = envelope(&p, &g);
    (p, e)
}

fn line(e: &Envelope, part: Part) -> &Line {
    let mut all = e.lines.iter().filter(|l| l.part == part);
    let one = all.next();
    one.filter(|_| all.next().is_none())
        .unwrap_or_else(|| panic!("{part:?}: {:?}", e.lines))
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 0.0005, "{a} is not {b}");
}

#[test]
fn a_wall_a_roof_and_a_floor_by_hand() {
    let (_, e) = house("");
    // 0.13 + 0.020/0.51 + 0.100/0.040 + 0.190/0.81 + 0.015/0.51 + 0.04 = 2.9732 m2K/W
    let wall = line(&e, Part::Wall);
    close(wall.u.as_ref().unwrap().0, 0.3363);
    // 0.10 + 0.005/0.23 + 0.160/0.040 + 0.200/2.3 + 0.04 = 4.2487
    let roof = line(&e, Part::Roof);
    close(roof.u.as_ref().unwrap().0, 0.2354);
    // 0.17 + 0.050/1.4 + 0.080/0.035 + 0.150/2.3 = 2.5566
    let floor = line(&e, Part::Floor);
    close(floor.u.as_ref().unwrap().0, 0.3911);
    close(roof.area, 30.0);
    close(floor.area, 30.0);
    // the window says it itself, of the door only what is usual is known
    let window = line(&e, Part::Window);
    assert_eq!(window.u, Ok((1.1, From::Own)));
    close(window.area, 3.0);
    assert_eq!(line(&e, Part::Door).u, Ok((3.0, From::Usual)));
    let (area, loss) = e.sums();
    let mean = e.mean().unwrap();
    close(mean, loss / area);
    let by_hand = 30.0 * (0.23536 + 0.39114) + wall.area * 0.33634 + 3.0 * 1.1 + 2.1 * 3.0;
    assert!((loss - by_hand).abs() < 0.05, "{loss} is not {by_hand}");
    assert!(e.lines.windows(2).all(|w| w[0].loss() >= w[1].loss()));
}

#[test]
fn a_model_knows_its_materials_better() {
    // 0.17 + 0.0686 + 2.5 + 0.190/0.33 = 3.3144
    let (_, e) = house("conducts masonry 0.33");
    close(line(&e, Part::Wall).u.as_ref().unwrap().0, 0.3017);
}

/// 180 of wool with 15 % of timber in it: 1 / (0.85 / 4.5 + 0.15 / 1.385) = 3.3645 m²K/W.
#[test]
fn studs_of_timber_are_a_bridge_in_their_layer() {
    let layer = |studs: Option<&str>| bimowl_core::model::Layer {
        material: "stud".to_string(),
        thickness: 180.0,
        count: 1,
        fill: Some("wool".to_string()),
        studs: studs.map(str::to_string),
    };
    let (p, _) = house("");
    let r = |studs| matter::resists(&p, &layer(studs)).unwrap();
    close(r(None), 4.5);
    close(r(Some("steel")), 4.5);
    close(r(Some("spruce")), 3.3645);
}

#[test]
fn what_nobody_knows_is_not_in_the_sum() {
    let (p, e) = house("type slab X layers straw 200, concrete 100");
    assert_eq!(u(&p, Part::Roof, "X"), Err("straw".to_string()));
    let all: f64 = e.lines.iter().map(|l| l.area).sum();
    close(all, e.sums().0);
}

#[test]
fn insulation_that_is_missing() {
    // from 0.60 to 0.40 by 0.833 m2K/W of 0.035
    assert_eq!(missing(0.6, 0.4, 0.035), 30.0);
    assert_eq!(missing(0.3, 0.4, 0.035), 0.0);
}

fn said(more: &str) -> Vec<String> {
    let (p, _) = house(more);
    let g = bimowl_geom::build(&p);
    let all = warnings(&p, &g, &[]);
    all.iter().map(|d| d.to_string()).collect()
}

/// The zone of the site chooses the lines; what stands in the model goes before them.
#[test]
fn limits_go_by_the_climate() {
    assert!(said("rules tr").is_empty());
    assert!(said("rules tr\nsite climate 1").is_empty());
    let cold = said("rules tr\nsite climate 6").join("\n");
    assert_eq!(cold.matches("W0578").count(), 3, "{cold}");
    // 1 / 0.25 - 1 / 0.3363 = 1.0268 m2K/W, of 0.040: 41 mm
    assert!(
        cold.contains("wall EW lets too much warmth through: U 0.34 W/m2K, max 0.25"),
        "{cold}"
    );
    assert!(cold.contains("wool 150 instead of 100"), "{cold}");
    assert!(
        cold.contains("(TS 825:2024, recommended, rules tr)"),
        "{cold}"
    );
    let own = said("rules tr\nsite climate 6\nrule heat wall max 0.4").join("\n");
    assert_eq!(own.matches("W0578").count(), 2, "{own}");
    let one = said("rule heat window max 1.0 for F").join("\n");
    assert!(one.contains("`u 1` or less"), "{one}");
}

/// Two rooms over one, drawn up to the wall between them: what lies under that wall is no roof.
#[test]
fn a_wall_between_rooms_above_is_no_roof() {
    let src = |gap: u32| {
        format!(
            "building \"H\"
grid x A B at 0 6000
grid y 1 2 at 0 5000
level L0 at 0
level L1 at 3000
level RF at 6000
type wall EW thickness 200 material masonry
type slab S thickness 200 material concrete
region west within A/1 .. B/2 west 2900
region east within A/1 .. B/2 east {gap}
override L0..L1
  slab S within A/1 .. B/2 as plate
  wall EW along *
override L0
  space living within A/1 .. B/2
override L1
  space study within west as west
  space bedroom within east as east
override RF
  slab S within A/1 .. B/2
"
        )
    };
    let roof = |gap| {
        let of = MemLoader([("h.bimowl".to_string(), src(gap))].into());
        let l = load_sources("h.bimowl", &of);
        let p = l.project.unwrap_or_else(|| panic!("{:?}", l.diags));
        line(&envelope(&p, &bimowl_geom::build(&p)), Part::Roof).area
    };
    // the wall between is no roof of the room below
    close(roof(2950), (2.9 + 2.95) * 5.0);
    // a terrace of 1.1 m is one
    close(roof(2000), 30.0);
}

#[test]
fn what_is_counted_is_said() {
    let (p, e) = house("conducts masonry 0.33");
    let all = counted(&p, &e);
    assert!(
        all.contains(&"masonry 0.33 (set in the model)".to_string()),
        "{all:?}"
    );
    assert!(all.contains(&"xps 0.035".to_string()), "{all:?}");
}

/// How well a material keeps warmth is no part of its layer; the error says where it is written.
#[test]
fn a_layer_with_a_value_names_the_line() {
    for layer in [
        "masonry 190 lambda 0.33",
        "masonry 190 (0.33)",
        "masonry 190 = 0.33",
        "masonry 0.33 190",
    ] {
        let src = format!("building \"H\"\ntype wall W layers wool 90, {layer}, plaster 10\n");
        let l = load_sources(
            "h.bimowl",
            &MemLoader([("h.bimowl".to_string(), src)].into()),
        );
        let said: Vec<String> = l.diags.iter().map(ToString::to_string).collect();
        let said = said.join("\n");
        assert!(said.contains("conducts masonry 0.33"), "{layer}: {said}");
    }
}

fn rooms(src: &str) -> (Project, Envelope, Heat) {
    let of = MemLoader([("h.bimowl".to_string(), src.to_string())].into());
    let l = load_sources("h.bimowl", &of);
    let p = l.project.unwrap_or_else(|| panic!("{:?}", l.diags));
    let g = bimowl_geom::build(&p);
    let e = envelope(&p, &g);
    let h = need(&p, &g, &e, p.site.cold.unwrap(), |_| 1.0);
    (p, e, h)
}

const ROW: &str = "building \"R\"
grid x A..C every 5000
grid y 1 2 at 0 5000
level L0 at 0
level RF at 3000
type wall EW thickness 200 material masonry
type slab S thickness 200 material concrete
type window F size 2000x1500 sill 900 u 1.1
type door D size 1000x2000
site cold -12
override L0
  slab S within A/1 .. C/2
  wall EW loop A/1 .. C/2 as out
  wall EW along B from 1 to 2 as mid
  window F on 1 between A and B at 1500
";

/// Every watt per degree of the envelope is that of one room, also with the rooms drawn in a flat.
#[test]
fn rooms_share_the_envelope() {
    let roof = "override RF\n  slab S within A/1 .. C/2\n";
    let two = "  space bath within A/1 .. B/2\n  space living within B/1 .. C/2\n";
    let (p, e, h) = rooms(&format!("{ROW}{two}{roof}"));
    let sum: f64 = h.rooms.iter().map(|n| n.loss).sum();
    close(sum, e.sums().1);
    let [bath, living] = &h.rooms[..] else {
        panic!("{:?}", h.rooms)
    };
    // one washes in the one: warmer, and by its floor the ground is 14 degrees away, not 10
    assert_eq!((bath.inside, living.inside), (24.0, 20.0));
    let floor = u(&p, Part::Floor, "S").unwrap().0;
    close(bath.ground, 25.0 * floor * 14.0);
    close(living.ground, 25.0 * floor * 10.0);
    close(living.air, living.volume * 0.5 * 0.34 * 32.0);
    // 3.0 m2 less where the window is, and the wall to the west ends 200 mm before the one to the east
    let wall = |i: usize| {
        let l = e.lines.iter().find(|l| l.part == Part::Wall).unwrap();
        l.rooms.iter().find(|r| r.0 == i).unwrap().1
    };
    close(wall(living.room) - wall(bath.room), 3.6);

    let flat = format!("{ROW}  space flat within A/1 .. C/2\n{two}{roof}");
    let (_, _, again) = rooms(&flat);
    assert_eq!(again.rooms.len(), 2, "{:?}", again.rooms);
    assert!((again.watts() - h.watts()).abs() < 0.01);
}

/// A garage beside and over a room is halfway between inside and outside, a loggia as cold as outside.
#[test]
fn rooms_nobody_heats() {
    let with = |use_: &str| {
        rooms(&format!(
            "{ROW}  door D on B between 1 and 2 at 1000
  space living within A/1 .. B/2
  space {use_} within B/1 .. C/2
override RF
  slab S within A/1 .. C/2
"
        ))
    };
    let (p, e, h) = with("garage");
    let [living] = &h.rooms[..] else {
        panic!("{:?}", h.rooms)
    };
    close(living.loss, e.sums().1);
    // 0.13 on both sides, and a door of 2 m2 nobody says anything of
    let wall = 1.0 / (0.26 + 0.2 / 0.81);
    let line = e.between.iter().find(|l| l.part == Part::Wall).unwrap();
    close(line.u.as_ref().unwrap().0, wall);
    close(living.cold, (line.area * wall + 2.0 * 3.0) * 16.0);
    assert!(e.beside.is_empty());
    assert!(e.cold == ["garage"] && p.site.cold == Some(-12.0));

    let (_, e, h) = with("loggia");
    assert!(e.between.is_empty() && !e.beside.is_empty(), "{e:?}");
    let loss: f64 = e.beside.iter().map(Line::loss).sum();
    close(h.rooms[0].cold, loss * 32.0);
}

#[test]
fn a_model_knows_its_rooms_better() {
    let more = "rule room temperature min 22 for living\nrule room air min 1 for living\n";
    let row = ROW.replace("site cold -12", &format!("site cold -12\n{more}"));
    let (_, _, h) = rooms(&format!("{row}  space living within A/1 .. C/2\n"));
    close(h.rooms[0].inside, 22.0);
    close(h.rooms[0].air, h.rooms[0].volume * 0.34 * 34.0);
}

/// A floor over open air loses as a roof does; a line that names its type goes before.
#[test]
fn a_floor_over_air_has_the_limit_of_roofs() {
    let of = |more: &str| {
        let (p, _) = house(&format!(
            "rule heat roof max 0.25\nrule heat floor max 0.4{more}"
        ));
        let l = |part| Line {
            part,
            type_name: "GF".into(),
            u: Ok((0.3, From::Layers)),
            area: 1.0,
            elements: vec![0],
            rooms: Vec::new(),
            gaps: Vec::new(),
            each: Vec::new(),
        };
        (limit(&p, &l(Part::Over)), limit(&p, &l(Part::Floor)))
    };
    assert_eq!(of(""), (Some(0.25), Some(0.4)));
    assert_eq!(
        of("\nrule heat floor max 0.35 for GF"),
        (Some(0.35), Some(0.35))
    );
}

/// A strip between two rooms that belongs to neither is told as such; insulation is no answer to it.
#[test]
fn a_gap_between_rooms_is_no_matter_of_wool() {
    let src = |more: &str| {
        format!(
            "building \"H\"\nrules tr\nsite climate 4
grid x A B at 0 8000
grid y 1 2 at 0 5000
level L0 at 0
level L1 at 3000
level RF at 6000
type wall EW layers wool 150, masonry 190
type wall IW layers masonry 100
type slab S layers screed 60, concrete 200
type slab G layers screed 60, xps 200, concrete 200
region west within A/1 .. B/2 west 3500
region east within A/1 .. B/2 east 3500
override L0
  slab G within A/1 .. B/2 as plate
  wall EW loop A/1 .. B/2 as out
{more}override L1
  slab S within A/1 .. B/2 as plate
  wall EW loop A/1 .. B/2 as out
  space bedroom within A/1 .. B/2 as bed
override RF
  slab G within A/1 .. B/2
"
        )
    };
    let told = |src: String| -> Vec<String> {
        let l = load_sources("h.bimowl", &MemLoader([("h.bimowl".into(), src)].into()));
        let p = l.project.unwrap_or_else(|| panic!("{:?}", l.diags));
        let all = warnings(&p, &bimowl_geom::build(&p), &[]);
        let all = all.iter().filter(|d| d.code == "W0578");
        all.map(|d| d.to_string()).collect()
    };
    let rooms = "  space living within west as west\n  space kitchen within east as east\n";
    let gap = told(src(rooms));
    assert_eq!(gap.len(), 1, "{gap:?}");
    assert!(gap[0].contains("L1/space/bed has "), "{gap:?}");
    assert!(gap[0].contains("with no room under it"), "{gap:?}");
    assert!(
        !gap[0].contains("wool") && !gap[0].contains("xps"),
        "{gap:?}"
    );
    let whole = "  space living within A/1 .. B/2 as west\n";
    assert_eq!(told(src(whole)), [""; 0]);
    // open to one side it is a passage, and its floor needs wool
    let open = told(src(rooms).replacen(
        "wall EW loop A/1 .. B/2 as out",
        "wall EW along A, B, 1 as out",
        1,
    ));
    assert_eq!(open.len(), 1, "{open:?}");
    assert!(open[0].contains("lets too much warmth through"), "{open:?}");
}

/// Which radiators would do, in a room of 5 x 5 m with a window 2 m wide, by hand.
#[test]
fn radiators_that_fit() {
    let of = |types: &str, there: &str| {
        let src = ROW.replace("site cold", &format!("{types}site cold"));
        let (p, _, h) = rooms(&format!(
            "{src}  space living within A/1 .. B/2 as living\n  furnish living: {there}\n\
             override RF\n  slab S within A/1 .. C/2\n"
        ));
        let g = bimowl_geom::build(&p);
        let mut all = fits(&p, &g, &h);
        assert!(all.len() < 2);
        (h.rooms[0].watts(), all.pop().map(|x| x.would))
    };
    let big = "type piece R30 shape radiator size 3000x100 height 600 watts 30000\n";
    let (needs, would) = of(big, "R30 on north as rad");
    // 10 W for each mm, up to the next 100: as long as the window or shorter
    let long = (needs / 1000.0).ceil() * 100.0;
    assert!(long < 2000.0, "{needs}");
    let one = format!("one of `shape radiator size {long:.0}x100 height 600` under ");
    let would = would.expect("three times too much");
    assert!(would.starts_with(&one), "{would}");
    // a type that is there already goes before a new one
    let small = format!(
        "type piece R9 shape radiator size 900x100 height 600 watts {:.0}\n",
        needs * 1.1
    );
    let (_, would) = of(&format!("{big}{small}"), "R30 on north as rad");
    assert!(would.clone().unwrap().starts_with("R9 under "), "{would:?}");
    assert_eq!(of(&small, "R9 on north as rad").1, None);
    // two of a half
    let half = format!(
        "type piece R5 shape radiator size 900x100 height 600 watts {:.0}\n",
        needs * 0.6
    );
    let (_, would) = of(&half, "R5 on north as a, R5 on west as b");
    assert_eq!(would, None);
}

/// The three examples of annex B of DIN 4108-3, layers and results as ubakus.de has them: 0.269 kg/m² dry in
/// 36.7 days, 0.032 in 80, 0.872 in 24.5. From outside to inside.
#[test]
fn water_in_walls_as_the_examples_have_it() {
    let one = |vapour: &str, layers: &str, roof: bool| {
        let (p, _) = house(&format!("{vapour}\ntype wall W layers {layers}"));
        let layers = p.types.wall["W"].layers.clone();
        crate::wet(&p, &layers, roof).unwrap().unwrap()
    };
    let near = |w: crate::Wet, gathers: f64, days: f64, by: [f64; 2]| {
        assert!((w.gathers / gathers - 1.0).abs() < by[0], "{w:?}");
        assert!((w.days / days - 1.0).abs() < by[1], "{w:?}");
        assert!(w.fine());
    };
    let light = "conducts sheet 0.13\nvapour sheet 100\nconducts foil 500\nvapour foil sd 2\nvapour wood 50";
    let w = one(light, "sheet 19, wool 160, foil 1, wood 19", false);
    assert_eq!(w.between, ["sheet", "wool"]);
    near(w, 0.269, 36.7, [0.005, 0.01]);
    let flat = "conducts seal 0.17\nvapour seal 100000\nconducts foam 0.04\nvapour foam 30\nconducts foil 500\nvapour foil sd 20\nconducts slab 2.1\nvapour slab 70";
    near(
        one(flat, "seal 6, foam 140, foil 1, slab 180", true),
        0.032,
        80.0,
        [0.03, 0.03],
    );
    let old = "vapour render 150\nconducts eps 0.035\nvapour eps 25\nconducts masonry 0.79\nvapour masonry 10\nvapour wool 2\nconducts gypsum 0.21\nvapour gypsum 8";
    let w = one(
        old,
        "render 8, eps 60, masonry 300, wool 80, gypsum 12.5",
        false,
    );
    assert_eq!(w.between, ["masonry", "wool"]);
    near(w, 0.872, 24.5, [0.005, 0.07]);
}

/// Wool inside a concrete wall gets wet, a foil before it helps; a bare wall is dry inside and cold to the hand.
#[test]
fn a_foil_keeps_a_wall_dry() {
    let of = |more: &str, layers: &str| {
        let (p, e) = house(&format!(
            "{more}\ntype wall X layers {layers}\noverride L0\n  replace wall * with X"
        ));
        let at = vec![("h.bimowl".to_string(), 1, 1); p.elements.len()];
        let g = bimowl_geom::build(&p);
        let said = warnings(&p, &g, &at);
        let wall = damp(&p, &e).into_iter().find(|d| d.type_name == "X");
        (
            said.into_iter().map(|d| d.message).collect::<Vec<_>>(),
            wall.unwrap(),
        )
    };
    let (said, _) = of("", "concrete 200, wool 100, gypsum 12.5");
    assert!(
        said.len() == 1
            && said[0].starts_with("wall X gathers ")
            && said[0].contains("between concrete and wool (max 1.0), "),
        "{said:?}"
    );
    let foil = "conducts foil 0.3\nvapour foil sd 100";
    let (said, wall) = of(foil, "concrete 200, wool 100, foil 1, gypsum 12.5");
    assert!(said.is_empty() && wall.fine(), "{said:?} {wall:?}");
    let (said, wall) = of("", "render 15, concrete 200");
    assert!(
        said.is_empty() && wall.wet == Ok(None) && wall.cold(),
        "{wall:?}"
    );
}

/// Twelve months of 5 degrees by hand: what the envelope and the air let out, less 3 W/m2 and the sun on 3 m2.
#[test]
fn a_year_by_hand() {
    let place = "site latitude 40 longitude 30\nsite months 5 5 5 5 5 5 5 5 5 5 5 5";
    let of = |more: &str| {
        let (p, e) = house(&format!("{place}\n{more}"));
        let g = bimowl_geom::build(&p);
        let (y, each) = year(&p, &g, &e, |_| 27.0, &[]).unwrap();
        assert!(each.is_empty());
        let glass = bimowl_qto::takeoff(&p, &g).rows;
        let glass = glass
            .iter()
            .find_map(|r| r.get(bimowl_qto::Measure::GlassArea));
        let volume = need(&p, &g, &e, 5.0, |_| 27.0).rooms[0].volume;
        (y, e, glass.unwrap(), volume)
    };
    let (y, e, _, volume) = of("");
    // ground is 10 degrees, all else 5
    let ground: f64 = (e.lines.iter().filter(|l| l.part == Part::Floor))
        .map(Line::loss)
        .sum();
    let out = e.sums().1 - ground;
    let watts = out * 15.0 + ground * 10.0 + volume * 0.5 * 0.34 * 15.0;
    close(y.months[0].lost, watts * 0.744);
    close(y.months[1].lost, watts * 0.672);
    close(y.months[0].people, 27.0 * 3.0 * 0.744);
    let hours = 45.0 * 27.0 / (watts / 15.0);
    close(y.hours, hours);
    let (by, a) = (81.0 / watts, 1.0 + hours / 15.0);
    #[allow(clippy::disallowed_methods)] // against the library, not our own
    let share = (1.0 - by.powf(a)) / (1.0 - by.powf(a + 1.0));
    close(y.needs(), (watts - share * 81.0) * 8.76);
    let sum: f64 = y.through.iter().map(|x| x.1).sum();
    close(sum, watts * 8.76);
    // the window looks south
    let (y, _, glass, _) = of("site sun 60 70 80 90 100 110 120 110 90 70 60 50");
    let falls = sun_on(40.0, 0, 60.0, Facing::To(180.0));
    close(y.months[0].sun, falls * glass * 0.6 * 0.9 * 0.6);
}

/// The house of one room by where each side looks; with `north` the plan turns under the compass.
#[test]
fn the_envelope_by_where_it_looks() {
    let of = |more: &str| {
        let (p, e) = house(more);
        let g = bimowl_geom::build(&p);
        let t = bimowl_qto::takeoff(&p, &g);
        (areas(&p, &g, &t, &e, |_| 25.0), e)
    };
    let (a, e) = of("");
    let at = |a: &Areas, part: Part, looks: &str| -> f64 {
        let all = a
            .sides
            .iter()
            .filter(|s| s.part == part && s.looks == looks);
        all.map(|s| s.area).sum()
    };
    close(at(&a, Part::Window, "S"), 3.0);
    close(at(&a, Part::Door, "N"), 2.1);
    close(at(&a, Part::Roof, "up"), line(&e, Part::Roof).area);
    close(at(&a, Part::Floor, "earth"), line(&e, Part::Floor).area);
    let walls: f64 = ["N", "E", "S", "W"]
        .iter()
        .map(|w| at(&a, Part::Wall, w))
        .sum();
    close(walls, line(&e, Part::Wall).area);
    close(at(&a, Part::Wall, "E"), at(&a, Part::Wall, "W"));
    close(a.envelope(), e.sums().0);
    close(a.heated, 25.0);
    close(a.volume, 90.0);
    let (turned, _) = of("site latitude 40 longitude 30 zone 3 north 45");
    close(at(&turned, Part::Window, "S"), 0.0);
    close(turned.envelope(), a.envelope());
}

/// Much glass to the west has its worst hour in the afternoon, to the east in the morning; by night less.
#[test]
fn the_west_is_hot_in_the_afternoon() {
    let of = |north: i32| {
        let site =
            format!("site cold -12\nsite hot 34\nsite latitude 41 longitude 29 north {north}\n");
        let row = ROW
            .replace("site cold -12\n", &site)
            .replace("size 2000x1500", "size 3000x2200")
            .replace("sill 900", "sill 300")
            .replace(
                "EW thickness 200 material masonry",
                "EW layers wool 150, masonry 190",
            );
        let src =
            format!("{row}  space bedroom within A/1 .. B/2\n  space bath within B/1 .. C/2\n");
        let (p, e, _) = rooms(&src);
        let g = bimowl_geom::build(&p);
        let all = cool(&p, &g, &e, |_| 24.0).unwrap();
        // the bath is not cooled
        assert_eq!(all.len(), 1, "{all:?}");
        all[0].clone()
    };
    // the window is on axis 1, that looks to the south of the plan; `north` turns it
    let turns: Vec<Cool> = [0, 90, 180, 270].into_iter().map(of).collect();
    let sides: Vec<_> = (turns.iter())
        .map(|c| match c.most {
            Some((Brings::Sun(f), _)) => (compass(f), c.peak().0),
            x => panic!("{x:?}"),
        })
        .collect();
    let hour = |side: &str| sides.iter().find(|s| s.0 == side).unwrap().1;
    assert!((15..=18).contains(&hour("W")), "{sides:?}");
    assert!((8..=11).contains(&hour("E")), "{sides:?}");
    for c in &turns {
        assert!(c.hours[4] < c.peak().1 / 2.0, "{:?}", c.hours);
    }
}

/// A unit that takes out less than comes in is told, one that is enough is not.
#[test]
fn a_unit_too_small_is_told() {
    let of = |w: u32| {
        let more = format!(
            "site hot 36\nsite latitude 41 longitude 29\ntype piece AC shape cooler size 800x200 height 300 cools {w}\n"
        );
        let row = ROW.replace("site cold -12\n", &format!("site cold -12\n{more}"));
        let src = format!(
            "{row}  space living within A/1 .. B/2 as living\n  furnish living: AC on west as cooler\n"
        );
        let (p, _, _) = rooms(&src);
        let g = bimowl_geom::build(&p);
        warnings(&p, &g, &vec![(String::new(), 0, 0); p.elements.len()])
    };
    let told: Vec<_> = of(500).into_iter().filter(|d| d.code == "W0617").collect();
    assert_eq!(told.len(), 1);
    assert!(
        told[0].message.contains("cool 500 W"),
        "{}",
        told[0].message
    );
    assert!(of(9000).iter().all(|d| d.code != "W0617"));
}

/// Pipes of 16 mm every 150 under tiles: 6.7 x 1.058 x 1.23^-1 / 1.04 = 5.54 W/m2K, so 100 W/m2 at most with
/// water of 45 C; under oak every 300 the floor stays under that.
#[test]
fn a_warm_floor_by_hand() {
    let f = |every: f64, over: f64| crate::Warm {
        room: 0,
        every,
        area: 20.0,
        over,
        inside: 20.0,
        laid: None,
    };
    let tile = f(150.0, 0.0);
    // 50 W/m2: 9 K over the room, and half of the 5 the water loses
    assert!((tile.water(1000.0) - (20.0 + 50.0 / 5.54 + 2.5)).abs() < 0.05);
    assert!((tile.most() - 100.0).abs() < 1e-9, "{}", tile.most());
    let oak = f(300.0, 0.09);
    assert!(oak.most() < 60.0 && oak.most() > 40.0, "{}", oak.most());
    assert!((oak.water(1e6) - 45.0).abs() < 1e-6);
    // 133 m under the room: two loops, each with 10 m of way
    let (m, loops) = tile.pipe();
    assert!((m - 153.33).abs() < 0.01 && loops == 2, "{m} {loops}");
}
