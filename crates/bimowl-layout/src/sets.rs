// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What belongs in a room and where one would first look for a place for it. The habits here are
//! bimowl's own; the checks they have to pass name their sources.

use crate::search::{
    Form, Group, Room, Stand, across, before, beside_line, between, faces, far, item, name,
    off_middle, opposed, opposite, side_of,
};
use crate::{Layout, Line};
use bimowl_core::lang::ast::{PieceItem, PlacePat};
use bimowl_core::model::{Look, Mm};

/// A hall of a home as large as this (m²) has a place to sit.
const BENCH: f64 = 7.0;
/// A wc smaller than this (m²) is a room for one.
const SMALL_WC: f64 = 5.0;

const ALL: [Look; 4] = [Look::North, Look::East, Look::South, Look::West];
/// Steps along a wall (mm).
const STEP: Mm = 200.0;
/// Curtains and pictures hang where the room is at least so high at the wall (mm).
const HUNG: Mm = 2000.0;
/// From the wall to a desk one sits at with one's back to it (mm).
const BEHIND: Mm = 1500.0;
/// The same for one who sits there alone (mm).
const SEAT: Mm = 1200.0;
/// From the wall behind a sofa to that of the screen it looks at, at most.
const SEEN: Mm = 5000.0;

pub fn furnish(r: &mut Room, sets: &[&'static str], with: &[&str], n: u32, out: &mut Layout) {
    let mut groups = Vec::new();
    for set in sets {
        match *set {
            "living" => {
                groups.push(seats(r, n));
                groups.push(lowboard(r));
            }
            "dining" => groups.push(table(r, n, "table", true)),
            "kitchen" => {
                groups.push(kitchen(r));
                if n > 0 && !r.meals {
                    groups.push(table(r, n, "table", true));
                }
            }
            "bedroom" => {
                groups.push(beds(r, n));
                groups.push(wardrobe(r));
            }
            "child" => {
                r.declare("BED-90", "bed", [900.0, 2000.0, 800.0]);
                groups.extend((1..=n).map(|k| child_bed(r, k, n)));
                groups.push(wardrobe(r));
                groups.push(desk(r, 1, 1));
            }
            "study" => {
                // said of a home, the number is who lives there, and a study is for one of them or two
                let n = if r.home && n > 2 { 1 } else { n };
                groups.extend((1..=n).map(|k| desk(r, k, n)));
                groups.extend((1..=2).map(|k| shelf(r, k, 2)));
            }
            "bath" => {
                groups.push(tub(r, with.contains(&"shower")));
                groups.push(toilet(r, 1, 1));
                groups.push(basin(r, 1, 1));
            }
            "wc" => {
                // a small one is for one at a time, and so is that of a home, however many live there
                let n = if r.home || r.area < SMALL_WC { 1 } else { n };
                let basins = n.div_ceil(2);
                groups.extend((1..=n).map(|k| toilet(r, k, n)));
                groups.extend((1..=basins).map(|k| basin(r, k, basins)));
            }
            "meeting" => {
                groups.push(table(r, n, "table", false));
                groups.push(lowboard(r));
            }
            "waiting" => groups.push(seats(r, n)),
            "reception" => {
                groups.push(counter(r));
                groups.push(seats(r, n));
            }
            "office" => desks(r, n, out),
            "private" => {
                groups.push(own_desk(r));
                groups.extend((1..=2).map(|k| shelf(r, k, 2)));
            }
            "cafe" => {
                groups.push(kitchen(r));
                groups.push(tables(r, n));
            }
            "hall" => {
                r.declare("COATS", "open-wardrobe", [900.0, 400.0, 2100.0]);
                r.declare("SHOES", "lowboard", [900.0, 350.0, 850.0]);
                groups.push(cupboard(r, "COATS", "coats", 2.0));
                groups.push(cupboard(r, "SHOES", "shoes", 1.5));
                groups.push(mirror(r, "mirror"));
                if r.area >= BENCH {
                    r.declare("SEAT", "bench", [1000.0, 400.0, 450.0]);
                    groups.push(cupboard(r, "SEAT", "bench", 0.5));
                }
            }
            "landing" => {
                r.declare("CONSOLE", "lowboard", [1000.0, 350.0, 800.0]);
                groups.push(cupboard(r, "CONSOLE", "console", 1.5));
                groups.push(mirror(r, "mirror"));
            }
            "utility" => {
                r.declare("CUPBOARD", "wardrobe", [800.0, 600.0, 2100.0]);
                groups.push(cupboard(r, "washer", "washer", 3.0));
                groups.push(cupboard(r, "washer", "dryer", 2.0));
                groups.push(cupboard(r, "CUPBOARD", "cupboard", 1.0));
            }
            "store" => groups.extend((1..=n).map(|k| shelf(r, k, n))),
            "dressing" => {
                r.declare("GLASS", "mirror", [600.0, 30.0, 1700.0]);
                groups.extend((1..=n).map(|k| rail(r, k, n)));
                groups.push(mirror(r, "GLASS"));
            }
            _ => {}
        }
    }
    // what was asked for besides, each by a wall
    for w in with {
        let there = groups.iter().any(|g| {
            let mut all = g.forms.iter().flat_map(|f| f.places.first()).flatten();
            all.any(|x| x.piece.text == *w || x.name.as_ref().is_some_and(|n| n.text == *w))
        });
        if !there {
            groups.push(more(r, w));
        }
    }
    // two sets with the same thing in it, such as seats of a reception and of a waiting room,
    // share it: a name is there once in a room
    let names = |l: &Line| -> Vec<String> {
        let each = l.iter().map(|x| x.name.as_ref().unwrap_or(&x.piece));
        each.map(|n| n.text.clone()).collect()
    };
    let mut taken: Vec<String> = out.lines.iter().flat_map(names).collect();
    groups.retain(|g| {
        let first = g.forms.iter().flat_map(|f| &f.places).next();
        let new = first.map(names).unwrap_or_default();
        let ok = !new.iter().any(|n| taken.contains(n));
        if ok {
            taken.extend(new);
        }
        ok
    });
    let (lines, left) = r.solve(&out.lines, &groups);
    out.lines = lines;
    out.left.extend(left);
}

/// What makes a furnished room look lived in: a panel behind the sofa, curtains, lamps, a plant, a
/// picture. Each is there only if the checks have nothing against it; none is missed.
pub fn dress(r: &mut Room, sets: &[&'static str], lines: &mut Vec<Line>) {
    let has = |all: &[&str]| sets.iter().any(|s| all.contains(s));
    let there = |lines: &[Line], n: &str| {
        let mut all = lines.iter().flatten();
        all.any(|x| x.name.as_ref().unwrap_or(&x.piece).text == n)
    };
    let on = |lines: &[Line], n: &str| {
        let mut all = lines.iter().flatten();
        let x = all.find(|x| x.name.as_ref().unwrap_or(&x.piece).text == n)?;
        match x.place {
            PlacePat::On(s, _) | PlacePat::Along(s) => Some(s),
            _ => None,
        }
    };
    let beside = |piece: &str, of: &str, side: Look| {
        let ends = match side {
            Look::North | Look::South => [Look::West, Look::East],
            _ => [Look::South, Look::North],
        };
        ends.map(|e| item(piece, PlacePat::Beside(name(of), Some(e))))
    };
    let mut tries: Vec<Vec<PieceItem>> = Vec::new();
    let sofa = on(lines, "sofa").filter(|_| has(&["living", "waiting", "reception"]));
    if let Some(s) = sofa {
        tries.push(vec![item("panel", PlacePat::Along(s))]);
    }
    if has(&["living", "dining", "bedroom", "child", "study", "private"]) {
        // it would run on under the slope, where nobody hangs one
        let high = |s: &Look| r.low(*s).is_none_or(|z| z >= HUNG);
        for s in (ALL.into_iter()).filter(|s| r.has_window(*s) && high(s)) {
            tries.push(vec![item("curtain", PlacePat::Along(s))]);
        }
    }
    if let Some(s) = sofa {
        tries.push(beside("floor-lamp", "sofa", s).to_vec());
        tries.push(beside("plant", "sofa", s).to_vec());
    }
    if there(lines, "table") && has(&["dining", "kitchen"]) {
        tries.push(vec![item("pendant", PlacePat::Over(name("table")))]);
    }
    if has(&["cafe"]) {
        tries.push(vec![item("pendant", PlacePat::Over(name("table")))]);
    }
    if has(&[
        "living",
        "meeting",
        "office",
        "private",
        "reception",
        "landing",
        "cafe",
    ]) {
        // in a corner, else beside the column that stands there
        let corner = |s: Look, k: usize| {
            let all = r.along("plant", s, 100.0, 2.0 * STEP).into_iter();
            all.skip(1 + 2 * k).take(2)
        };
        let corner = &corner;
        let all = (0..2).flat_map(|k| ALL.into_iter().flat_map(move |s| corner(s, k)));
        tries.push(all.map(|p| item("plant", p)).collect());
    }
    if has(&[
        "living", "bedroom", "meeting", "study", "private", "waiting", "landing",
    ]) {
        // over the lowboard or the bed, else on a wall with nothing on it
        let low = ["lowboard", "bed", "desk"].into_iter();
        let mut sides: Vec<Look> = low.filter_map(|n| on(lines, n)).collect();
        sides.extend(ALL.into_iter().filter(|s| Some(*s) != sofa));
        let high = |s: &Look| r.low(*s).is_none_or(|z| z >= HUNG);
        let art = (sides.into_iter()).filter(|s| !r.has_window(*s) && high(s));
        tries.push(art.map(|s| item("art", PlacePat::On(s, None))).collect());
    }
    let mut new: Line = Vec::new();
    for places in tries {
        for x in places {
            let word = x.piece.text.as_str();
            if word != "curtain" && new.iter().any(|o| o.piece.text == word) {
                break;
            }
            let mut line = new.clone();
            line.push(x);
            let mut all: Vec<&Line> = lines.iter().collect();
            all.push(&line);
            if r.airy(&all) && r.sound(&all) {
                new = line;
                break;
            }
        }
    }
    // the second curtain of a room needs a name of its own
    let mut k = 0;
    for x in new.iter_mut().filter(|x| x.piece.text == "curtain") {
        k += 1;
        if k > 1 {
            x.name = Some(name(&format!("curtain-{k}")));
        }
    }
    if !new.is_empty() {
        lines.push(new);
    }
}

fn gap(mut x: PieceItem, d: Mm) -> PieceItem {
    x.gap = Some(d);
    x
}

fn times(mut x: PieceItem, n: u32) -> PieceItem {
    x.count = (n > 1).then_some(n);
    x
}

fn named(mut x: PieceItem, n: &str) -> PieceItem {
    if x.piece.text != n {
        x.name = Some(name(n));
    }
    x
}

/// `desk`, or `desk-2` if there are several.
fn nth(base: &str, k: u32, n: u32) -> String {
    match n {
        1 => base.to_string(),
        _ => format!("{base}-{k}"),
    }
}

/// A piece by every wall, each place a line of its own.
fn by_walls(r: &Room, piece: &str, called: &str, first: Mm) -> Vec<Line> {
    let each = ALL.into_iter().flat_map(|s| r.along(piece, s, first, STEP));
    each.map(|p| vec![named(item(piece, p), called)]).collect()
}

fn one(places: Vec<Line>, judge: fn(&Room, &[Stand], &[Stand]) -> Option<f64>) -> Vec<Form> {
    vec![Form {
        less: None,
        places,
        judge,
    }]
}

fn door(r: &Room, s: &Stand) -> f64 {
    f64::from(u8::from(r.has_door(side_of(&s.0))))
}

/// Nothing speaks for a place that is neither in the middle of a wall nor in a corner.
fn neat(r: &Room, s: &Stand) -> (f64, f64) {
    let off = off_middle(r, &s.0);
    let corner = (r.length(side_of(&s.0)) - s.0.width) / 2.0 - off;
    (off / 1000.0, corner / 1000.0)
}

/// A sofa with its table, and seats to face it.
fn seats(r: &mut Room, n: u32) -> Group {
    r.declare("SOFA2", "sofa", [1600.0, 900.0, 800.0]);
    let judge = |r: &Room, there: &[Stand], new: &[Stand]| {
        let s = &new[0];
        let open = r.across(side_of(&s.0)) / 1000.0;
        // away from the door, with room before it
        // and a wall across that is not too far to look at
        let away = (open - 1.2 * SEEN / 1000.0).max(0.0);
        // who waits is seen from the counter, and not in the way to it
        let counter = there
            .iter()
            .find(|x| x.1.shape == "desk" && x.1.height > 1000.0);
        let hidden = counter.map_or(0.0, |c| {
            let unseen = across(&c.0, s.0.at(0.0, s.0.depth / 2.0)) < 0.2;
            let blocked = (r.entrances().into_iter())
                .any(|q| new.iter().any(|x| !x.1.flat() && between(&c.0, q, &x.0)));
            f64::from(u8::from(unseen)) * 4.0 + f64::from(u8::from(blocked)) * 4.0
        });
        Some(2.0 * door(r, s) + neat(r, s).0 + (4.0 - open).max(0.0) + away + hidden)
    };
    let before = |p: &str, of: &str| item(p, PlacePat::Before(name(of)));
    let arms = || {
        times(
            item("armchair", PlacePat::Beside(name("coffee-table"), None)),
            2,
        )
    };
    let arm = |s: Look| item("armchair", PlacePat::Beside(name("coffee-table"), Some(s)));
    let second = || named(before("sofa", "coffee-table"), "sofa-2");
    let mut forms = Vec::new();
    let all = [
        (8, "sofa"),
        (6, "sofa"),
        (5, "sofa"),
        (4, "sofa"),
        (3, "sofa"),
        (2, "SOFA2"),
    ];
    // from the smallest that is enough down
    let first = all.iter().rposition(|x| x.0 >= n).unwrap_or(0);
    for (k, sofa) in &all[first..] {
        for rug in [true, false] {
            let mut places = Vec::new();
            for s in ALL {
                for p in r.along(sofa, s, 0.0, STEP) {
                    let mut line = vec![named(item(sofa, p), "sofa")];
                    if rug {
                        line.push(gap(before("rug", "sofa"), 100.0));
                    }
                    line.push(before("coffee-table", "sofa"));
                    match k {
                        8 => line.extend([second(), arms()]),
                        6 => line.push(second()),
                        5 => line.push(arms()),
                        4 => {
                            let sides = match s {
                                Look::North | Look::South => [Look::West, Look::East],
                                _ => [Look::South, Look::North],
                            };
                            for side in sides {
                                let mut l = line.clone();
                                l.push(arm(side));
                                places.push(l);
                            }
                            continue;
                        }
                        _ => {}
                    }
                    places.push(line);
                }
            }
            let mut less = Vec::new();
            if *k < n {
                less.push(format!("seats for {k} of {n}"));
            }
            if !rug {
                less.push("no rug".to_string());
            }
            forms.push(Form {
                less: (!less.is_empty()).then(|| less.join(", ")),
                places,
                judge,
            });
        }
    }
    Group {
        weight: 3.0,
        forms,
        what: "sofa and coffee-table left out".into(),
    }
}

/// Across from the sofa or before a wall one looks at.
fn lowboard(r: &Room) -> Group {
    let judge = |r: &Room, old: &[Stand], new: &[Stand]| {
        let s = &new[0];
        let sofa = old.iter().find(|o| o.1.shape == "sofa");
        let Some(sofa) = sofa else {
            return Some(2.0 * door(r, s) + neat(r, s).0);
        };
        // nobody looks across a hall
        let away = (far(sofa.0.back, s.0.back) - SEEN).max(0.0) / 1000.0;
        let line = beside_line(&sofa.0, &s.0) / 300.0 + away;
        if faces(&sofa.0, &s.0) {
            return Some(line);
        }
        // in a long room on the wall beside, a little before the sofa
        let ahead = before(&sofa.0, s.0.back);
        let near = beside_line(&sofa.0, &s.0) < 3500.0 && !faces(&sofa.0, &opposed(&s.0));
        let beside = near && (2000.0..SEEN - 1000.0).contains(&ahead);
        beside.then_some(2.5 + (ahead - 2500.0).abs() / 1000.0)
    };
    let mut places = Vec::new();
    for s in ALL {
        let each = r.along("lowboard", s, 0.0, STEP / 2.0).into_iter();
        places.extend(each.map(|p| vec![item("lowboard", p)]));
    }
    Group {
        weight: 1.5,
        forms: one(places, judge),
        what: "lowboard left out".into(),
    }
}

/// A table with its chairs, in the middle of the free floor.
fn table(r: &mut Room, n: u32, called: &str, dining: bool) -> Group {
    // seats, width and depth: 600 a seat, and more for a long one
    let sizes = [
        (2, "TABLE-2", [900.0, 700.0]),
        (6, "table", [0.0; 2]),
        (8, "TABLE-8", [2100.0, 1000.0]),
        (10, "TABLE-10", [2700.0, 1100.0]),
        (12, "TABLE-12", [3300.0, 1200.0]),
        (14, "TABLE-14", [3900.0, 1200.0]),
        (16, "TABLE-16", [4500.0, 1300.0]),
    ];
    for (_, t, [w, d]) in sizes.iter().filter(|s| s.1 != "table") {
        r.declare(t, "table", [*w, *d, 750.0]);
    }
    let judge = |r: &Room, _: &[Stand], new: &[Stand]| {
        let t = &new[0].0;
        Some(far(t.at(0.0, t.depth / 2.0), r.middle()) / 500.0)
    };
    let mut forms = Vec::new();
    let less = |k: u32| (k < n).then(|| format!("table for {k} of {n}"));
    let long = r.across(Look::East) >= r.across(Look::North);
    // its long side along the long side of the room
    let looks = match long {
        true => [Look::South, Look::East],
        false => [Look::East, Look::South],
    };
    let mut k = n.min(16);
    while k > 0 {
        let size = sizes.iter().find(|s| s.0 >= k).map_or("table", |s| s.1);
        let round = || times(item("chair", PlacePat::Around(name(called))), k);
        let mut places: Vec<Line> = Vec::new();
        for l in looks {
            places.push(vec![
                named(item(size, PlacePat::Centre(l)), called),
                round(),
            ]);
        }
        for l in looks {
            let depth = r.size(size)[1];
            let deep = r.across(l) - depth;
            let mut g = 800.0;
            while g <= deep - 800.0 {
                for p in r.along(size, opposite(l), 300.0, 2.0 * STEP) {
                    places.push(vec![named(gap(item(size, p), g), called), round()]);
                }
                g += 300.0;
            }
        }
        forms.push(Form {
            less: less(k),
            places,
            judge,
        });
        if k <= 2 {
            break;
        }
        k = if k % 2 == 1 { k - 1 } else { k - 2 };
    }
    // two at a table by the wall
    let mut places = Vec::new();
    for s in ALL {
        for p in r.along("TABLE-2", s, 0.0, STEP) {
            let two = times(item("chair", PlacePat::Beside(name(called), None)), 2);
            places.push(vec![named(item("TABLE-2", p), called), two]);
        }
    }
    forms.push(Form {
        less: less(2),
        places,
        judge: |r, _, new| Some(2.0 * door(r, &new[0]) + neat(r, &new[0]).0),
    });
    Group {
        weight: if dining { 2.0 } else { 3.0 },
        forms,
        what: "table left out".into(),
    }
}

/// A run along a wall without a door.
fn kitchen(r: &Room) -> Group {
    let mut places = Vec::new();
    for s in ALL {
        if (1800.0..=4800.0).contains(&r.length(s)) {
            places.push(vec![item("kitchen", PlacePat::Along(s))]);
        }
        places.extend(
            r.along("kitchen", s, 0.0, STEP)
                .into_iter()
                .map(|p| vec![item("kitchen", p)]),
        );
    }
    Group {
        weight: 3.0,
        forms: one(places, |r, _, new| {
            let whole = new[0].0.width / r.length(side_of(&new[0].0));
            Some(2.0 * door(r, &new[0]) + 2.0 * (1.0 - whole) + neat(r, &new[0]).1)
        }),
        what: "kitchen left out".into(),
    }
}

/// One sees the door from a bed, and it stands clear on both sides.
fn beds(r: &mut Room, n: u32) -> Group {
    r.declare("BED-90", "bed", [900.0, 2000.0, 800.0]);
    let bed = if n == 1 { "BED-90" } else { "bed" };
    let judge =
        |r: &Room, _: &[Stand], new: &[Stand]| Some(2.0 * door(r, &new[0]) + neat(r, &new[0]).0);
    let mut forms = Vec::new();
    let night = |p: Option<Look>| item("nightstand", PlacePat::Beside(name("bed"), p));
    let mut form = |bed: &str, less: Option<String>, tables: u32| {
        let mut places = Vec::new();
        for s in ALL {
            for p in r.along(bed, s, 0.0, STEP) {
                let line = vec![named(item(bed, p), "bed")];
                let with = |x: PieceItem| [line.clone(), vec![x]].concat();
                match tables {
                    2 => places.push(with(times(night(None), 2))),
                    1 => {
                        let sides = match s {
                            Look::North | Look::South => [Look::West, Look::East],
                            _ => [Look::South, Look::North],
                        };
                        places.extend(sides.map(|s| with(night(Some(s)))));
                    }
                    _ => places.push(line),
                }
            }
        }
        forms.push(Form {
            less,
            places,
            judge,
        });
    };
    if n > 1 {
        form(bed, None, 2);
        form(bed, Some("1 of 2 nightstands".into()), 1);
        form(bed, Some("no nightstands".into()), 0);
        form("BED-90", Some("a single bed for a double one".into()), 1);
    } else {
        form(bed, None, 1);
        form(bed, Some("no nightstand".into()), 0);
    }
    Group {
        weight: 3.0,
        forms,
        what: "bed left out".into(),
    }
}

fn child_bed(r: &Room, k: u32, n: u32) -> Group {
    let called = nth("bed", k, n);
    Group {
        weight: 3.0,
        // in a corner there is more floor to play on
        forms: one(by_walls(r, "BED-90", &called, 0.0), |r, _, new| {
            Some(2.0 * door(r, &new[0]) + 2.0 * neat(r, &new[0]).1)
        }),
        what: format!("bed {k} of {n} left out"),
    }
}

fn wardrobe(r: &Room) -> Group {
    let mut places = Vec::new();
    for s in ALL {
        if (1200.0..=4500.0).contains(&r.length(s)) {
            places.push(vec![item("wardrobe", PlacePat::Along(s))]);
        }
    }
    places.extend(by_walls(r, "wardrobe", "wardrobe", 0.0));
    Group {
        weight: 2.0,
        forms: one(places, |r, _, new| {
            let whole = new[0].0.width / r.length(side_of(&new[0].0));
            Some((1.0 - whole) + 2.0 * neat(r, &new[0]).1)
        }),
        what: "wardrobe left out".into(),
    }
}

fn desk(r: &Room, k: u32, n: u32) -> Group {
    let (called, chair) = (nth("desk", k, n), nth("desk-chair", k, n));
    let mut places = by_walls(r, "desk", &called, 0.0);
    for l in &mut places {
        l.push(named(
            item("chair", PlacePat::Before(name(&called))),
            &chair,
        ));
    }
    Group {
        weight: 2.0,
        // light on the desk, best from the side
        forms: one(places, |r, _, new| {
            let s = &new[0];
            let light = if r.window(s).0 { 0.5 } else { 1.0 };
            Some(light + door(r, s) + neat(r, s).0.min(neat(r, s).1))
        }),
        what: format!("desk {k} of {n} left out"),
    }
}

fn shelf(r: &Room, k: u32, n: u32) -> Group {
    Group {
        weight: 0.5,
        forms: one(
            by_walls(r, "shelf", &nth("shelf", k, n), 0.0),
            |r, old, new| {
                // side by side with the first
                let mut same = old.iter().filter(|o| o.1.shape == "shelf");
                let next = same
                    .next()
                    .map_or(0.0, |o| far(o.0.back, new[0].0.back) / 1000.0);
                Some(next + neat(r, &new[0]).1)
            },
        ),
        what: match n {
            1 => "shelf left out".into(),
            _ => format!("shelf {k} of {n} left out"),
        },
    }
}

/// What holds the things of a room one goes through: by a wall, in line with what stands, away from the door.
fn cupboard(r: &Room, piece: &str, called: &str, weight: f64) -> Group {
    let judge = |r: &Room, old: &[Stand], new: &[Stand]| {
        let s = &new[0];
        if !r.passes(s) {
            return None;
        }
        // side by side, all on one wall
        let other = old
            .iter()
            .filter(|o| !o.1.flat())
            .map(|o| far(o.0.back, s.0.back) / 1000.0);
        let next = other.reduce(f64::min).unwrap_or(0.0);
        Some(door(r, s) + next + neat(r, s).1)
    };
    Group {
        weight,
        forms: one(by_walls(r, piece, called, 0.0), judge),
        what: format!("{called} left out"),
    }
}

/// A mirror over what is low, else on a free wall.
fn mirror(r: &Room, piece: &str) -> Group {
    let judge = |r: &Room, old: &[Stand], new: &[Stand]| {
        let s = &new[0];
        let low = old.iter().find(|o| o.1.shape == "lowboard");
        let over = low.map_or(neat(r, s).0, |o| far(o.0.back, s.0.back) / 300.0);
        Some(over)
    };
    Group {
        weight: 0.5,
        forms: one(by_walls(r, piece, "mirror", 0.0), judge),
        what: "mirror left out".into(),
    }
}

/// Rails and shelves for clothes, on as much of a wall as there is.
fn rail(r: &Room, k: u32, n: u32) -> Group {
    let called = nth("rail", k, n);
    let mut places = Vec::new();
    for s in ALL {
        if (1200.0..=4500.0).contains(&r.length(s)) {
            places.push(vec![named(
                item("open-wardrobe", PlacePat::Along(s)),
                &called,
            )]);
        }
    }
    places.extend(by_walls(r, "open-wardrobe", &called, 0.0));
    Group {
        weight: 2.0,
        forms: one(places, |r, _, new| {
            let whole = new[0].0.width / r.length(side_of(&new[0].0));
            Some((1.0 - whole) + 2.0 * neat(r, &new[0]).1)
        }),
        what: match n {
            1 => "rail left out".into(),
            _ => format!("rail {k} of {n} left out"),
        },
    }
}

/// Something asked for by name: by a wall, away from the door, by the pipes if it needs them.
fn more(r: &Room, piece: &str) -> Group {
    Group {
        weight: 2.0,
        forms: one(by_walls(r, piece, piece, 0.0), |r, old, new| {
            let s = &new[0];
            let pipes = if s.1.sanitary() { wet(old, s) } else { 0.0 };
            // the board of a home is best by the way in
            let door = match s.1.shape == "fuseboard" {
                true => 0.0,
                false => door(r, s),
            };
            Some(door + neat(r, s).1 + pipes)
        }),
        what: format!("{piece} left out"),
    }
}

/// A bath in a corner, or a shower.
fn tub(r: &Room, shower: bool) -> Group {
    let judge =
        |r: &Room, _: &[Stand], new: &[Stand]| Some(door(r, &new[0]) + 3.0 * neat(r, &new[0]).1);
    let form = |piece: &str, less: Option<&str>| Form {
        less: less.map(str::to_string),
        places: by_walls(r, piece, piece, 0.0),
        judge,
    };
    Group {
        weight: 3.0,
        forms: match shower {
            true => vec![form("shower", None)],
            false => vec![
                form("bath", None),
                form("shower", Some("a shower for a bath")),
            ],
        },
        what: if shower { "shower" } else { "bath" }.to_string() + " left out",
    }
}

/// Pipes stay short: by the wall of what stands already, and near it.
fn wet(old: &[Stand], new: &Stand) -> f64 {
    let sanitary = old.iter().filter(|o| o.1.sanitary());
    let near = sanitary.map(|o| {
        let same = side_of(&o.0) == side_of(&new.0);
        far(o.0.back, new.0.back) / 1000.0 + if same { 0.0 } else { 1.0 }
    });
    near.reduce(f64::min).unwrap_or(0.0)
}

fn toilet(r: &Room, k: u32, n: u32) -> Group {
    Group {
        weight: 3.0,
        forms: one(
            by_walls(r, "toilet", &nth("toilet", k, n), 200.0),
            |r, old, new| Some(wet(old, &new[0]) + 2.0 * door(r, &new[0])),
        ),
        what: format!("toilet {k} of {n} left out"),
    }
}

fn basin(r: &mut Room, k: u32, n: u32) -> Group {
    r.declare("HAND", "basin", [450.0, 350.0, 850.0]);
    let form = |piece: &str, less: Option<&str>| Form {
        less: less.map(str::to_string),
        places: by_walls(r, piece, &nth("basin", k, n), 100.0),
        judge: |_, old, new| Some(wet(old, &new[0])),
    };
    Group {
        weight: 3.0,
        forms: vec![
            form("basin", None),
            form("HAND", Some("a basin of 450 for one of 600")),
        ],
        what: format!("basin {k} of {n} left out"),
    }
}

/// Whoever sits at it has the wall behind and sees who comes in.
fn counter(r: &mut Room) -> Group {
    r.declare("COUNTER", "desk", [1800.0, 800.0, 1100.0]);
    let mut places = Vec::new();
    for s in ALL {
        // its front, where one sits, is to the wall across
        let g = r.across(s) - r.size("COUNTER")[1] - BEHIND;
        if g < 1200.0 {
            continue;
        }
        let g = (g / 100.0).floor() * 100.0;
        for p in r.along("COUNTER", s, 0.0, STEP) {
            places.push(vec![
                named(gap(item("COUNTER", p), g), "counter"),
                named(
                    item("chair", PlacePat::Before(name("counter"))),
                    "counter-chair",
                ),
            ]);
        }
    }
    Group {
        weight: 3.0,
        forms: one(places, |r, _, new| {
            let behind = opposite(side_of(&new[0].0));
            let at_back = f64::from(u8::from(r.has_door(behind)));
            // who sits at it has the door before the eyes, not at the side
            let seen = r.entrances().into_iter().map(|q| across(&new[0].0, q));
            let side = 1.0 - seen.fold(-1.0, f64::max);
            Some(3.0 * at_back + 6.0 * side + neat(r, &new[0]).0)
        }),
        what: "counter left out".into(),
    }
}

/// The desk of one who receives others: the wall behind, the door in sight, two visitors across. In a small
/// room a desk by a wall.
fn own_desk(r: &mut Room) -> Group {
    r.declare("DESK-18", "desk", [1800.0, 800.0, 740.0]);
    let mut places = Vec::new();
    for s in ALL {
        // as with a counter: who sits at it looks to the wall `s`
        let g = ((r.across(s) - r.size("DESK-18")[1] - SEAT) / 100.0).floor() * 100.0;
        if g < 1300.0 {
            continue;
        }
        for p in r.along("DESK-18", s, 0.0, STEP) {
            let at = |p: PlacePat, n: u32, called: &str| named(times(item("chair", p), n), called);
            places.push(vec![
                named(gap(item("DESK-18", p), g), "desk"),
                at(PlacePat::Before(name("desk")), 1, "desk-chair"),
                at(PlacePat::Across(name("desk")), 2, "visitor"),
            ]);
        }
    }
    let mut forms = one(places, |r, _, new| {
        let behind = opposite(side_of(&new[0].0));
        let at_back = f64::from(u8::from(r.has_door(behind)));
        Some(3.0 * at_back + neat(r, &new[0]).0)
    });
    let small = desk(r, 1, 1).forms.into_iter();
    forms.extend(small.map(|f| Form {
        less: Some("no place for visitors".into()),
        ..f
    }));
    Group {
        weight: 3.0,
        forms,
        what: "desk left out".into(),
    }
}

/// Tables for four, spread over what the counter leaves of the floor.
fn tables(r: &mut Room, n: u32) -> Group {
    // round a square one four take more of the floor than at the long sides of another
    r.declare("TABLE-4", "table", [800.0, 800.0, 750.0]);
    r.declare("TABLE-4L", "table", [1200.0, 750.0, 750.0]);
    let all = n.div_ceil(4).max(1);
    let form = |k: u32| Form {
        less: (k < all).then(|| format!("tables for {} of {n}", 4 * k)),
        places: ["TABLE-4", "TABLE-4L"]
            .map(|t| {
                let all = times(item(t, PlacePat::Spread(1, None)), k);
                let four = times(item("chair", PlacePat::Around(name("table"))), 4);
                vec![named(all, "table"), four]
            })
            .to_vec(),
        judge: |_, _, _| Some(0.0),
    };
    Group {
        weight: 3.0,
        forms: (1..=all).rev().map(form).collect(),
        what: "tables left out".into(),
    }
}

/// So many desks at least stand in islands.
const ISLANDS: u32 = 6;

/// Desks back to back in the middle of an open office, all in one line of the model; `false`: no place.
fn islands(r: &mut Room, n: u32, out: &mut Layout) -> bool {
    if n < ISLANDS {
        return false;
    }
    for k in [6, 8, 4, 2].into_iter().filter(|k| *k <= n) {
        let line = vec![
            times(item("desk", PlacePat::Spread(k, None)), n),
            item("chair", PlacePat::Before(name("desk"))),
        ];
        if r.loose(&line, &[]).is_some() && r.sound(&[&line]) {
            out.lines.push(line);
            return true;
        }
    }
    false
}

/// Desks for an open office: rows by the walls, windows and long ones first, then double rows
/// between.
fn desks(r: &mut Room, n: u32, out: &mut Layout) {
    if islands(r, n, out) {
        return;
    }
    let [w, depth] = r.size("desk");
    let mut lines: Vec<Line> = Vec::new();
    let mut stand: Vec<Stand> = Vec::new();
    let mut k = 0;
    // `k` counts what stands; a place is one desk, or two back to back
    let mut put = |r: &mut Room, places: &[(PlacePat, Mm)], k: &mut u32| {
        let mut line = Vec::new();
        for (i, (p, g)) in places.iter().enumerate() {
            let at = *k + 1 + i as u32;
            let d = format!("desk-{at}");
            let mut x = named(item("desk", p.clone()), &d);
            x.gap = (*g > 0.0).then_some(*g);
            line.push(x);
            let c = item("chair", PlacePat::Before(name(&d)));
            line.push(named(c, &format!("chair-{at}")));
        }
        let Some(new) = r.loose(&line, &stand) else {
            return false;
        };
        let mut all: Vec<&Line> = lines.iter().collect();
        all.push(&line);
        if !r.sound(&all) {
            return false;
        }
        stand.extend(new);
        lines.push(line);
        *k += places.len() as u32;
        true
    };
    let mut sides = ALL.to_vec();
    sides.sort_by(|a, b| r.length(*b).total_cmp(&r.length(*a)));
    let long = [sides[0], opposite(sides[0]), sides[2], sides[3]];
    sides.sort_by_key(|s| std::cmp::Reverse(r.has_window(*s)));
    for s in &sides {
        let mut d = 0.0;
        while k < n && d + w <= r.length(*s) {
            let ok = put(r, &[(Room::row(*s, d), 0.0)], &mut k);
            d += if ok { w } else { 100.0 };
        }
    }
    for s in long {
        let deep = r.across(s);
        let mut g = BEHIND + depth;
        while k < n && g + 2.0 * depth + BEHIND <= deep {
            let mut d = 900.0;
            let mut any = false;
            while k < n && d + w <= r.length(s) {
                let back = deep - g;
                let two = [
                    (Room::row(s, d), g),
                    (Room::row(opposite(s), d), (back / 10.0).floor() * 10.0),
                ];
                let ok = put(r, &two[..(n - k).min(2) as usize], &mut k);
                any |= ok;
                d += if ok { w } else { 100.0 };
            }
            g += if any { 2.0 * (BEHIND + depth) } else { 100.0 };
        }
    }
    if k < n {
        out.left.push(format!("{} of {n} desks left out", n - k));
    }
    // four desks to a line, not one endless line
    let all: Vec<PieceItem> = lines.concat();
    out.lines.extend(all.chunks(8).map(<[PieceItem]>::to_vec));
}
