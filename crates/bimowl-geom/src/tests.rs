// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Hand-computed volumes and areas on the example buildings.

use super::*;
use bimowl_core::math::Exact;
use bimowl_core::model::{Anchor, ElementData, ElementId, GridRef, ProjectBuilder};
use bimowl_core::resolve::{FsLoader, MemLoader, load};

fn example(name: &str) -> Project {
    let path = format!(
        "{}/../../examples/{name}/main.bimowl",
        env!("CARGO_MANIFEST_DIR")
    );
    let (p, d) = load(&path, &FsLoader);
    p.unwrap_or_else(|| panic!("{name} resolves: {d:?}"))
}

fn project(src: &str) -> Project {
    let mut l = MemLoader::default();
    l.0.insert("t.bimowl".to_string(), src.to_string());
    let (p, d) = load("t.bimowl", &l);
    p.unwrap_or_else(|| panic!("resolves: {d:?}"))
}

fn id(s: &str) -> ElementId {
    ElementId::parse(s).unwrap()
}

fn close(a: Mm, b: Mm) {
    assert!((a - b).abs() < 1e-3 * b.abs().max(1.0), "{a} != {b}");
}

#[test]
fn house_facade_wall_net_volume() {
    let g = build(&example("house"));
    let w = g.get(&id("L00/wall/1.A-C")).unwrap();
    // 9000 long + 150 at each L corner, 300 thick, 2900 high, minus door 1000x2200 and
    // window 1200x1400
    close(w.solids[0].volume(), 9300.0 * 300.0 * 2900.0);
    assert_eq!(w.voids.len(), 2);
    close(
        w.net_volume(),
        9300.0 * 300.0 * 2900.0 - 300.0 * (1000.0 * 2200.0 + 1200.0 * 1400.0),
    );
    assert_eq!(w.material, "masonry");
}

#[test]
fn house_slab_void_is_a_hole() {
    let g = build(&example("house"));
    let s = g.get(&id("L01/slab/A-1.C-3")).unwrap();
    close(
        s.solids[0].profile.area(),
        9000.0 * 8000.0 - 3240.0 * 2000.0,
    );
    close(s.solids[0].z1, 2900.0);
    close(s.solids[0].z0, 2700.0);
}

#[test]
fn house_stair_climbs_one_storey() {
    let g = build(&example("house"));
    let s = g.get(&id("L00/stair/stair")).unwrap();
    assert_eq!(s.solids.len(), 17); // 2900 / 175 → 17 risers
    close(s.solids.last().unwrap().z1, 2900.0);
}

#[test]
fn tower_has_geometry_for_every_element() {
    let p = example("tower-30");
    let g = build(&p);
    assert_eq!(g.items.len(), p.elements.len());
    assert!(g.items.iter().all(|i| !i.solids.is_empty()));
    let beam = g.get(&id("L05/beam/1.A-B")).unwrap();
    close(beam.solids[0].z1, p.level("L05").unwrap().elevation);
    close(beam.solids[0].volume(), 500.0 * 700.0 * 8100.0);
}

#[test]
fn rotated_column_corners() {
    let p = ProjectBuilder::new("r")
        .grid_x(&["A"], 0.0)
        .grid_y(&["1"], 0.0)
        .level("L00", 0.0)
        .column_type("C", 400.0, 200.0, "concrete")
        .column("L00", "C", Anchor::at(GridRef::new("A", "1")))
        .build();
    let mut p = p;
    if let ElementData::Column(c) = &mut p.elements[0].data {
        c.rotation = 90.0;
    }
    let g = build(&p);
    let Profile::Polygon { outer, .. } = &g.items[0].solids[0].profile else {
        panic!()
    };
    // 400 wide along x becomes 400 along y after a quarter turn
    let xs: Vec<Mm> = outer.iter().map(|p| p.x).collect();
    let ys: Vec<Mm> = outer.iter().map(|p| p.y).collect();
    close(xs.iter().cloned().fold(f64::MIN, f64::max), 100.0);
    close(ys.iter().cloned().fold(f64::MIN, f64::max), 200.0);
    close(g.items[0].solids[0].z1, TOP_STOREY);
}

/// Lengths of the pieces of a wall (plan area / thickness).
fn pieces(g: &Geometry, wall: &str, t: Mm) -> Vec<Mm> {
    let w = g.get(&id(wall)).unwrap_or_else(|| panic!("{wall}"));
    w.solids
        .iter()
        .map(|s| (s.profile.area() / t).round())
        .collect()
}

#[test]
fn house_walls_join_at_corners_tees_and_crossings() {
    let g = build(&example("house"));
    // L: walls along 1 and 3 come first and run to the outer faces; A and C stop inside
    assert_eq!(pieces(&g, "L00/wall/3.A-C", 300.0), [9300.0]);
    assert_eq!(pieces(&g, "L00/wall/A.1-3", 300.0), [7700.0]);
    assert_eq!(pieces(&g, "L00/wall/C.1-3", 300.0), [7700.0]);
    // T: B ends on 1 and 3 (300 thick); 2 ends on B (200) and on C (300)
    assert_eq!(pieces(&g, "L00/wall/B.1-3", 200.0), [7700.0]);
    assert_eq!(
        pieces(&g, "L00/wall/2.B-C", 100.0),
        [4500.0 - 100.0 - 150.0]
    );
    // X: on L01 of an older house the wall along 2 crosses B and gets a 200 gap; it ends on A and C
    let old = build(&example("../evals/tasks/house-clash/start"));
    assert_eq!(
        pieces(&old, "L01/wall/2.A-C", 100.0),
        [4500.0 - 150.0 - 100.0, 4500.0 - 100.0 - 150.0]
    );
    // parapets on the roof join the same way (200 thick, 600 high)
    assert_eq!(pieces(&g, "RF/wall/1.A-C", 200.0), [9200.0]);
    assert_eq!(pieces(&g, "RF/wall/A.1-3", 200.0), [7800.0]);
}

/// Outer walls that grow inward by 100: their middle lines lie 50 inside the axes, and corners, tees and
/// the wall on the axis between them follow.
#[test]
fn walls_beside_their_axes_still_meet() {
    let p = project(
        "building \"H\"
grid x A B C at 0 4500 9000
grid y 1 2 at 0 8000
level L0 at 0
level L1 at 3000
type wall W40 thickness 400 material masonry
type wall W20 thickness 200 material masonry
type door D size 900x2100
override L0
  wall W40 along 1 offset 50
  wall W40 along 2 offset -50
  wall W40 along A offset 50
  wall W40 along C offset -50
  wall W20 along B
  door D on B between 1 and 2 at 1000
",
    );
    let g = build(&p);
    let all = g.items.iter().filter(|i| i.kind == Kind::Wall);
    let area: Mm = (all.flat_map(|i| &i.solids))
        .map(|s| s.profile.area())
        .sum();
    // the outer face stays at 150, the inner one comes in to 250
    let ring = 9300.0 * 8300.0 - 8500.0 * 7500.0;
    close(area, ring + 7500.0 * 200.0);
    // the door is where it was, 1000 from the axis
    let door = g.items.iter().find(|i| i.kind == Kind::Door).unwrap();
    let Profile::Polygon { outer, .. } = &door.solids[0].profile else {
        panic!("{:?}", door.solids);
    };
    close(outer.iter().map(|q| q.y).fold(Mm::MAX, Mm::min), 1000.0);
}

#[test]
fn house_ground_floor_wall_volume_has_no_overlaps() {
    let g = build(&example("house"));
    let gross: Mm = g
        .items
        .iter()
        .filter(|i| i.kind == Kind::Wall && i.id.as_str().starts_with("L00/"))
        .flat_map(|i| i.solids.iter().map(Prism::volume))
        .sum();
    // plan area by hand: outer ring 9300x8300 minus 8700x7700 inside, plus B (7700 x 200)
    // and 2 (4250 x 100); all 2900 high
    let ring = 9300.0 * 8300.0 - 8700.0 * 7700.0;
    close(gross, (ring + 7700.0 * 200.0 + 4250.0 * 100.0) * 2900.0);
}

#[test]
fn railing_bars_are_close_enough() {
    let t = RailingType {
        height: 1100.0,
        post: 40.0,
        every: 1200.0,
        infill: Infill::Bars,
        material: "steel".into(),
    };
    let parts = railing(
        &t,
        &Track::line(Point2::new(0.0, 0.0), Point2::new(5000.0, 0.0)),
        3000.0,
    );
    let x = |p: &Prism| match &p.profile {
        Profile::Polygon { outer, .. } => outer
            .iter()
            .fold((Mm::MAX, Mm::MIN), |(a, b), q| (a.min(q.x), b.max(q.x))),
        Profile::Circle { .. } => unreachable!(),
    };
    // it fills its line from end to end and its height from the floor up
    let (lo, hi) = parts
        .iter()
        .map(x)
        .fold((Mm::MAX, Mm::MIN), |a, b| (a.0.min(b.0), a.1.max(b.1)));
    let top = parts.iter().map(|p| p.z1).fold(0.0, Mm::max);
    assert_eq!((lo, hi, top), (0.0, 5000.0, 4100.0));
    // half way up, no gap between posts and bars lets a 100 mm ball through
    let mut at: Vec<(Mm, Mm)> = parts
        .iter()
        .filter(|p| p.z0 < 3500.0 && p.z1 > 3500.0)
        .map(x)
        .collect();
    at.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert!(at.windows(2).all(|w| w[1].0 - w[0].1 <= 100.0), "{at:?}");
}

#[test]
fn a_door_of_sashes_stands_on_two_tracks() {
    let src = |opens: &str| {
        format!(
            "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\n\
             type wall W thickness 200 material concrete\n\
             type door G size 3600x2400 {opens} infill glass panes 3x1 frame 50\n\
             template t\n  wall W along *\n  door G on 1 between A and B at 1000\n"
        )
    };
    let read = |opens: &str| {
        let p = project(&src(opens));
        let it = build(&p).items.into_iter().find(|i| i.kind == Kind::Door);
        let t = p.types.door["G"].clone();
        (it.unwrap(), t)
    };
    let (it, t) = read("opens slide");
    // one of three slides away
    assert_eq!(t.passage(), 1200.0);
    let glass = it.parts.iter().find(|x| x.pane).unwrap();
    let box_of = |s: &Prism| match &s.profile {
        Profile::Polygon { outer, .. } => {
            let (x, y) = (outer.iter().map(|q| q.x), outer.iter().map(|q| q.y));
            (crate::site::ends(x), crate::site::ends(y))
        }
        Profile::Circle { .. } => panic!(),
    };
    let all: Vec<_> = glass.solids.iter().map(box_of).collect();
    assert_eq!(all.len(), 3);
    assert!((all[0].1.0 - all[1].1.0).abs() > 40.0, "{all:?}");
    assert!((all[0].1.0 - all[2].1.0).abs() < 1e-6, "{all:?}");
    let area: f64 = (glass.solids.iter().zip(&all))
        .map(|(s, b)| (b.0.1 - b.0.0) * (s.z1 - s.z0))
        .sum();
    assert!((area - t.frame.glass_area(t.width, t.height, false)).abs() < 1.0);
    assert_eq!(read("").1.passage(), 3600.0);
}

#[test]
fn frame_and_panes_fill_the_hole_of_a_window() {
    let p = example("house");
    let g = build(&p);
    let i = g.items.iter().position(|i| i.kind == Kind::Window).unwrap();
    let ElementData::Window(w) = &p.elements[i].data else {
        panic!("not a window");
    };
    let t = &p.types.window[&w.window_type];
    // seen from the front, frame and glass tile the hole
    let front = |s: &Prism| {
        let Profile::Polygon { outer, .. } = &s.profile else {
            panic!("not a polygon");
        };
        let long = |k: usize| {
            let (a, b) = (outer[k], outer[(k + 1) % 4]);
            (b.x - a.x).hypotenuse(b.y - a.y)
        };
        long(0).max(long(1)) * (s.z1 - s.z0)
    };
    let glass = g.items[i].parts.iter().find(|q| q.pane).unwrap();
    close(
        glass.solids.iter().map(front).sum(),
        t.frame.glass_area(t.width, t.height, true),
    );
    // one sash, 60 mm of frame on every side
    close(
        t.frame.glass_area(1200.0, 1400.0, true),
        (1200.0 - 120.0) * (1400.0 - 120.0),
    );
    let doors = g.items.iter().filter(|i| i.kind == Kind::Door);
    assert!(doors.clone().count() > 0 && doors.clone().all(|d| d.parts.len() == 2));
}

#[test]
fn a_ramp_leans_and_its_slices_weigh_the_same() {
    let s = Slope {
        line: bimowl_core::model::Track::line(
            Point2::new(1000.0, 2000.0),
            Point2::new(1000.0, 22000.0),
        ),
        width: 3500.0,
        za: -3000.0,
        zb: 0.0,
        thickness: 200.0,
        ease: 0.0,
        people: None,
    };
    assert_eq!(s.percent(), 15.0);
    assert_eq!(s.top(Point2::new(9000.0, 12000.0)), -1500.0);
    let slices = s.slices();
    assert_eq!(slices.len(), 60);
    let v: Mm = slices.iter().map(Prism::volume).sum();
    assert!((v - 20000.0 * 3500.0 * 200.0).abs() < 1.0);
}

/// Quantities of round outlines by hand: a segment has r²(t - sin t)/2, a circle πr².
#[test]
fn round_floors_have_the_area_of_the_true_curve() {
    let p = example("../tests/fixtures/round");
    let g = build(&p);
    let of = |id: &str| g.items.iter().find(|i| i.id.to_string() == id).unwrap();
    // 21 m wide, 3 m high: r = 19.875 m, t = 4 atan(6/21)
    let (r, t) = (19875.0f64, 4.0 * (6000.0f64 / 21000.0).arctangent());
    let plate = 21000.0 * 14000.0 + r * r * (t - t.sine()) / 2.0;
    let area = |id: &str| of(id).solids[0].profile.area();
    assert!((area("L00/slab/plate") - plate).abs() < 10.0);
    let round = std::f64::consts::PI;
    assert!((area("RF/slab/lid") - round * 8200.0 * 8200.0).abs() < 10.0);
    assert!((area("L01/slab/plate") - plate + round * 4e6).abs() < 10.0);
    assert_eq!(of("RF/slab/lid").arcs.len(), 4);
}

/// Curved walls: a ring by hand, holes cut along the arc, and joins with straight walls.
#[test]
fn curved_walls_have_the_volume_of_a_ring() {
    let p = example("../tests/fixtures/round");
    let g = build(&p);
    let of = |id: &str| g.items.iter().find(|i| i.id.to_string() == id).unwrap();
    let quarter = std::f64::consts::FRAC_PI_2 * 6500.0 * 150.0 * 2900.0;
    let drum = of("L02/wall/drum.1");
    assert!((drum.net_volume() / quarter - 1.0).abs() < 1e-6);
    // the door takes its width along the line
    let with_door = of("L02/wall/drum.3").net_volume();
    let door = 900.0 * 2100.0 * 150.0;
    assert!(((quarter - with_door) / door - 1.0).abs() < 1e-4);
    // quarters go on into each other; the arched front meets the straight walls at a corner
    assert_eq!(drum.solids.len(), 1);
    let panes = |it: &Item| it.parts.iter().filter(|x| x.pane).count();
    assert!(panes(drum) == 1 && panes(of("L00/wall/front")) == 1);
}

#[test]
fn a_leaning_column_is_a_stack_with_its_volume() {
    let p = example("../tests/fixtures/raking");
    let g = build(&p);
    let mut n = 0;
    for it in &g.items {
        let Some(r) = &it.rake else { continue };
        n += 1;
        let whole = r.foot.area() * (r.z1 - r.z0);
        assert!((it.net_volume() / whole - 1.0).abs() < 1e-9);
        assert_eq!(it.solids[0].z0, r.z0);
        assert_eq!(it.solids.last().unwrap().z1, r.z1);
        // 1.5 m sideways on 4.8 m
        assert!((r.length() - 1500f64.hypotenuse(4800.0)).abs() < 1e-6);
    }
    assert_eq!(n, 9);
}

/// Roofs of one, two and four falls against sums by hand, and walls that reach up to them.
/// A vault of rise 3 m over 8 m is a piece of a circle of radius 25/6 m, a dome of 4 m over a
/// radius of 5 m a cap of a sphere: areas, volumes and heights against the round ones.
#[test]
fn round_roofs_are_round() {
    let g = build(&project(
        "grid x A..C every 5000\ngrid y 1..3 every 4000\nlevel L00 at 0\nlevel L01 at 3000\n\
         type slab S15 thickness 150 material concrete\noverride L00\n  \
         slab S15 within A/1 .. C/3 vault 3000 along x as vault\noverride L01\n  \
         slab S15 circle B/2 radius 5000 dome 4000 as dome\n",
    ));
    let of = |name: &str| {
        let it = g
            .items
            .iter()
            .find(|x| x.id.to_string().ends_with(name))
            .unwrap();
        (it, it.pitched.as_ref().unwrap())
    };
    let near = |a: f64, b: f64, by: f64| assert!((a / b - 1.0).abs() < by, "{a} for {b}");
    let pi = std::f64::consts::PI;
    let (it, vault) = of("vault");
    let r: f64 = (4.0 * 4.0 + 3.0 * 3.0) / 6.0;
    let arc = 2.0 * r * (4.0 / r).arcsine();
    near(vault.surface() / 1e6, arc * 10.0, 0.01);
    near(it.net_volume() / 1e9, 8.0 * 10.0 * 0.15, 0.01);
    let under = |r: &Pitched, x: f64, y: f64| r.underside(Point2::new(x, y)).unwrap();
    near(under(vault, 5000.0, 4000.0), 3000.0, 0.01);
    assert!(under(vault, 5000.0, 1.0).abs() < 5.0);
    let (it, dome) = of("dome");
    near(dome.surface() / 1e6, pi * (25.0 + 16.0), 0.01);
    near(it.net_volume() / 1e9, pi * 25.0 * 0.15, 0.01);
    near(under(dome, 5000.0, 4000.0), 3000.0 + 4000.0, 0.01);
}

/// Fins from end to end of 9 m, louvres from foot to head of 3 m.
#[test]
fn screens_are_blades() {
    let g = build(&project(
        "grid x A..B at 0 9000\ngrid y 1..2 every 4000\nlevel L00 at 0\nlevel L01 at 3000\n\
         type wall FN thickness 300 material aluminium fins 50 every 600\n\
         type wall LV thickness 200 material aluminium louvres 40 every 300\n\
         override L00\n  wall FN along 1 offset -900\n  wall LV along 2 offset 900\n",
    ));
    let solids = |i: usize| &g.items[i].solids;
    // 8950 / 600 and 2960 / 300, rounded up
    assert_eq!((solids(0).len(), solids(1).len()), (15 + 1, 10 + 1));
    assert_eq!(g.items[0].net_volume(), 16.0 * 50.0 * 300.0 * 3000.0);
    assert!((g.items[1].net_volume() - 11.0 * 40.0 * 200.0 * 9000.0).abs() < 1.0);
    let top = solids(1).iter().map(|s| s.z1).fold(0.0, f64::max);
    assert_eq!((solids(1)[0].z0, top), (0.0, 3000.0));
}

/// tests/fixtures/skylights by hand: plan less the holes, times the upright thickness.
#[test]
fn holes_in_roofs_go_through_upright() {
    let p = example("../tests/fixtures/skylights");
    let g = build(&p);
    let of = |id: &str| g.items.iter().find(|i| i.id.to_string() == id).unwrap();
    let near = |a: f64, b: f64, by: f64| assert!((a / b - 1.0).abs() < by, "{a} {b}");
    // a slope of 75 %: 5 along it for 4 in the plan
    let steep = 1.25;
    let lights = 3.0 * 900.0 * 1400.0 / steep;
    let gable = 11e3 * 9e3 - lights - 600.0 * 600.0 - 1e6;
    near(
        of("RF/slab/gable").net_volume(),
        gable * 200.0 * steep,
        1e-9,
    );
    near(
        of("RF/slab/flat").net_volume(),
        (3.5e3 * 8e3 - 600.0 * 600.0) * 200.0,
        1e-9,
    );
    let vault = 4e3 * 8e3 - 1e6;
    near(of("RF/slab/vault").net_volume(), vault * 200.0, 1e-9);
    // the hole over the ridge starts at the lower underside, 500 beside the ridge, up to the top
    let hole = &of("RF/opening/ridge").solids[0];
    near(hole.z0, 3000.0 + 3500.0 * 0.75, 1e-9);
    near(hole.z1, 3000.0 + 4000.0 * 0.75 + 250.0, 1e-9);
    // the frame stands 40 out of the slope and lies in it
    let body = of("RF/window/south.1").pitched.as_ref().unwrap();
    let top = body.top(Point2::new(2500.0, 2000.0)).unwrap();
    near(top, 3000.0 + 1500.0 + 250.0 + 40.0 * steep, 1e-9);
    let roof = of("RF/slab/gable").pitched.as_ref().unwrap();
    assert_eq!((roof.whole().len(), roof.faces.len() > 2), (2, true));
}

#[test]
fn roofs_have_their_volume() {
    let p = example("../tests/fixtures/roofs");
    let g = build(&p);
    let of = |id: &str| g.items.iter().find(|i| i.id.to_string() == id).unwrap();
    let near = |a: f64, b: f64| assert!((a / b - 1.0).abs() < 1e-9, "{a} {b}");
    // plan with eaves × thickness along the slope
    let steep = |k: f64| 200.0 * k.hypotenuse(1.0);
    near(of("RF/slab/house").net_volume(), 11e3 * 9e3 * steep(0.6));
    near(
        of("RF/slab/pavilion").net_volume(),
        5.8e3 * 8.8e3 * steep(0.4),
    );
    near(of("GR/slab/garage").net_volume(), 4e3 * 4e3 * steep(0.1));
    assert_eq!(
        of("RF/slab/pavilion").pitched.as_ref().unwrap().faces.len(),
        4
    );
    // it sits on its level: the ridge is 4 m × 0.6 over that, plus the thickness
    let top = of("RF/slab/house").pitched.as_ref().unwrap().highest();
    near(top, 2900.0 + 2400.0 + steep(0.6));
    // a gable wall is a triangle under it, less its window
    let gable = 250.0 * 8000.0 * 2400.0 / 2.0;
    near(of("RF/wall/C.1-3").net_volume(), gable);
    near(
        of("RF/wall/A.1-3").net_volume(),
        gable - 250.0 * 1200.0 * 1200.0,
    );
}

/// A ramp that winds: its length and volume are those of the true arc, it is level across, and
/// its steps meet.
#[test]
fn a_winding_ramp_climbs_evenly() {
    let p = example("../tests/fixtures/winding");
    let g = build(&p);
    let it = g.items.iter().find(|i| i.slope.is_some()).unwrap();
    let (r, body) = (it.slope.as_ref().unwrap(), it.pitched.as_ref().unwrap());
    let length = 7000.0 * std::f64::consts::PI;
    assert!((r.length() - length).abs() < 1e-6);
    let want = length * 3500.0 * 200.0;
    assert!((it.net_volume() / want - 1.0).abs() < 1e-9);
    // half way round it is half way up, on both sides
    for v in [-1750.0, 0.0, 1750.0] {
        assert!((r.top(r.line.at(length / 2.0, v).0) + 1600.0).abs() < 1e-6);
    }
    for f in &body.faces {
        for q in &f.ring {
            assert!((f.top(*q) - r.top(*q)).abs() < 1e-6);
        }
    }
}

#[test]
fn a_wall_to_a_terrace_and_a_free_wall_show_their_outside() {
    let g = build(&project(
        "building \"T\"\ngrid x A..B every 8000\ngrid y 1..4 every 5000\n\
         level L00 at 0 use low\nlevel L01 at 3000 use up\nlevel RF at 6000 use top\n\
         look render colour \"ffffff\"\nlook paint colour \"eeeeee\"\n\
         type slab S20 thickness 200 material concrete\n\
         type wall W thickness 200 material masonry outside render inside paint\n\
         template low\n  slab S20 within A/1 .. B/3\n  wall W along 2 as room\n  \
         wall W along 4 as free\n\
         template up\n  slab S20 within A/1 .. B/3\n  wall W along 2 as front\n\
         template top\n  slab S20 within A/2 .. B/3\n",
    ));
    let sides = |id: &str| {
        let it = g.items.iter().find(|i| i.id.to_string() == id).unwrap();
        it.sides.as_ref().map(|s| (s.outside.len(), s.inside.len()))
    };
    // rooms on both sides
    assert_eq!(sides("L00/wall/room"), None);
    // the roof covers only the north side
    assert_eq!(sides("L01/wall/front"), Some((1, 1)));
    let it = g
        .items
        .iter()
        .find(|i| i.id.to_string() == "L01/wall/front")
        .unwrap();
    let Profile::Polygon { outer, .. } = &it.sides.as_ref().unwrap().outside[0].profile else {
        panic!()
    };
    assert!(outer.iter().all(|q| q.y <= 5000.0), "{outer:?}");
    assert_eq!(sides("L00/wall/free"), Some((1, 0)));
}

#[test]
fn ceilings_hang_below_the_slab_and_leave_stairwells_open() {
    let p = project(
        "building \"C\"\ngrid x A..C every 5000\ngrid y 1..2 every 5000\n\
         level L00 at 0 use t\nlevel RF at 3000 use r\n\
         type wall W thickness 200 material masonry\n\
         type slab S layers screed 50, concrete 150\n\
         finish office ceiling board drop 300\n\
         template t\n  wall W along 1, 2\n  wall W along A, C\n  space office within A/1 .. C/2\n\
         template r\n  slab S within A/1 .. C/2\n  void within A/1 .. B/2 as well\n",
    );
    let g = build(&p);
    let room = g.items.iter().find(|i| i.kind == Kind::Space).unwrap();
    let body = &room.parts[0].solids[0];
    assert_eq!((body.z0, body.z1), (2500.0, 2512.5));
    let slab = g.items.iter().find(|i| i.kind == Kind::Slab).unwrap();
    let hole = slab.solids[0].profile.area();
    assert!((body.profile.area() - hole).abs() < 1.0);
    assert!(hole < 50e6);
    let bodies = slab.layer_bodies(None);
    let z: Vec<_> = bodies
        .iter()
        .map(|(l, b)| (&*l.material, b.z0, b.z1))
        .collect();
    assert_eq!(
        z,
        [("screed", 2950.0, 3000.0), ("concrete", 2800.0, 2950.0)]
    );
}

#[test]
fn a_ceiling_has_a_lower_border_along_its_walls() {
    let with = |shape: &str, border: &str| {
        let p = project(&format!(
            "building \"C\"\ngrid x A B C at 0 3000 6000\ngrid y 1 2 3 at 0 2000 4000\nlevel L00 at 0\nlevel RF at 3000\n\
             type wall W thickness 200 material masonry\ntype slab S thickness 200 material concrete\n\
             finish living ceiling board drop 100 border {border}\n\
             override L00\n  wall W loop {shape} as ring\n  space living outline {shape} as room\n\
             override RF\n  slab S within A/1 .. C/3\n"
        ));
        build(&p)
    };
    let made = |width: u32, shape: &str| {
        let g = with(shape, &format!("{width} drop 350"));
        let room = g.items.iter().find(|i| i.kind == Kind::Space).unwrap();
        room.parts[0].clone()
    };
    let b = made(500, "A/1 C/1 C/3 A/3");
    let layers::Edge {
        line: ring,
        low,
        high,
        ..
    } = layers::border(&b).unwrap();
    // 100 of the wall and 500; 2800 less 350 and less 100
    assert_eq!((low, high), (2450.0, 250.0));
    assert_eq!(ring[0], Point2::new(600.0, 600.0));
    assert_eq!(ring[2], Point2::new(5400.0, 3400.0));
    let flat: f64 = b.solids.iter().map(|s| s.profile.area()).sum();
    assert!((flat - 24e6).abs() < 1.0);
    // light in it: the lip leaves 100 open, the field goes on over a trough of 120
    let g = with("A/1 C/1 C/3 A/3", "600 drop 450 cove");
    let room = g.items.iter().find(|i| i.kind == Kind::Space).unwrap();
    let e = layers::border(&room.parts[0]).unwrap();
    assert_eq!(
        (e.line[0], e.low, e.high),
        (Point2::new(700.0, 700.0), 2350.0, 350.0)
    );
    let (back, lip) = e.trough.unwrap();
    assert_eq!((back[0], lip), (Point2::new(580.0, 580.0), 250.0));
    let strip = &room.parts[1];
    assert_eq!(
        (strip.material.as_str(), strip.solids[0].z0),
        ("light", 2600.0)
    );
    // along the north wall only: from wall to wall
    let g = with("A/1 C/1 C/3 A/3", "north 600 drop 450 cove");
    let room = g.items.iter().find(|i| i.kind == Kind::Space).unwrap();
    let e = layers::border(&room.parts[0]).unwrap();
    assert!(!e.closed);
    let ys = |v: &[Point2]| v.iter().map(|q| q.y).collect::<Vec<_>>();
    assert_eq!(ys(&e.line), [3300.0, 3300.0]);
    let (back, lip) = e.trough.unwrap();
    assert_eq!((ys(&back), lip), (vec![3420.0, 3420.0], 250.0));
    // from the face of one wall to that of the other
    assert!((back[0].x - back[1].x).abs() == 5800.0, "{back:?}");
    let flat = room.parts[0].solids[..2].iter();
    assert!((flat.map(|s| s.profile.area()).sum::<f64>() - 24e6).abs() < 1.0);
    // a pipe of 110 beside the trough is under the low part, one over its edge is not
    let p = bimowl_core::model::RoomFinish {
        drop: 100.0,
        border: Some(bimowl_core::model::Border {
            side: Some(bimowl_core::model::Along::North),
            width: 600.0,
            drop: 450.0,
            cove: true,
        }),
        ..Default::default()
    };
    let hangs = |y: f64| layers::drop_at(&p, room, Point2::new(3000.0, y), 55.0);
    assert_eq!(
        (hangs(3500.0), hangs(3450.0), hangs(2000.0)),
        (450.0, 100.0, 100.0)
    );
    // round the inner corner of an L: field 4800 x 800 and 1800 x 2000 beside it
    let l = made(500, "A/1 C/1 C/2 B/2 B/3 A/3");
    let field = l.solids[0].profile.area();
    assert!(
        (field - (4800.0 * 800.0 + 1800.0 * 2000.0)).abs() < 1.0,
        "{field}"
    );
    // no field is left between two borders: none
    assert!(layers::border(&made(1950, "A/1 C/1 C/3 A/3")).is_none());
}

#[test]
fn a_ribbon_goes_round_the_corner() {
    let g = |more: &str| {
        let src = format!(
            "grid x A..C every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\nlevel R at 3000\n\
             type wall W thickness 300 material masonry\n\
             type window RB height 1000 every 1500 sill 900\n\
             template t\n  wall W along 1, 2 from A to C\n  wall W along A, C from 1 to 2\n{more}"
        );
        let l = MemLoader([("t.bimowl".to_string(), src)].into());
        let (p, d) = load("t.bimowl", &l);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        let g = build(&p);
        // frame bodies and the way in x of each window
        let of = |id: &str| {
            let it = g.items.iter().find(|i| i.id.to_string() == id).unwrap();
            let part = |pane: bool| it.parts.iter().filter(move |q| q.pane == pane);
            let xs = part(false)
                .flat_map(|q| &q.solids)
                .flat_map(|s| match &s.profile {
                    Profile::Polygon { outer, .. } => outer.iter().map(|q| q.x).collect(),
                    Profile::Circle { .. } => Vec::new(),
                });
            let (lo, hi) = xs.fold((f64::MAX, f64::MIN), |a, x| (a.0.min(x), a.1.max(x)));
            (
                lo.round(),
                hi.round(),
                part(false).map(|q| q.solids.len()).sum::<usize>(),
            )
        };
        of("L/window/1")
    };
    let (lo, hi, alone) = g("  window RB along 1\n");
    assert_eq!((lo, hi), (150.0, 11850.0), "stops at the walls at its ends");
    let (lo, hi, round) = g("  window RB along 1, C\n");
    // the post is in the middle of the corner, 80 wide
    assert_eq!((lo, hi), (150.0, 12040.0));
    assert_eq!(round, alone + 1);
}

/// A room of 4.8 x 4.8 m between walls of 200, with `line` in it.
fn furnished(line: &str) -> (Project, Geometry) {
    let p = project(&format!(
        "building \"F\"\ngrid x A B at 0 5000\ngrid y 1 2 at 0 5000\nlevel L0 at 0 use t\n\
         level L1 at 3000\ntype wall W20 thickness 200 material masonry\ntemplate t\n  \
         wall W20 along 1, 2 from A to B\n  wall W20 along A, B from 1 to 2\n  \
         space living within A/1 .. B/2 as living\n  furnish living: {line}\n"
    ));
    let g = build(&p);
    (p, g)
}

/// What hangs or lines a wall: a curtain opens at the windows, a sofa stands before a panel, a
/// lamp hangs over its table; and the coats of `finish` leave doors and windows free.
#[test]
fn a_room_is_dressed() {
    let p = project(
        "building \"F\"\ngrid x A B at 0 5000\ngrid y 1 2 at 0 5000\nlevel L0 at 0 use t\n\
         level L1 at 3000 use r\ntype wall W20 thickness 200 material masonry\n\
         type slab S20 thickness 200 material concrete\ntype door D90 size 900x2100\n\
         type window F18 size 1800x1500 sill 900\n\
         finish living floor wood walls plaster skirting stone ceiling board drop 300\n\
         template r\n  slab S20 within A/1 .. B/2\ntemplate t\n  slab S20 within A/1 .. B/2\n  \
         wall W20 along 1, 2 from A to B\n  wall W20 along A, B from 1 to 2\n  \
         door D90 on 1 between A and B\n  window F18 on B between 1 and 2\n  \
         space living within A/1 .. B/2 as living\n  \
         furnish living: curtain along east, sofa on west, panel along west, \
         table centre, pendant over table, art on north, floor-lamp on north from west 300, \
         plant on north from east 300, round-table before sofa\n",
    );
    let g = build(&p);
    let it = |n: &str| g.get(&id(&format!("L0/piece/living.{n}"))).unwrap();
    let bx = |n: &str| corners(&it(n).solids[0]);
    // open: cloth on both sides of the glass, which lies from 1600 to 3400
    let cloth = it("curtain").parts.iter().find(|x| x.material == "sheer");
    let cloth: Vec<_> = cloth.unwrap().solids.iter().map(corners).collect();
    assert_eq!(cloth.len(), 2);
    let ys = |b: &(Point2, Point2)| (b.0.y.round(), b.1.y.round());
    let mut at: Vec<_> = cloth.iter().map(ys).collect();
    at.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(at, [(1180.0, 1680.0), (3320.0, 3820.0)]);
    // it ends under the ceiling: 3000 less the slab, 300 and the board
    let top = it("curtain").solids[0].z1;
    assert!((2480.0..=2500.0).contains(&top), "{top}");
    assert_eq!(bx("sofa").0.x, 150.0);
    assert_eq!(bx("panel").0.x, 100.0);
    let mid = |n: &str| (bx(n).0.x + bx(n).1.x, bx(n).0.y + bx(n).1.y);
    assert_eq!(mid("pendant"), mid("table"));
    assert!(it("pendant").solids[0].z0 >= 1600.0);
    assert_eq!(it("art").solids[0].z0, 1050.0);
    for n in [
        "floor-lamp",
        "plant",
        "round-table",
        "art",
        "panel",
        "pendant",
    ] {
        assert!(!it(n).parts.is_empty(), "{n}");
        for s in it(n).parts.iter().flat_map(|x| &x.solids) {
            assert!(s.z0 < s.z1 && s.profile.area() > 0.0, "{n}");
        }
    }

    let coats = finishes::coats(&p, &g);
    let (_, parts) = &coats[0];
    let volume = |m: &str| {
        let of = parts.iter().filter(|x| x.material == m);
        of.flat_map(|x| &x.solids).map(Prism::volume).sum::<f64>() / 3e6
    };
    assert!((volume("wood") - 25.0).abs() < 0.01, "{}", volume("wood"));
    // 4 x 4.8 m of wall, less the door and the window, and the 60 mm deep sides of these
    let faces = 4.0 * 4.8 * (top / 1000.0) - 0.9 * 2.1 - 1.8 * 1.5;
    let sides = 0.06 * (2.0 * 2.1 + 0.9 + 2.0 * (1.8 + 1.5));
    let all = volume("plaster");
    assert!((all - faces - sides).abs() < 0.1, "{all} {faces} {sides}");
    // 12 x 80 mm along the walls less the door; `volume` is in m2 of a 3 mm coat
    let foot = (4.0 * 4.8 - 0.9) * 0.08 * 4.0;
    assert!((volume("stone") - foot).abs() < 0.02, "{}", volume("stone"));
}

#[test]
fn concrete_over_painted_rooms_is_painted() {
    let src = |finish: &str, slab: &str| {
        format!(
            "grid x A..B at 0 6000\ngrid y 1..2 at 0 5000\nlevel L00 at 0 use rooms\nlevel L01 at 3000 use lid\n\
             type wall W thickness 200 material brick\ntype slab S {slab}\n{finish}\n\
             template rooms\n  wall W along 1, 2, A, B\n  space living within A/1 .. B/2\n\n\
             template lid\n  slab S within A/1 .. B/2\n"
        )
    };
    let concrete = "thickness 200 material concrete";
    let lids = |finish: &str, slab: &str| {
        let p = project(&src(finish, slab));
        finishes::overhead(&p, &build(&p))
    };
    let all = lids("finish living walls paint", concrete);
    assert_eq!(all.len(), 1);
    let lid = &all[0].1;
    close(lid.z1, 2800.0);
    close(lid.z1 - lid.z0, 3.0);
    close(lid.profile.area(), 6000.0 * 5000.0);
    for (finish, slab) in [
        ("", concrete),
        ("finish living floor oak", concrete),
        ("finish living walls paint ceiling concrete", concrete),
        ("finish living walls paint", "thickness 200 material wood"),
    ] {
        assert!(lids(finish, slab).is_empty(), "{finish} {slab}");
    }
}

/// Lowest and highest corner in plan.
fn corners(s: &Prism) -> (Point2, Point2) {
    let Profile::Polygon { outer, .. } = &s.profile else {
        panic!("a circle");
    };
    let low = |f: fn(&Point2) -> f64| outer.iter().map(f).fold(f64::MAX, f64::min);
    let high = |f: fn(&Point2) -> f64| outer.iter().map(f).fold(f64::MIN, f64::max);
    (
        Point2::new(low(|q| q.x), low(|q| q.y)),
        Point2::new(high(|q| q.x), high(|q| q.y)),
    )
}

#[test]
fn furniture_stands_by_walls_and_by_pieces() {
    let (p, g) = furnished(
        "sofa on south, coffee-table before sofa gap 500, armchair x2 beside coffee-table gap 300, \
         wardrobe along north, shelf on east from north 700, table centre look east, desk beside sofa east",
    );
    let bx = |name: &str| {
        let i = p
            .elements
            .iter()
            .position(|e| e.id() == id(&format!("L0/piece/living.{name}")));
        let i = i.unwrap();
        let Profile::Polygon { outer, .. } = &g.items[i].solids[0].profile else {
            panic!("a box");
        };
        let xs = outer.iter().map(|q| q.x);
        let ys = outer.iter().map(|q| q.y);
        let r = [
            xs.clone().fold(Mm::MAX, Mm::min),
            ys.clone().fold(Mm::MAX, Mm::min),
            xs.fold(Mm::MIN, Mm::max),
            ys.fold(Mm::MIN, Mm::max),
        ];
        r.map(|v| v.round() as i64)
    };
    assert_eq!(bx("sofa"), [1400, 100, 3600, 1050]);
    assert_eq!(bx("coffee-table"), [1950, 1550, 3050, 2150]);
    assert_eq!(bx("armchair.1"), [800, 1425, 1650, 2275]);
    assert_eq!(bx("armchair.2"), [3350, 1425, 4200, 2275]);
    assert_eq!(bx("wardrobe"), [100, 4300, 4900, 4900]);
    assert_eq!(bx("shelf"), [4550, 3300, 4900, 4200]);
    assert_eq!(bx("table"), [2050, 1700, 2950, 3300]);
    assert_eq!(bx("desk"), [3700, 100, 5100, 800]);
}

/// Islands back to back, a chair before each desk, visitors across one; what stands along a wall keeps its floor.
#[test]
fn desks_are_spread_over_the_floor() {
    let (p, g) = furnished(
        "wardrobe along north, desk x4 spread by 4 look south, chair before desk, chair x2 across desk.1 as visitor",
    );
    let at = |name: &str| {
        let id = format!("L0/piece/living.{name}");
        let i = p.elements.iter().position(|e| e.id().to_string() == id);
        let all = furniture::frames(&p, &g.items);
        let f = all
            .iter()
            .find(|f| Some(f.0) == i)
            .unwrap()
            .1
            .clone()
            .unwrap();
        let m = f.at(0.0, f.depth / 2.0);
        let r = |v: f64| v.round() as i64;
        [r(m.x), r(m.y), r(f.front.y)]
    };
    // the wardrobe is 600 deep and 900 before it are free: 3300 are left of 4800
    assert_eq!(at("desk.1"), [1800, 1400, -1]);
    assert_eq!(at("desk.2"), [1800, 2100, 1]);
    assert_eq!(at("desk.3"), [3200, 1400, -1]);
    let (chair, one) = (at("chair.1"), at("desk.1"));
    assert!(chair[1] < one[1] && chair[2] == 1, "{chair:?}");
    assert_eq!(at("chair.4")[2], -1);
    let two = [at("visitor.1"), at("visitor.2")];
    assert!(two.iter().all(|v| v[1] > one[1] && v[2] == -1), "{two:?}");
    assert_eq!((two[0][0] - two[1][0]).abs(), 700);
    let (p, g) = furnished("desk x20 spread by 4");
    let why = furniture::frames(&p, &g.items).remove(0).1.unwrap_err();
    assert_eq!(why, "living has no room for 20 of them");
}

#[test]
fn chairs_go_round_a_table_as_far_as_it_reaches() {
    let why = |line: &str| -> Vec<String> {
        let (p, g) = furnished(line);
        let all = furniture::frames(&p, &g.items).into_iter();
        all.filter_map(|(_, f)| f.err()).collect()
    };
    for n in 1..=6 {
        let line = format!("table centre, chair x{n} around table");
        assert_eq!(why(&line), [""; 0], "{n}");
        let (p, g) = furnished(&line);
        let at = furniture::frames(&p, &g.items);
        for (i, a) in at.iter().enumerate().skip(1) {
            for (_, b) in &at[..i] {
                let (a, b) = (a.1.as_ref().unwrap(), b.as_ref().unwrap());
                assert!(
                    dist(a.at(0.0, a.depth / 2.0), b.at(0.0, b.depth / 2.0)) > 550.0,
                    "{n}"
                );
            }
        }
    }
    let many = why("table centre, chair x8 around table");
    assert_eq!(many.len(), 8);
    assert_eq!(many[0], "a table of 1600x900 has room for 6 of them");
    assert_eq!(
        why("sofa on south, desk beside sofa north, chair before desk"),
        [
            "north is not beside it but east and west are",
            "the piece it goes by has no place either"
        ]
    );
    assert_eq!(
        why("sofa on south from north 300"),
        ["the south wall has no north end"]
    );
}

/// A style gives looks where the author has said nothing; the materials stay what they are.
#[test]
fn a_style_dresses_what_the_author_has_not() {
    let text = |more: &str| {
        format!(
            "grid x A B at 0 5000\ngrid y 1 2 at 0 5000\nlevel L at 0 use t\nlevel R at 3000\n\
             type wall W thickness 200 material masonry\ntype door D size 900x2100\n\
             look mine colour \"102030\"\n{more}template t\n  wall W along 1, 2, A, B\n\
             \x20 door D on 1 between A and B as door\n  space living within A/1 .. B/2 as flat\n\
             \x20 furnish flat: sofa on north, chair on east\n"
        )
    };
    let build = |more: &str| {
        let files = [("t.bimowl".to_string(), text(more))].into();
        let r = bimowl_core::resolve::load("t.bimowl", &bimowl_core::resolve::MemLoader(files));
        let p = r.0.unwrap_or_else(|| panic!("{:?}", r.1));
        let g = crate::build(&p);
        let shown = |id: &str, stuff: &str| {
            let it = g.items.iter().find(|i| i.id.as_str() == id).unwrap();
            let part = it.parts.iter().find(|x| x.material == stuff);
            it.shown(part.unwrap_or_else(|| panic!("no {stuff} in {id}")))
                .to_string()
        };
        let all = [
            shown("L/piece/flat.sofa", "fabric"),
            shown("L/piece/flat.sofa", "wood"),
            shown("L/piece/flat.chair", "steel"),
            shown("L/door/door", "wood"),
        ];
        let f = p.types.finishes.get("living").cloned().unwrap_or_default();
        (
            all.join(" "),
            f.floor.unwrap_or_default(),
            f.walls.unwrap_or_default(),
        )
    };
    let is = |more: &str, looks: &str, floor: &str, walls: &str| {
        let want = (looks.to_string(), floor.to_string(), walls.to_string());
        assert_eq!(build(more), want, "{more}");
    };
    is("", "fabric wood steel wood", "", "");
    let japandi = "raw-linen smoked-oak black-metal honey-oak";
    is("style japandi\n", japandi, "ash-boards", "lime-wash");
    // a finish, a type and a word of the author win over the style
    is(
        "style japandi\nfinish living floor mine\n",
        japandi,
        "mine",
        "lime-wash",
    );
    let own = "mine smoked-oak black-metal honey-oak";
    is(
        "style japandi\ntype piece sofa size 2200x950 look mine\n",
        own,
        "ash-boards",
        "lime-wash",
    );
    is("style japandi: sofa mine\n", own, "ash-boards", "lime-wash");
    is("style own: wood mine\n", "fabric mine steel wood", "", "");
}

/// 3000 mm are 18 risers: nine up to the landing, eight treads of 280 to each flight.
#[test]
fn a_stair_turns_on_its_landing() {
    let well = |way: &str, top: &str| {
        let src = format!(
            "grid x A B at 0 3000\ngrid y 1 2 at 0 3700\nlevel L00 at 0 use g\n\
             level L01 at {top} use r\ntype slab S20 thickness 200 material concrete\n\
             template g\n  stair width 1200 within A/1 .. B/2 from {way} as st\n\
             template r\n  slab S20 within A/1 .. B/2\n"
        );
        let p = project(&src);
        let all = build(&p).get(&id("L00/stair/st")).unwrap().solids.clone();
        all.iter()
            .map(|s| {
                let Profile::Polygon { outer, .. } = &s.profile else {
                    panic!()
                };
                let x = outer.iter().map(|q| q.x).fold(f64::MAX, f64::min);
                let y = outer.iter().map(|q| q.y).fold(f64::MAX, f64::min);
                (x.round(), y.round(), s.z1.round(), s.profile.area().round())
            })
            .collect::<Vec<_>>()
    };
    let s = well("south turn right", "3000");
    assert_eq!(s.len(), 17);
    assert_eq!(s[0], (0.0, 0.0, 167.0, 336_000.0));
    assert_eq!(s[7], (0.0, 1960.0, 1333.0, 336_000.0));
    // all across and up to the end: 3000 x (3700 - 2240)
    assert_eq!(s[8], (0.0, 2240.0, 1500.0, 4_380_000.0));
    assert_eq!(s[9], (1800.0, 1960.0, 1667.0, 336_000.0));
    assert_eq!(s[16], (1800.0, 0.0, 2833.0, 336_000.0));
    let s = well("north turn right", "3000");
    assert_eq!((s[0].0, s[0].1), (1800.0, 3420.0));
    assert_eq!((s[16].0, s[16].1), (0.0, 3420.0));
    assert_eq!(well("south turn left", "3000")[0].0, 1800.0);
    // 17 risers: the last piece of the shorter flight is floor
    let s = well("south turn right", "2900");
    assert_eq!((s.len(), s[15].2, s[16].2), (17, 2729.0 + 0.0, 2900.0));
}

/// Q/12 of the wing by hand: 6 m along and 6 m down from D/3 (18000, 12000), turned by 30 degrees:
/// (6000 cos 30 + 6000 sin 30, 6000 sin 30 - 6000 cos 30) = (8196, -2196).
#[test]
fn a_wing_stands_at_its_angle() {
    let p = example("../tests/fixtures/wing");
    let g = build(&p);
    let c = g
        .items
        .iter()
        .find(|i| i.id.to_string() == "L00/column/Q-12")
        .unwrap();
    let Profile::Polygon { outer, .. } = &c.solids[0].profile else {
        panic!("a column of four corners");
    };
    let mid = |f: fn(&Point2) -> f64| outer.iter().map(f).sum::<f64>() / 4.0;
    assert!((mid(|q| q.x) - 26_196.15).abs() < 0.1, "{outer:?}");
    assert!((mid(|q| q.y) - 9_803.85).abs() < 0.1, "{outer:?}");
    // its sides lie along the wing
    let (a, b) = (outer[0], outer[1]);
    let turn = (b.y - a.y)
        .arctangent2(b.x - a.x)
        .to_degrees()
        .rem_euclid(90.0);
    assert!((turn - 30.0).abs() < 1e-6, "{turn}");
}

/// Four walls that open outwards by 600 on 3000: each head corner moves both ways, no volume is lost or
/// counted twice, and the thickness is square to the faces.
#[test]
fn walls_that_lean_meet_at_their_corners() {
    let src = "building \"L\"\ngrid x A..B every 6000\ngrid y 1..2 every 6000\nlevel L00 at 0 use t\n\
               level RF at 3000\ntype wall W20 thickness 200 material concrete\ntemplate t\n  \
               wall W20 loop A/1 B/1 B/2 A/2 lean 600 out as box\n";
    let l = bimowl_core::resolve::MemLoader([("m.bimowl".to_string(), src.to_string())].into());
    let p = bimowl_core::resolve::load("m.bimowl", &l)
        .0
        .expect("resolves");
    let g = build(&p);
    // a frustum shell: the line grows from 6000 to 7200 a side, the level cut is 200 x sqrt(1.04)
    let cut = 200.0 * 1.04f64.sqrt();
    let want = 4.0 * 6600.0 * cut * 3000.0;
    let have: f64 = g
        .items
        .iter()
        .flat_map(|i| &i.solids)
        .map(Prism::volume)
        .sum();
    assert!((have / want - 1.0).abs() < 1e-3, "{have} {want}");
    let heads: Vec<Point2> = (g.items.iter())
        .flat_map(|i| i.rake.as_ref().unwrap().head.clone().unwrap())
        .collect();
    let low = heads.iter().map(|q| q.x).fold(f64::MAX, f64::min);
    assert!((low + 600.0 + cut / 2.0).abs() < 1e-6, "{low}");
}

/// Holes in leaning walls are square to them: width x height up the slant x thickness is what the
/// wall loses, and what stands in the hole lies in the plane of the wall.
#[test]
fn a_hole_in_a_leaning_wall_is_square_to_it() {
    let g = build(&example("../tests/fixtures/leaning"));
    let of = |n: &str| g.items.iter().find(|i| i.id == id(n)).expect("is there");
    let lost = |it: &Item| it.voids.iter().map(Prism::volume).sum::<f64>();
    for (wall, area) in [
        ("L00/wall/pavilion.1", 2000.0 * 1200.0),
        ("L00/wall/pavilion.2", 900.0 * 2100.0),
        ("L00/wall/D.1-2", 2000.0 * 1200.0 + 1000.0 * 1000.0),
    ] {
        let it = of(wall);
        assert!((lost(it) / (area * 200.0) - 1.0).abs() < 1e-9, "{wall}");
        // the exact pieces lose as much
        let whole = it.rake.as_ref().unwrap();
        let sum = |all: Vec<Rake>| -> f64 {
            let slices = all.iter().flat_map(Rake::slices);
            slices.map(|s| s.volume()).sum()
        };
        let left = sum(leans::less(whole, &it.holes));
        let gone = sum(vec![whole.clone()]) - left;
        assert!((gone / (area * 200.0) - 1.0).abs() < 1e-6, "{wall} {gone}");
    }
    // 1200 up a wall that leans 600 on 3000
    let front = of("L00/window/front");
    let r = front.rake.as_ref().unwrap();
    assert!((r.z1 - r.z0 - 1200.0 / 1.04f64.sqrt()).abs() < 1e-6 && r.z0 == 900.0);
    let panes = front.parts.iter().filter(|x| x.pane);
    assert!(panes.flat_map(|x| &x.rakes).count() > 0);
}

/// Strips meet at the corner as walls do and stop at pads, all under the slab.
#[test]
fn strips_stop_at_pads_and_lie_under_the_slab() {
    let p = project(
        "building \"F\"\ngrid x A..B every 6000\ngrid y 1..2 every 6000\nlevel L00 at 0 use low\n\
         level RF at 3000\ntype column C40 section 400x400 material concrete\n\
         type wall W20 thickness 200 material concrete\ntype slab S20 thickness 200 material concrete\n\
         type footing P20 size 2000x2000 thickness 500 material concrete\n\
         type footing S8 width 800 thickness 400 material concrete\ntemplate low\n  \
         slab S20 within A/1 .. B/2\n  column C40 at B/1\n  wall W20 from A/2 to A/1 to B/1 as ell\n  \
         footing P20 under column *\n  footing S8 under wall *\n",
    );
    let g = build(&p);
    let of = |n: &str| {
        let it = g.items.iter().find(|i| i.id == id(n)).expect("is there");
        (it.net_volume() / 1e9, it.solids[0].z1)
    };
    close(of("L00/footing/B-1").0, 2.0);
    close(of("L00/footing/B-1").1, -200.0);
    // 6 m up and 5 m along to the pad; the corner is one square of 0.8 m, half of it past the axes
    let both = of("L00/footing/ell.1").0 + of("L00/footing/ell.2").0;
    close(both, (6.0 + 5.0) * 0.8 * 0.4);
    close(of("L00/footing/ell.1").1, -200.0);
}

/// A beam between pads lies on them; a strip ends at a raft.
#[test]
fn pads_lie_under_the_beams_of_their_level() {
    let p = project(
        "building \"F\"\ngrid x A..C every 6000\ngrid y 1..2 every 6000\nlevel L00 at 0 use low\n\
         level RF at 3000\ntype column C40 section 400x400 material concrete\n\
         type beam B50 section 300x500 material concrete\n\
         type wall W20 thickness 200 material concrete\ntype slab S20 thickness 200 material concrete\n\
         type footing P20 size 2000x2000 thickness 500 material concrete\n\
         type footing S8 width 800 thickness 400 material concrete\n\
         type footing R6 thickness 600 material concrete\ntemplate low\n  \
         slab S20 within A/1 .. C/2\n  column C40 at A..C/2\n  beam B50 from A/2 to B/2 as tie\n  \
         wall W20 from A/1 to B/1 as low\n  footing P20 under column *\n  footing S8 under wall *\n  \
         footing R6 within B/1 .. C/2 margin 500 as raft\n",
    );
    let g = build(&p);
    let of = |n: &str| g.items.iter().find(|i| i.id == id(n));
    close(of("L00/footing/A-2").expect("a pad").solids[0].z1, -500.0);
    close(of("L00/footing/raft").expect("a raft").solids[0].z1, -200.0);
    assert!(of("L00/footing/C-2").is_none(), "it stands on the raft");
    close(
        of("L00/footing/low").expect("a strip").net_volume() / 1e9,
        5.5 * 0.8 * 0.4,
    );
}

#[test]
fn a_piece_turns_a_corner_and_every_shape_has_parts() {
    use crate::furniture::{Frame, open, outline, parts};
    use bimowl_core::model::{PIECES, PieceType};
    let at = |left| Frame {
        back: Point2::new(0.0, 0.0),
        front: Point2::new(0.0, 1.0),
        width: 2700.0,
        depth: 1700.0,
        left,
    };
    // 2700 x 950 and a wing of 950 x 750
    for left in [false, true] {
        let f = at(left);
        let ring = outline("corner-sofa", &f, 0.0);
        let area = Profile::poly(ring.clone()).area();
        assert!(
            (area - (2700.0 * 950.0 + 950.0 * 750.0)).abs() < 1.0,
            "{area}"
        );
        // counter-clockwise either way
        let turn = |(a, b): (&Point2, &Point2)| a.x * b.y - b.x * a.y;
        let next = ring.iter().cycle().skip(1);
        assert!(ring.iter().zip(next).map(turn).sum::<f64>() > 0.0);
        // what stands before it stands before the long arm
        let o = open("corner-sofa", &f);
        assert_eq!((o.width, o.depth), (1750.0, 950.0));
        let wing = if left {
            f.at(-1350.0, 0.0)
        } else {
            f.at(1350.0, 0.0)
        };
        let gap = (o.back.x - wing.x).abs() - o.width / 2.0;
        assert!((gap - 950.0).abs() < 1e-6, "{gap}");
    }
    let room = crate::furniture::Around {
        height: 2700.0,
        floor: 0.0,
        windows: Vec::new(),
    };
    for (shape, size) in PIECES {
        let t = PieceType::built_in(shape).unwrap();
        let f = Frame {
            width: size[0],
            depth: size[1],
            ..at(false)
        };
        let all = parts(&t, &f, &room);
        assert!(!all.is_empty(), "{shape}");
        for s in all.iter().flat_map(|x| &x.solids) {
            assert!(s.z0 < s.z1 && s.profile.area() > 0.0, "{shape}");
        }
    }
}

/// The coats of a room under a slope are as large as its lining says, and end at its ceiling.
#[test]
fn coats_go_up_to_the_slope() {
    let p = project(include_str!("../../../tests/fixtures/dormers/main.bimowl"));
    let g = build(&p);
    let i = (p.elements.iter()).position(|e| e.id() == id("L01/space/attic.living"));
    let i = i.unwrap();
    let l = g.lining(&p, i).unwrap();
    let coats = finishes::coats(&p, &g);
    let parts = &coats.iter().find(|c| c.0 == i).unwrap().1;
    let paint = parts.iter().find(|x| x.material == "paint").unwrap();
    assert_eq!(paint.faces.len(), l.walls.len());
    // the sides of three windows and a door
    assert_eq!(paint.solids.len(), 3 * 4 + 3);
    for s in &l.walls {
        for (q, z) in [(s.a, s.high[0]), (s.b, s.high[1])] {
            let over = g.items[i].over(q).unwrap_or(f64::MAX);
            assert!(z < over + 1.0, "{s:?} {over}");
        }
    }
    // its ceiling is a board under the slope, not a plate at the height of the knee walls
    let board = &g.items[i].parts[0];
    assert!(board.solids.is_empty() && board.faces.len() > 6);
    assert!(board.faces.iter().all(|f| f.top(f.centre()) > 4000.0));
}

/// Under a ridge a lamp hangs from the slope above it, not from the height of the knee walls.
#[test]
fn a_lamp_hangs_from_the_slope() {
    let src = include_str!("../../../tests/fixtures/dormers/main.bimowl");
    let p = project(&format!(
        "{src}\noverride L01\n  furnish living: table centre, pendant over table\n"
    ));
    let g = build(&p);
    let of = |x: &str| g.items.iter().find(|i| i.id == id(x)).unwrap();
    let lamp = of("L01/piece/attic.living.pendant");
    let cord = lamp.parts.iter().find(|x| x.material == "steel").unwrap();
    let Profile::Circle { center, .. } = cord.solids[0].profile else {
        panic!("a cord is round");
    };
    let over = of("L01/space/attic.living").over(center).unwrap();
    assert!((cord.solids[0].z1 - over).abs() < 1.0, "{over}");
    assert!(cord.solids[0].z1 - cord.solids[0].z0 > 500.0);
}

#[test]
fn the_nearest_finish_counts() {
    let src = include_str!("../../../tests/golden/resolve/finish-rooms.bimowl");
    let l = MemLoader([("m.bimowl".to_string(), src.to_string())].into());
    let p = load("m.bimowl", &l).0.expect("resolves");
    let of = |id: &str| {
        let e = p.elements.iter().find(|e| e.id().to_string() == id);
        p.worn(e.expect(id)).cloned()
    };
    let hall = of("L00/space/hall").expect("worn");
    // the parts of the level are laid over those of the use
    assert_eq!(hall.floor.as_deref(), Some("tile"));
    assert_eq!((hall.ceiling.as_deref(), hall.drop), (Some("board"), 230.0));
    let landing = of("L01/space/hall").expect("worn");
    assert!(landing.ceiling.is_none() && landing.floor == hall.floor);
    let den = of("L00/space/house.den").expect("worn");
    assert!(den.floor.as_deref() == Some("oak") && den.walls.is_none());
    let g = build(&p);
    let hung: Vec<usize> = g.items.iter().map(|i| i.parts.len()).collect();
    assert_eq!(hung.iter().filter(|n| **n > 0).count(), 1, "{hung:?}");
}

/// One flight of 18 steps of 166.7 x 222.2 mm, 4000 long and 1000 wide.
fn flight(kind: &str) -> Geometry {
    let src = format!(
        "building \"T\"\ngrid x A B at 0 6000\ngrid y 1 2 at 0 4000\nlevel L00 at 0\nlevel L01 at 3000\n\
         type stair S {kind}\noverride L00\n  \
         stair S width 1000 from A/1+(1000,2000) to A/1+(5000,2000) as st\n"
    );
    build(&project(&src))
}

#[test]
fn a_cast_stair_is_steps_on_a_leaning_slab() {
    let g = flight("material concrete thickness 150");
    let it = g.get(&id("L00/stair/st")).unwrap();
    // 150 at right angles are 187.5 upright; the foot is cut level 250 long
    let side = 4000.0 * 166.667 / 2.0 + 4000.0 * 187.5 - 187.5 * 250.0 / 2.0;
    close(it.parts.iter().map(Part::volume).sum(), side * 1000.0);
}

#[test]
fn a_stair_of_timber_has_treads_and_strings() {
    let g = flight("material oak strings steel steps open");
    let it = g.get(&id("L00/stair/st")).unwrap();
    let [treads, strings] = &it.parts[..] else {
        panic!("{:?}", it.parts)
    };
    // between two plates of 12
    close(treads.volume(), 45.0 * 4000.0 * 976.0);
    assert_eq!(
        (treads.material.as_str(), strings.material.as_str()),
        ("oak", "steel")
    );
    let top = strings.rakes.iter().map(|r| r.z1).fold(0.0, Mm::max);
    close(top, 3000.0);
    let closed = flight("material oak strings steel");
    let closed = closed.get(&id("L00/stair/st")).unwrap();
    // 18 boards of 20 under the fronts
    let more = closed.parts[0].volume() - treads.volume();
    close(more, 18.0 * 20.0 * (3000.0 / 18.0 - 45.0) * 976.0);
}

/// A terrace in the garden stands on its paving and one over a floor on that; a parasol leaves the
/// table under it alone.
#[test]
fn furniture_in_the_garden_stands_on_the_paving() {
    let src = "grid x A..B every 6000\ngrid y 1..2 every 5000\nlevel L at 0 use t\n\
               site ground 9000 at -200\nsite paving south size 6000x4000 as patio\n\
               type slab S thickness 200 material concrete\ntemplate t\n  slab S within A/1 .. B/2\n  \
               space terrace within patio as out\n  space terrace within A/1 .. B/2 as on\n  \
               furnish out: table centre as t, chair x4 around t, parasol over t, lounger on east\n  \
               furnish on: bench on north\n";
    let l = bimowl_core::resolve::MemLoader([("t.bimowl".to_string(), src.to_string())].into());
    let (p, d) = bimowl_core::resolve::load("t.bimowl", &l);
    let p = p.unwrap_or_else(|| panic!("{d:?}"));
    let g = build(&p);
    let low = |name: &str| {
        let i = p.elements.iter().position(|e| e.name == name).unwrap();
        let all = g.items[i].parts.iter().flat_map(|x| &x.solids);
        all.map(|s| s.z0).fold(f64::MAX, f64::min)
    };
    // the paving stands 20 mm out of the ground
    let named = ["out.t", "out.chair.1", "out.parasol", "out.lounger"];
    assert_eq!(named.map(low), [-180.0; 4]);
    assert_eq!(low("on.bench"), 0.0);
    let i = p
        .elements
        .iter()
        .position(|e| e.name == "out.parasol")
        .unwrap();
    // one walks under its cloth
    assert_eq!(g.items[i].solids[0].z0, 2020.0);
}
