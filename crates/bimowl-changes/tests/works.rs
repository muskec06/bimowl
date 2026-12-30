// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A floor with two walls moved, counted by hand (tests/fixtures/refit).

use bimowl_changes::works::{Works, of};
use bimowl_core::model::{Kind, Project};
use bimowl_core::resolve::{Loader, Variant, load_with};
use bimowl_qto::Measure::{self, *};

struct One(String);

impl Loader for One {
    fn read(&self, _: &str) -> Result<String, String> {
        Ok(self.0.clone())
    }
}

fn text() -> String {
    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{root}/../../tests/fixtures/refit/main.bimowl");
    std::fs::read_to_string(path).unwrap()
}

/// The fixture as it stands, with other works.
fn with(works: &str) -> String {
    let all = text();
    let (stands, _) = all.split_once("\nworks\n").unwrap();
    format!("{stands}\nworks\n{works}\n")
}

fn load(text: &str, before: bool) -> Project {
    let v = Variant {
        before,
        ..Variant::default()
    };
    let l = load_with("m.bimowl", &One(text.into()), &v);
    l.project.unwrap_or_else(|| panic!("{:?}", l.diags))
}

fn works(text: &str) -> (Project, Works) {
    let p = load(text, false);
    let w = of(&p, &bimowl_geom::build(&p)).unwrap();
    // the same from the other side
    let q = load(text, true);
    assert_eq!(of(&q, &bimowl_geom::build(&q)).unwrap(), w);
    (p, w)
}

/// Sum of a measure over the rows of a type that go or are new.
fn sum(w: &Works, down: bool, kind: Kind, ty: &str, m: Measure) -> f64 {
    let rows = w.t.rows.iter();
    let rows = rows.filter(|r| r.down == down && r.kind == kind && r.type_name == ty);
    let v: f64 = rows.filter_map(|r| r.get(m)).sum();
    (v * 1e6).round() / 1e6
}

/// Elements that are new or go, with how much of them.
fn some(p: &Project, share: &[f64]) -> Vec<String> {
    let all = p.elements.iter().zip(share).filter(|x| *x.1 > 0.0);
    all.map(|(e, v)| format!("{} {v:.2}", e.id())).collect()
}

fn down(p: &Project, w: &Works) -> Vec<String> {
    match p.works.as_deref() {
        Some(bimowl_core::model::Works::Before(b)) => some(b, &w.down),
        _ => panic!("no works"),
    }
}

#[test]
fn two_walls_move() {
    let (_, w) = works(&text());
    let w = &w;
    // walls between the faces of the outer ones: 8.0 - 0.3 and 5.0 - 0.15 - 0.05 long, 3.0 high
    let area = (7.7 + 4.8) * 3.0 - 2.0 * 0.9 * 2.1;
    assert_eq!(sum(w, true, Kind::Wall, "W10", NetSideArea), 33.72);
    assert!((area - 33.72_f64).abs() < 1e-9);
    assert_eq!(sum(w, true, Kind::Wall, "W10", Volume), 3.372);
    assert_eq!(sum(w, true, Kind::Door, "D90", Count), 2.0);
    // the way to the terrace: 2.4 x 2.2 out of the outer wall, which stands
    assert_eq!(sum(w, true, Kind::Wall, "W30", NetSideArea), 5.28);
    assert_eq!(sum(w, true, Kind::Wall, "W30", Volume), 1.584);
    assert_eq!(sum(w, true, Kind::Opening, "-", Count), 1.0);
    // 9.0 - 0.3 and 4.0 - 0.15 - 0.075 long, two doors
    assert_eq!(sum(w, false, Kind::Wall, "W15", NetSideArea), 33.645);
    assert_eq!(sum(w, false, Kind::Wall, "W30", NetSideArea), 0.0);
    assert_eq!(sum(w, false, Kind::Door, "D90", Count), 2.0);
    let board = w.t.layers.iter().filter(|(_, r)| r.material == "board");
    let board: f64 = board.filter_map(|(_, r)| r.get(Area)).sum();
    assert!((board - 4.0 * 33.645).abs() < 1e-6);
}

#[test]
fn a_storey_on_top_leaves_all_standing() {
    let (p, w) = works(&with(
        "level L02 at 6000\noverride L01\n  wall W30 along 1, 2 from A to C\n  wall W30 along A, C from 1 to 2\noverride L02\n  slab S30 within A/1 .. C/2 as plate",
    ));
    assert!(down(&p, &w).is_empty(), "{:?}", down(&p, &w));
    let new = some(&p, &w.new);
    assert_eq!(new.len(), 5, "{new:?}");
    assert!(
        new.iter()
            .all(|x| x.starts_with("L01/wall") || x.starts_with("L02/slab"))
    );
}

#[test]
fn another_window_where_the_old_one_was() {
    let (p, w) = works(&with(
        "type window F15 size 1500x1400 sill 900\noverride L00\n  replace window bed with F15",
    ));
    let gone = down(&p, &w);
    assert_eq!(gone[1..], ["L00/window/bed 1.00"], "{gone:?}");
    // 0.3 m wider: that much of the wall goes, 0.15 on each side
    assert_eq!(sum(&w, true, Kind::Wall, "W30", NetSideArea), 0.42);
    assert_eq!(sum(&w, false, Kind::Window, "F15", Count), 1.0);
    assert_eq!(sum(&w, false, Kind::Wall, "W30", NetSideArea), 0.0);
}

#[test]
fn a_door_is_walled_up() {
    let (p, w) = works(&with("override L00\n  remove door kitchen"));
    assert_eq!(down(&p, &w), ["L00/door/kitchen 1.00"]);
    assert_eq!(sum(&w, false, Kind::Wall, "W10", NetSideArea), 1.89);
    assert_eq!(sum(&w, true, Kind::Wall, "W10", NetSideArea), 0.0);
}

#[test]
fn a_thicker_wall_is_another_one() {
    let (p, w) = works(&with(
        "type wall W12 thickness 120 material gypsum\noverride L00\n  replace wall cross with W12",
    ));
    // its door is hung again
    assert_eq!(down(&p, &w), ["L00/wall/cross 1.00", "L00/door/bed 1.00"]);
    assert_eq!(sum(&w, false, Kind::Wall, "W12", Length), 4.8);
}

#[test]
fn a_floor_is_cut_and_a_shorter_wall_stands() {
    let (p, w) = works(&with(
        "override L01\n  void within A/1+(500,500) .. A/1+(1500,2500) as hatch\noverride L00\n  remove wall cross\n  wall W10 from A/1+(0,3000) to A/1+(3000,3000) as cross",
    ));
    assert_eq!(sum(&w, true, Kind::Slab, "S30", Area), 2.0);
    assert_eq!(sum(&w, true, Kind::Slab, "S30", Volume), 0.6);
    // 2.0 m of the wall go; its door did not stay in the part that stands
    let cut = sum(&w, true, Kind::Wall, "W10", GrossSideArea);
    assert!(cut > 0.0 && cut < 6.0, "{cut}");
    assert!(down(&p, &w).contains(&"L00/door/bed 1.00".to_string()));
    assert_eq!(sum(&w, false, Kind::Wall, "W10", NetSideArea), 0.0);
}

/// Living room 4 x 8 m before and 9 x 4 after, 4 x 4 of them the same; the bedroom grows from 15 to 20 m2.
#[test]
fn a_room_that_grows_is_no_new_one() {
    let p = load(&text(), false);
    let w = of(&p, &bimowl_geom::build(&p)).expect("works");
    let share = |all: &[f64], p: &Project, id: &str| {
        let i = p.elements.iter().position(|e| e.id().as_str() == id);
        all[i.expect("there")]
    };
    let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-6, "{a} {b}");
    near(share(&w.new, &p, "L00/space/bed"), 5.0 / 20.0);
    near(share(&w.new, &p, "L00/space/living"), 20.0 / 36.0);
    near(share(&w.new, &p, "L00/space/child"), 1.0);
    let b = load(&text(), true);
    near(share(&w.down, &b, "L00/space/living"), 0.5);
    near(share(&w.down, &b, "L00/space/bed"), 0.0);
}

/// The lift of three storeys goes to a fourth and stops on L01 too; it stands, as its shaft does.
#[test]
fn a_lift_with_more_stops_is_altered() {
    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{root}/../../tests/fixtures/stops/main.bimowl");
    let text = std::fs::read_to_string(path).unwrap();
    let p = load(&text, false);
    let w = of(&p, &bimowl_geom::build(&p)).expect("works");
    let told: Vec<_> = (w.altered.iter())
        .map(|x| {
            (
                x.kind,
                x.name.as_str(),
                x.levels.0.join(" "),
                x.levels.1.join(" "),
            )
        })
        .collect();
    let all = "L00 L01 L02 L03".to_string();
    assert_eq!(
        told,
        [
            ("lift", "lift", "L00 L02".to_string(), all.clone()),
            ("shaft", "riser", "L00 L01 L02".to_string(), all),
        ]
    );
    let i = p.elements.iter().position(|e| e.kind() == Kind::Lift);
    assert_eq!(w.new[i.unwrap()], 0.0);
    // two doors to it are new, on L01 and L03; one inside each of two storeys
    assert_eq!(sum(&w, false, Kind::Door, "D90", Count), 4.0);
    // one floor is 6 x 4 m, the other 1 x 6 more
    let carpet = w.t.layers.iter().filter(|x| x.1.material == "carpet");
    let area: f64 = carpet.filter_map(|x| x.1.get(Area)).sum();
    assert!((area - 30.0).abs() < 1e-6, "{area}");
    let new: Vec<&str> = w.t.site.iter().map(|x| x.name.as_str()).collect();
    assert_eq!(new, ["terrace.2.south", "terrace.2.east", "terrace.2.fill"]);
    // a storey less: the same lift, its stops the other way round
    let less = text.replace("levels L00..L03 cars", "levels L00..L01 cars");
    let w = of(
        &load(&less, false),
        &bimowl_geom::build(&load(&less, false)),
    )
    .expect("works");
    assert_eq!(w.altered[0].levels.1, ["L00", "L01"]);
}

/// Pipes nobody writes: what a new radiator needs is new, what fed one that goes comes down, the rest stands.
#[test]
fn pipes_are_part_of_the_works() {
    let heated = |works: &str| {
        with(works).replace(
            "\nworks\n",
            "\ntype piece R10 shape radiator size 1000x100 height 600 watts 1000\noverride L00\n  furnish living: boiler on east from north 600, R10 on south as low\n  furnish hall: R10 on north from west 300 as hall\nworks\n",
        )
    };
    let long = |w: &Works, down: bool| -> f64 {
        let rows = w.t.rows.iter();
        let rows = rows.filter(|r| r.down == down && r.kind == Kind::Pipe);
        rows.filter_map(|r| r.get(Length)).sum()
    };
    let (_, w) = works(&heated("override L00\n  remove window kitchen"));
    assert_eq!((long(&w, false), long(&w, true)), (0.0, 0.0));
    let (p, w) = works(&heated("override L00\n  furnish bed: R10 on west as bed"));
    let (new, down) = (long(&w, false), long(&w, true));
    let all: f64 = bimowl_pipes::parts(&p, &bimowl_geom::build(&p))
        .iter()
        .map(|x| x.length / 1000.0)
        .sum();
    assert!(new > 1.0 && new < all, "{new} of {all}");
    // each piece once, and as long together as the takeoff says
    let pieces = bimowl_changes::works::pipes(&p, &bimowl_geom::build(&p)).expect("has works");
    let of = |fate: bimowl_changes::works::Fate| -> f64 {
        let some = pieces.iter().filter(|x| x.fate == fate);
        let long = |[a, b]: &[[f64; 3]; 2]| (0..3).map(|i| (a[i] - b[i]).abs()).sum::<f64>();
        some.map(|x| long(&x.line) / 1000.0).sum()
    };
    use bimowl_changes::works::Fate::{Down, New, Stands};
    let near = |a: f64, b: f64| assert!((a - b).abs() < 0.05, "{a} is not {b}");
    near(of(New), new);
    near(of(Down), down);
    near(of(New) + of(Stands), all);
    assert!(of(Stands) > 1.0 && pieces.iter().all(|x| x.level == "L00"));
    let (p, w) = works(&heated("override L00\n  remove piece hall.hall"));
    assert!(p.elements.len() > 5 && long(&w, true) > 1.0 && down < new);
}

fn refit_pipes(works: &str) -> String {
    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{root}/../../evals/tasks/refit-pipes/start/main.bimowl");
    format!(
        "{}\nworks\n{works}\n",
        std::fs::read_to_string(path).unwrap()
    )
}

const BATH: &str = "override L01
  remove door child-1
  remove space house.child-1
  remove piece house.child-1.bed, house.child-1.desk
  space bath within bed-1 as house.child-1
  furnish house.child-1: shower on east from south 1800, toilet on east from south 1000, basin on east from south 200
  door D100 in beds at 1400 into house.child-1 as ensuite";

/// A second bathroom joins the pipes of the first: they stay, but for those too thin for both.
#[test]
fn pipes_that_stand_stay() {
    use bimowl_changes::works::{Fate, pipes};
    use bimowl_pipes::Medium;
    let pieces = |text: &str| {
        let p = load(text, false);
        let g = bimowl_geom::build(&p);
        (
            pipes(&p, &g).expect("has works"),
            bimowl_pipes::water(&p, &g),
        )
    };
    let of = |v: &[bimowl_changes::works::Piped], fate: Fate, what: &str| {
        let some = v
            .iter()
            .filter(|x| x.fate == fate && x.type_name.starts_with(what));
        some.count()
    };
    // nothing about water: every pipe stands, to the last millimetre
    let (_, w) = works(&refit_pipes(
        "override L01\n  remove piece house.child-2.desk",
    ));
    assert!(w.t.rows.iter().all(|r| r.kind != Kind::Pipe));

    let (all, nets) = pieces(&refit_pipes(BATH));
    assert_eq!(of(&all, Fate::Down, "waste"), 0);
    assert!(of(&all, Fate::New, "waste") > 0 && of(&all, Fate::Stands, "waste") > 0);
    // the new one is farther off: it has a pipe of its own, lower than the old one
    let waste = nets.iter().find(|n| n.medium == Medium::Waste).unwrap();
    let up = waste.levels.iter().find(|l| l.level == "L01").unwrap();
    assert!(up.branches.iter().any(|b| b.apart) && up.branches.iter().any(|b| !b.apart));
    // a part is new or stands, as IFC says it
    let (_, w) = works(&refit_pipes(BATH));
    for (id, share) in &w.pipes[1] {
        let new = id.to_string().ends_with("-new");
        assert_eq!(*share, f64::from(u8::from(new)), "{id}");
    }
    assert!(waste.thin().is_empty());
    // the riser is too thin for two bathrooms
    let cold = nets.iter().find(|n| n.medium == Medium::Cold).unwrap();
    assert!(cold.thin().iter().any(|x| x.0 < x.1), "{:?}", cold.thin());
    assert!(of(&all, Fate::Down, "cold") > 0);
}

/// What feeds less than before is wider than it need be, and stays.
#[test]
fn a_pipe_that_carries_less_stays() {
    let (_, w) = works(&refit_pipes(
        "override L01\n  remove piece house.bath.shower",
    ));
    let new = w.t.rows.iter().filter(|r| r.kind == Kind::Pipe && !r.down);
    assert_eq!(new.count(), 0);
    assert!(w.t.rows.iter().any(|r| r.kind == Kind::Pipe && r.down));
}

/// The new bathroom asks for its own lights and sockets only; what hangs elsewhere stands with its cable.
#[test]
fn the_electrician_hears_only_what_is_new() {
    use bimowl_power::Sort;
    let (_, w) = works(&refit_pipes(BATH));
    assert!(!w.power.new.is_empty() && w.power.new.iter().all(|f| f.cable == 0.0));
    let board = "\noverride L00\n  furnish house.hall: fuseboard on west from north 300\n";
    let text = refit_pipes(BATH).replacen("\nworks\n", &format!("{board}\nworks\n"), 1);
    let (p, w) = works(&text);
    let of = |s: Sort| w.power.new.iter().filter(move |f| f.sort == s);
    assert!(of(Sort::Sockets).any(|f| f.rooms == ["house.child-1"] && f.count == 1));
    assert_eq!(of(Sort::Own).count(), 0);
    // each new cable is a part of its circuit, and the takeoff has the same metres
    let g = bimowl_geom::build(&p);
    let found = bimowl_power::circuits(&p, &g);
    let all = &bimowl_power::ways(&p, &g, &found)[0];
    let mut sum = 0.0;
    for f in &w.power.new {
        let mut own = found.boards[0].circuits.iter().zip(all);
        let way = own.find(|x| x.0.name == f.circuit).unwrap().1;
        assert!(f.cable < way.length, "{f:?} of {}", way.length);
        sum += f.cable / 1000.0;
    }
    let cable: f64 = (w.t.rows.iter())
        .filter(|r| r.kind == Kind::Cable && !r.down)
        .filter_map(|r| r.get(Length))
        .sum();
    assert!(sum > 5.0 && (cable - sum).abs() < 1e-6, "{cable} {sum}");
    // the bed and the desk had sockets
    assert!(w.power.gone.iter().any(|g| g.0 == "socket" && g.1 > 1));
    // a new board takes all cables with it
    let later = refit_pipes(BATH) + board;
    let (_, w) = works(&later);
    let all: f64 = w.power.new.iter().map(|f| f.cable / 1000.0).sum();
    assert!(all > 5.0 * sum, "{all} {sum}");
}

/// A bath without a window in a flat with a shaft for air: one duct, and none of what stood is priced.
#[test]
fn a_new_bath_has_a_new_duct() {
    let text = with(
        "override L00\n  wall W10 from B/1+(0,3000) to C/1+(0,3000) as small\n  space bath within B/1+(0,3000) .. C/2 as wash\n  space bedroom within B/1 .. C/1+(0,3000) as child\n  remove space living",
    )
    .replace(
        "\nworks\n",
        "\nshaft vent within A/2+(300,-900) .. A/2+(900,-300) levels L00..L01 for air\nrule room extract min 40 for bath, hall\nrule room window min 5 for hall\noverride L00\n  remove window living\nworks\n",
    );
    let (p, w) = works(&text);
    let rows = w.t.rows.iter().filter(|r| r.kind == Kind::Duct);
    let rows: Vec<_> = rows.collect();
    // the duct of the hall stands, what goes up has more in it and is still of the same size
    assert!(!rows.is_empty() && rows.iter().all(|r| !r.down), "{rows:?}");
    let new: f64 = rows.iter().filter_map(|r| r.get(Length)).sum();
    let g = bimowl_geom::build(&p);
    let all: f64 = bimowl_air::parts(&p, &g)
        .iter()
        .map(|x| x.length / 1000.0)
        .sum();
    assert!(new > 1.0 && new < all - 1.0, "{new} of {all}");
    use bimowl_changes::works::{Fate, pipes};
    let pieces = pipes(&p, &g).unwrap();
    let of = |f: Fate| pieces.iter().filter(|x| x.fate == f).count();
    assert!(of(Fate::Stands) > 0 && of(Fate::New) > 0 && of(Fate::Down) == 0);
}

/// A lamp of another type in the same place is another lamp.
#[test]
fn a_lamp_that_changes_its_type_is_new() {
    let text = refit_pipes("points house.child-1: SPOT").replacen(
        "\nworks\n",
        "\ntype lamp SPOT lumens 600 watts 7\nworks\n",
        1,
    );
    let (_, w) = works(&text);
    assert_eq!(w.power.gone, [("light", 1)]);
    assert_eq!(w.power.new.len(), 1, "{:?}", w.power.new);
    assert_eq!((w.power.new[0].count, w.power.new[0].switches), (1, 0));
    assert_eq!(w.power.new[0].rooms, ["house.child-1"]);
}
