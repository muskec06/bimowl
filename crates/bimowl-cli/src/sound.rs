// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `sound`: how much quieter it is from room to room, and what lets most through.

use crate::load;
use bimowl_core::model::Project;
use bimowl_fire::Why;
use bimowl_sides::{Names, Side, Tie};
use bimowl_sound::{Pair, Step};
use std::process::ExitCode;

const LINES: usize = 12;

pub fn run(path: &str, all: bool, json: bool, to: Option<&str>) -> ExitCode {
    let mut loaded = load::model(path);
    let Some(p) = &loaded.project.take() else {
        return loaded.fail();
    };
    let g = loaded.geometry(p);
    let t = bimowl_qto::takeoff(p, &g);
    let (pairs, steps) = bimowl_sound::rooms(p, &g, &t);
    let id = |i: usize| p.elements[i].id().to_string();
    let names = Names::of(p, &g, &bimowl_homes::homes(p, &g));
    if let Some(to) = to {
        if let Err(e) = std::fs::write(to, csv(p, &names, &pairs, &steps)) {
            eprintln!("bimowl sound: cannot write {to}: {e}");
            return ExitCode::from(2);
        }
        println!(
            "{to}: {} pairs of rooms, {} floors",
            pairs.len(),
            steps.len()
        );
        return ExitCode::SUCCESS;
    }
    if json {
        let db = |v: Option<f64>| v.map_or("null".into(), |v| format!("{v:.1}"));
        let one = |x: &Pair| {
            let part = |q: &bimowl_sound::Part| {
                format!(
                    "{{\"id\":\"{}\",\"type\":\"{}\",\"area\":{:.3},\"Rw\":{}}}",
                    id(q.element),
                    q.type_name,
                    q.area,
                    q.sound.as_ref().map_or("null".into(), |s| s.rw.to_string())
                )
            };
            let left: Vec<String> = x.left.iter().map(|t| format!("\"{t}\"")).collect();
            let parts: Vec<String> = x.parts.iter().map(part).collect();
            format!(
                "{{\"from\":\"{}\",\"to\":\"{}\",\"open\":{},\"area\":{:.3},\"volume\":{:.3},\"DnTw\":{},\"DnTw_with_C\":{},\"through_alone\":{},\"goes_round\":{},\"not_reckoned\":[{}],\"parts\":[{}]}}",
                id(x.rooms[0]),
                id(x.rooms[1]),
                x.open.is_some(),
                x.area(),
                x.volume,
                db(x.dnt(None)),
                db(x.dnt(Some("C"))),
                db(x.direct(None)),
                x.by_round().map_or("null".into(), |v| format!("{v:.3}")),
                left.join(","),
                parts.join(",")
            )
        };
        let rows: Vec<String> = pairs.iter().map(one).collect();
        let one = |x: &Step| {
            format!(
                "{{\"above\":\"{}\",\"below\":\"{}\",\"slab\":\"{}\",\"type\":\"{}\",\"Lnw\":{},\"dLw\":{},\"by_walls\":{},\"volume\":{:.3},\"LnTw\":{}}}",
                id(x.rooms[0]),
                id(x.rooms[1]),
                id(x.element),
                x.type_name,
                x.lnw.map_or("null".into(), |v| v.to_string()),
                x.takes.as_ref().map_or("null".into(), |v| v.0.to_string()),
                db(x.walls),
                x.volume,
                db(x.level())
            )
        };
        let steps: Vec<String> = steps.iter().map(one).collect();
        println!(
            "{{\"pairs\":[{}],\"steps\":[{}]}}",
            rows.join(","),
            steps.join(",")
        );
        return ExitCode::SUCCESS;
    }
    let tie = |x: &Pair| names.tie(x.rooms.map(Side::Room));
    let homes = pairs.iter().any(|x| tie(x) != Tie::One);
    let (told, within): (Vec<&Pair>, Vec<&Pair>) =
        (pairs.iter()).partition(|x| all || !homes || tie(x) != Tie::One);
    println!(
        "{}: {} pairs of rooms{}, DnT,w as a first estimate, through what lies between and round it",
        p.name,
        told.len(),
        if homes && !all {
            " of two homes, or of a home and others"
        } else {
            ""
        }
    );
    let lines = alike(p, &names, &told);
    if lines.is_empty() && !told.is_empty() {
        println!("none can be told: `type wall W20 … sound Rw 52 C -2 by \"its test\"`");
    }
    for line in lines.iter().take(if all { usize::MAX } else { LINES }) {
        println!("{line}");
    }
    if lines.len() > LINES && !all {
        println!("… {} more lines, --all", lines.len() - LINES);
    }
    let mut open: Vec<(String, usize, &Pair)> = Vec::new();
    for x in &told {
        let why = match &x.open {
            None => continue,
            Some(Why::Low(mm)) => format!("a wall that ends {mm} mm under the ceiling"),
            Some(Why::Hole(_)) => "a hole in the floor".into(),
            Some(Why::Gap) => "an opening without a door".into(),
            Some(_) => "no wall on some of it".into(),
        };
        match open.iter_mut().find(|o| o.0 == why) {
            Some(o) => o.1 += 1,
            None => open.push((why, 1, x)),
        }
    }
    for (why, n, x) in open {
        let pairs = if n == 1 { "pair" } else { "pairs" };
        println!(
            "open: {why}, {n} {pairs}, first {}",
            x.rooms.map(id).join(" | ")
        );
    }
    let mut left: Vec<&str> = Vec::new();
    for t in told
        .iter()
        .filter(|x| x.dnt(None).is_some())
        .flat_map(|x| &x.left)
    {
        if !left.contains(&t.as_str()) {
            left.push(t);
        }
    }
    left.sort_unstable();
    let says = |t: &&str| {
        let mut said = p.types.sound.keys();
        said.any(|(kind, name)| format!("{kind} {name}") == **t)
    };
    let (light, mute): (Vec<&str>, Vec<&str>) = left.into_iter().partition(says);
    for (of, why) in [(light, "are light"), (mute, "say no dB")] {
        if !of.is_empty() {
            println!(
                "at most: ways round by {} are not in it, for they {why}",
                of.join(", ")
            );
        }
    }
    if let Some(line) = silent(&told) {
        println!("{line}");
    }
    // steps matter where someone lives below
    let heard = |x: &&Step| {
        let below = names.home(x.rooms[1]).is_some();
        all || !homes || (below && names.tie(x.rooms.map(Side::Room)) != Tie::One)
    };
    let steps: Vec<&Step> = steps.iter().filter(heard).collect();
    for line in feet(p, &names, &steps, all) {
        println!("{line}");
    }
    if !within.is_empty() {
        println!("{} more pairs within homes: --all", within.len());
    }
    ExitCode::SUCCESS
}

/// A row for each part between two rooms, for a program of acoustics or a table: what lies there and what
/// comes out for the two rooms.
fn csv(p: &Project, names: &Names, pairs: &[Pair], steps: &[Step]) -> String {
    let id = |i: usize| p.elements[i].id().to_string();
    let n = |v: Option<i32>| v.map_or(String::new(), |v| v.to_string());
    let db = |v: Option<f64>| v.map_or(String::new(), |v| format!("{v:.1}"));
    let mut out = String::from(
        "sound,from,to,volume_m3,part,kind,type,area_m2,Rw,C,Ctr,Lnw,dLw,rooms_dB,rooms_with_C_dB,asked_dB,note\n",
    );
    for x in pairs {
        let note = match (&x.open, x.left.is_empty()) {
            (Some(_), _) => "open to each other",
            (None, false) if x.dnt(None).is_some() => "at most",
            _ => "",
        };
        let asked = bimowl_sound::asked(p, names, x).map(|a| a.1);
        for q in &x.parts {
            let s = q.sound.as_ref();
            out += &format!(
                "air,{},{},{:.2},{},{},{},{:.3},{},{},{},,,{},{},{},{note}\n",
                id(x.rooms[0]),
                id(x.rooms[1]),
                x.volume,
                id(q.element),
                q.kind,
                q.type_name,
                q.area,
                n(s.map(|s| s.rw)),
                n(s.and_then(|s| s.c)),
                n(s.and_then(|s| s.ctr)),
                db(x.dnt(None)),
                db(x.dnt(Some("C"))),
                n(asked),
            );
        }
    }
    for x in steps {
        out += &format!(
            "steps,{},{},{:.2},{},slab,{},,,,,{},{},{},,{},{}\n",
            id(x.rooms[0]),
            id(x.rooms[1]),
            x.volume,
            id(x.element),
            x.type_name,
            n(x.lnw),
            n(x.takes.as_ref().map(|t| t.0)),
            db(x.level()),
            n(bimowl_sound::asked_below(p, names, x).map(|a| a.1)),
            if x.walls.is_none() && x.lnw.is_some() {
                "at least"
            } else {
                ""
            }
        );
    }
    out
}

/// A line for each pair, the worst first; those alike share one.
fn alike(p: &Project, names: &Names, of: &[&Pair]) -> Vec<String> {
    let mut out: Vec<(f64, String, usize, String)> = Vec::new();
    for x in of {
        let (Some(db), Some((part, share))) = (x.dnt(None), x.weakest()) else {
            continue;
        };
        let with = x.dnt(Some("C"));
        let with = with.map_or(String::new(), |c| format!(", with C {c:.0}"));
        let limit = if x.left.is_empty() { "" } else { " at most" };
        let round = match x.by_round() {
            Some(v) if v >= 0.005 => format!(", {:.0} % goes round", v * 100.0),
            _ => String::new(),
        };
        let sides = x.rooms.map(Side::Room);
        let tie = names.tie(sides);
        let mut uses = sides.map(|s| names.say(p, s, tie));
        uses.sort();
        let most = match part.sound.as_ref() {
            Some(s) if share < 0.995 => format!(
                "{} {} Rw {} lets {:.0} % of it through",
                part.kind,
                part.type_name,
                s.rw,
                share * (1.0 - x.by_round().unwrap_or(0.0)) * 100.0
            ),
            Some(s) => format!("{} {} Rw {}", part.kind, part.type_name, s.rw),
            None => String::new(),
        };
        let asked = bimowl_sound::asked(p, names, x);
        let asked = asked.map_or(String::new(), |(r, min)| match bimowl_sound::word(r) {
            Some(w) => format!(" (min {min} with {w})"),
            None => format!(" (min {min})"),
        });
        let key = format!(
            "{db:.0} dB{limit}{with}{asked}: {}, {most}{round}",
            uses.join(" | ")
        );
        let first = x.rooms.map(|r| p.elements[r].id().to_string()).join(" | ");
        let first = format!("{first}, {:.1} m2, {:.0} m3", x.area(), x.volume);
        match out.iter_mut().find(|o| o.1 == key) {
            Some(o) => {
                o.2 += 1;
                if db < o.0 {
                    (o.0, o.3) = (db, first);
                }
            }
            None => out.push((db, key, 1, first)),
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    let line = |(_, key, n, first): (f64, String, usize, String)| match n {
        1 => format!("{key}; {first}"),
        n => format!("{key}; {n} pairs, worst {first}"),
    };
    out.into_iter().map(line).collect()
}

/// Steps from above: the loudest first, those alike in one line.
fn feet(p: &Project, names: &Names, of: &[&Step], all: bool) -> Vec<String> {
    if of.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<(f64, String, usize, String)> = Vec::new();
    let mut none: Vec<String> = Vec::new();
    let mut bare = 0;
    for x in of {
        let Some(db) = x.level() else {
            let name = format!("slab {}", x.type_name);
            if !none.contains(&name) {
                none.push(name);
            }
            continue;
        };
        bare += usize::from(x.takes.is_none());
        let sides = x.rooms.map(Side::Room);
        let tie = names.tie(sides);
        let uses = sides.map(|s| names.say(p, s, tie)).join(" over ");
        let least = if x.walls.is_none() { " at least" } else { "" };
        let on = match &x.takes {
            Some((db, what)) => format!("dLw {db} of {what}"),
            None => "no dLw".into(),
        };
        let lnw = x.lnw.unwrap_or(0);
        let asked = bimowl_sound::asked_below(p, names, x);
        let asked = asked.map_or(String::new(), |a| format!(" (max {})", a.1));
        let key = format!(
            "{db:.0} dB{least}{asked}: {uses}, slab {} Lnw {lnw}, {on}",
            x.type_name
        );
        let first = x
            .rooms
            .map(|r| p.elements[r].id().to_string())
            .join(" over ");
        let first = format!("{first}, {:.0} m3", x.volume);
        match out.iter_mut().find(|o| o.1 == key) {
            Some(o) => {
                o.2 += 1;
                if db > o.0 {
                    (o.0, o.3) = (db, first);
                }
            }
            None => out.push((db, key, 1, first)),
        }
    }
    out.sort_by(|a, b| b.0.total_cmp(&a.0));
    let lines = out.len();
    let mut told = vec![format!(
        "steps from above: {} floors between rooms, L'nT,w as a first estimate, less is better",
        of.len()
    )];
    let line = |(_, key, n, first): (f64, String, usize, String)| match n {
        1 => format!("{key}; {first}"),
        n => format!("{key}; {n} times, worst {first}"),
    };
    let most = if all { usize::MAX } else { LINES / 2 };
    told.extend(out.into_iter().take(most).map(line));
    if lines > most {
        told.push(format!("… {} more lines, --all", lines - most));
    }
    if bare > 0 {
        told.push(format!(
            "no dLw: nothing is said to soften steps on {bare} of them: `finish bedroom floor carpet dLw 24`, or `dLw` of a slab with a floating screed"
        ));
    }
    if !none.is_empty() {
        none.sort();
        told.push(format!("not told: no Lnw of {}", none.join(", ")));
    }
    told
}

/// Types that say nothing, with how many pairs are not told for it.
fn silent(of: &[&Pair]) -> Option<String> {
    let mut types: Vec<String> = Vec::new();
    let mut n = 0;
    for x in of.iter().filter(|x| x.open.is_none()) {
        let before = x.parts.iter().filter(|q| q.sound.is_none());
        let mut none = before.peekable();
        n += usize::from(none.peek().is_some());
        for q in none {
            let name = format!("{} {}", q.kind, q.type_name);
            if !types.contains(&name) {
                types.push(name);
            }
        }
    }
    types.sort();
    (n > 0).then(|| format!("not told: {n} pairs, no dB of {}", types.join(", ")))
}
