// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Two issues of a small office, counted by hand (tests/golden/changes).

use bimowl_changes::{Change, Changes, Note, State, changes};
use bimowl_core::model::{Kind, Project};
use bimowl_core::resolve::{FsLoader, load_sources};
use bimowl_geom::Geometry;
use bimowl_qto::{Measure, Takeoff};

type All = (Project, Geometry, Takeoff);

fn load(path: &str) -> All {
    let p = load_sources(path, &FsLoader).project.expect("resolves");
    let g = bimowl_geom::build(&p);
    let t = bimowl_qto::takeoff(&p, &g);
    (p, g, t)
}

fn golden(name: &str) -> String {
    let root = env!("CARGO_MANIFEST_DIR");
    format!("{root}/../../tests/golden/changes/{name}.bimowl")
}

fn between(a: &All, b: &All) -> Changes {
    fn state(x: &All) -> State<'_> {
        State {
            p: &x.0,
            g: &x.1,
            t: &x.2,
        }
    }
    changes(state(a), state(b))
}

/// The new issue, with lines of the old one replaced.
fn edited(name: &str, swaps: &[(&str, &str)]) -> All {
    let mut text = std::fs::read_to_string(golden("old")).unwrap();
    for (a, b) in swaps {
        assert!(text.contains(a), "{a}");
        text = text.replace(a, b);
    }
    let file = std::env::temp_dir().join(format!("bimowl-{name}-{}.bimowl", std::process::id()));
    std::fs::write(&file, text).unwrap();
    let all = load(file.to_str().unwrap());
    let _ = std::fs::remove_file(file);
    all
}

#[test]
fn two_issues_counted_by_hand() {
    let (a, b) = (load(&golden("old")), load(&golden("new")));
    let c = between(&a, &b);
    let find = |id: &str| -> &Change {
        let is = |x: &&Change| x.now.is_some_and(|j| b.0.elements[j].id().as_str() == id);
        c.elements.iter().find(is).unwrap_or_else(|| panic!("{id}"))
    };
    // 25 elements in each: a window went and one came
    let new = c.elements.iter().filter(|x| x.was.is_none()).count();
    let gone: Vec<_> = c.elements.iter().filter(|x| x.now.is_none()).collect();
    assert_eq!((new, gone.len()), (1, 1));
    assert_eq!(
        a.0.elements[gone[0].was.unwrap()].id().as_str(),
        "L00/window/corner"
    );
    assert!(find("L00/window/light").was.is_none());
    // the wall, its door and both rooms on L00; five walls and two rooms on L01, which is taller;
    // four windows by their type; one door by name alone
    let changed = c.elements.iter().filter(|x| !x.notes.is_empty()).count();
    assert_eq!(changed, 2 + 2 + 5 + 2 + 4);
    assert_eq!(c.elements.iter().filter(|x| x.by_type()).count(), 4);
    assert_eq!(c.same, 25 - 1 - changed - 1);
    assert_eq!(
        find("L00/door/entrance"),
        &Change {
            was: find("L00/door/entrance").was,
            now: find("L00/door/entrance").now,
            renamed: Some("front".into()),
            notes: Vec::new(),
        }
    );
    let moved = [Note::Moved([500.0, 0.0, 0.0])];
    assert_eq!(find("L00/wall/middle").notes, moved);
    assert_eq!(find("L00/door/inner").notes, moved);
    let area = |id: &str| match &find(id).notes[..] {
        [Note::Size(m)] => m.iter().find(|x| x.0 == Measure::Area).copied(),
        x => panic!("{id}: {x:?}"),
    };
    assert_eq!(
        area("L00/space/west"),
        Some((Measure::Area, 5.0 * 6.0, 5.5 * 6.0))
    );
    assert_eq!(
        area("L00/space/east"),
        Some((Measure::Area, 4.0 * 6.0, 3.5 * 6.0))
    );
    let office = Note::Type("office".into(), "meeting".into());
    assert!(find("L01/space/east").notes.contains(&office));
    // the roof is 200 higher
    assert_eq!(c.levels.len(), 1);
    assert_eq!(c.levels[0].now, Some(("RF".into(), 6200.0)));
    assert_eq!(
        c.defined,
        [("look oak".to_string(), 0), ("window F12".to_string(), 4)]
    );
    // five windows of 1.2 x 1.4 are 1.2 x 1.5
    let w = c.quantities.iter().find(|q| q.kind == Kind::Window);
    let w = w.unwrap().measures.iter().find(|m| m.0 == Measure::Area);
    let (_, x, y) = w.unwrap();
    assert!((x - 8.4).abs() < 1e-9 && (y - 9.0).abs() < 1e-9);
    // the other way round
    let back = between(&b, &a);
    assert_eq!((back.elements.len(), back.same), (c.elements.len(), c.same));
    assert!(between(&a, &a).is_empty());
}

#[test]
fn names_of_levels_and_types_are_only_names() {
    let a = load(&golden("old"));
    let b = edited("names", &[("L01", "UP"), ("W10", "THIN")]);
    let c = between(&a, &b);
    // both walls are where they were and of what they were
    let walls: Vec<_> = c.elements.iter().map(|x| &x.notes).collect();
    let thin = vec![Note::Type("W10".into(), "THIN".into())];
    assert_eq!(walls, [&thin, &thin]);
    assert_eq!(c.levels.len(), 1);
    assert_eq!(c.levels[0].was.as_ref().unwrap().0, "L01");
}

#[test]
fn a_moved_axis_and_a_leaf_to_the_other_side() {
    let a = load(&golden("old"));
    let b = edited(
        "axis",
        &[
            ("0 5000 9000", "0 5000 9500"),
            ("at 2500 as inner", "at 2500 into east as inner"),
        ],
    );
    let c = between(&a, &b);
    assert_eq!(c.axes, [("C".to_string(), Some(9000.0), Some(9500.0))]);
    let doors = c.elements.iter().filter(|x| {
        let e = &b.0.elements[x.now.unwrap()];
        e.kind() == Kind::Door && x.notes == [Note::Leaf]
    });
    assert_eq!(doors.count(), 2);
    // the wall on the axis moved; those along it are longer
    let c1 = c.elements.iter().find(|x| {
        let e = &b.0.elements[x.now.unwrap()];
        e.id().as_str() == "L00/wall/C.1-2"
    });
    assert_eq!(c1.unwrap().notes, [Note::Moved([500.0, 0.0, 0.0])]);
}

#[test]
fn a_leaf_hung_on_the_other_side() {
    let hung = |name: &str, side: &str| {
        let to = format!("at 2500 hinge {side} as inner");
        edited(name, &[("at 2500 as inner", to.as_str())])
    };
    let (north, south) = (hung("north", "north"), hung("south", "south"));
    let c = between(&north, &south);
    assert_eq!(c.elements.len(), 2);
    assert!(c.elements.iter().all(|x| x.notes == [Note::Leaf]));
    // one of them is how it hangs when nothing is said
    let old = load(&golden("old"));
    let same = [&north, &south].map(|x| between(&old, x).elements.is_empty());
    assert!(same[0] != same[1]);
}

/// A room called by its corners has another name when it grows, but is the same room; the finish it
/// wears is counted.
#[test]
fn a_room_without_a_name_grows() {
    let of = |w: &str, more: &str| {
        let swaps = [
            ("space office within A/1 .. B/2 as west", w),
            ("override L00..L01", more),
        ];
        edited("grows", &swaps)
    };
    let a = of(
        "space office within A/1 .. B/2",
        "finish office floor carpet\noverride L00..L01",
    );
    let b = of(
        "space office within B/1+(-4500,0) .. B/2",
        "finish office floor oak\noverride L00..L01",
    );
    let c = between(&a, &b);
    let rooms: Vec<&Change> = (c.elements.iter())
        .filter(|x| x.now.is_some_and(|j| b.0.elements[j].kind() == Kind::Space))
        .collect();
    assert!(rooms.iter().all(|x| x.was.is_some()));
    assert!(
        rooms
            .iter()
            .any(|x| x.renamed.is_some() && x.notes.len() == 2)
    );
    assert!(c.elements.iter().all(|x| x.now.is_some()));
    let names: Vec<&str> = c.layers.iter().map(|x| x.0.as_str()).collect();
    assert_eq!(names, ["carpet on floor", "oak on floor"]);
}

fn runs(name: &str, swap: (&str, &str)) -> All {
    let root = env!("CARGO_MANIFEST_DIR");
    let text = std::fs::read_to_string(format!("{root}/../../tests/fixtures/runs/main.bimowl"));
    let text = text.unwrap();
    assert!(text.contains(swap.0));
    let file = std::env::temp_dir().join(format!("bimowl-{name}-{}.bimowl", std::process::id()));
    std::fs::write(&file, text.replace(swap.0, swap.1)).unwrap();
    let all = load(file.to_str().unwrap());
    let _ = std::fs::remove_file(file);
    all
}

/// A pipe that goes through the wall no more, one that goes through it elsewhere, a slab that is a balcony.
#[test]
fn holes_and_balconies_are_told() {
    let same = "building \"Runs\"";
    let a = runs("holes-a", (same, same));
    let told = |b: &All, id: &str| -> Vec<Note> {
        let c = between(&a, b);
        let is = |x: &&Change| x.now.is_some_and(|j| b.0.elements[j].id().as_str() == id);
        c.elements
            .iter()
            .find(is)
            .map_or_else(Vec::new, |x| x.notes.clone())
    };
    let n = a.1.passes.len();
    let round = "duct RO from A/1+(500,2000) to A/1+(6000,2000) to A/1+(6000,5000)";
    let b = runs(
        "holes-b",
        (round, "duct RO from A/1+(500,2000) to A/1+(3000,2000)"),
    );
    assert_eq!(told(&b, "L00/wall/w"), [Note::Holes(n, n - 1)]);
    let moved = "duct RO from A/1+(500,2600) to A/1+(6000,2600) to A/1+(6000,5000)";
    let b = runs("holes-c", (round, moved));
    assert_eq!(told(&b, "L00/wall/w"), [Note::Holes(n, n)]);
    let mut b = runs("holes-d", (same, same));
    let slab = |e: &&mut bimowl_core::model::Element| e.kind() == Kind::Slab;
    let e = b.0.elements.iter_mut().find(slab).unwrap();
    let id = e.id().to_string();
    if let bimowl_core::model::ElementData::Slab(x) = &mut e.data {
        x.balcony = true;
    }
    assert_eq!(told(&b, &id), [Note::Balcony(true)]);
}
