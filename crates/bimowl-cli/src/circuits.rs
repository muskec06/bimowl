// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl circuits`: per board which rooms and points hang on which circuit.

use crate::load;
use bimowl_core::model::{ElementData, Kind, Project};
use bimowl_power::{Board, Circuit, Found, LIGHTS, SOCKETS, Sort, Way};
use std::process::ExitCode;

/// So many boards are told; all of them with `--json`.
const SHOWN: usize = 8;

/// A room without its home, which stands over the table; `office.3` stays as it is.
fn short(name: &str) -> &str {
    let last = name.rsplit_once('.').map_or(name, |x| x.1);
    match last.chars().all(|c| c.is_ascii_digit()) {
        true => name,
        false => last,
    }
}

/// How many things hang on it: two sockets side by side are two.
fn count(f: &Found, c: &Circuit) -> u32 {
    let n: u32 = c.points.iter().map(|i| f.points[*i].count).sum();
    n.max(1)
}

fn line(p: &Project, f: &Found, c: &Circuit) -> String {
    let rooms: Vec<&str> = (c.rooms.iter())
        .map(|r| short(&p.elements[*r].name))
        .collect();
    let rooms = rooms.join(", ");
    let n = count(f, c);
    let what = match (c.sort, c.of) {
        (Sort::Own, of) => {
            let shape = of.and_then(|i| p.types.piece(p.elements[i].type_name()?));
            match shape.map(|t| t.shape) {
                Some("kitchen" | "corner-kitchen") => "hob".into(),
                Some(s) => s.to_string(),
                None => "fixed connection".into(),
            }
        }
        (Sort::Lights, _) if n == 1 => "1 light".into(),
        (Sort::Sockets, _) if n == 1 => "1 socket".into(),
        (s, _) if n as usize > c.points.len() => {
            format!("{n} {} in {} places", s.word(), c.points.len())
        }
        (s, _) => format!("{n} {}", s.word()),
    };
    format!("{}  {what}: {rooms}", c.name)
}

/// Boards with the same circuits, told once.
fn alike(p: &Project, f: &Found) -> Vec<(Vec<usize>, Vec<String>)> {
    let mut out: Vec<(Vec<usize>, Vec<String>)> = Vec::new();
    for (k, b) in f.boards.iter().enumerate() {
        let lines: Vec<String> = b.circuits.iter().map(|c| line(p, f, c)).collect();
        match out.iter_mut().find(|x| x.1 == lines) {
            Some(x) => x.0.push(k),
            None => out.push((vec![k], lines)),
        }
    }
    out
}

/// `, 34 m of cable, farthest 18 m` of the same circuit on some boards; from … to where they differ.
fn metres(ways: &[Vec<Way>], who: &[usize], k: usize) -> String {
    let all: Vec<&Way> = who.iter().filter_map(|b| ways[*b].get(k)).collect();
    if all.is_empty() {
        return String::new();
    }
    let say = |of: fn(&Way) -> f64| {
        let m = || all.iter().map(|w| (of(w) / 1000.0).round());
        let (lo, hi) = (m().fold(f64::MAX, f64::min), m().fold(0.0, f64::max));
        match lo == hi {
            true => format!("{lo}"),
            false => format!("{lo} to {hi}"),
        }
    };
    let lost: usize = all.iter().map(|w| w.lost).max().unwrap_or(0);
    let lost = match lost {
        0 => String::new(),
        n => format!(", no way to {n} of its points"),
    };
    format!(
        "; {} m of cable, farthest {} m{lost}",
        say(|w| w.length),
        say(|w| w.far)
    )
}

/// Metres of cable in all, by what it feeds.
fn sums(f: &Found, ways: &[Vec<Way>]) -> Option<String> {
    let mut all = [0.0; 3];
    for (b, w) in f.boards.iter().zip(ways) {
        for (c, w) in b.circuits.iter().zip(w) {
            all[c.sort as usize] += w.length / 1000.0;
        }
    }
    let said = all.iter().zip(["lights", "sockets", "machines"]);
    let said = said.filter(|x| *x.0 > 0.0);
    let said: Vec<String> = said.map(|(m, w)| format!("{w} {m:.0} m")).collect();
    (!said.is_empty()).then(|| format!("cable: {}", said.join(", ")))
}

/// One line of a model with written boards, for `test --final`.
pub fn told(p: &Project, g: &bimowl_geom::Geometry) -> Option<String> {
    // found only where one is written
    let shape = |e: &bimowl_core::model::Element| {
        let of = e.type_name().and_then(|t| p.types.piece(t));
        e.kind() == Kind::Piece && of.is_some_and(|t| t.shape == "fuseboard")
    };
    if !p.elements.iter().any(shape) {
        return None;
    }
    let f = bimowl_power::circuits(p, g);
    let ways = bimowl_power::ways(p, g, &f);
    let boards = f.boards.iter().zip(&ways).filter(|b| b.0.at.is_some());
    let (mut n, mut of, mut far) = (0, 0, (0.0, String::new()));
    for (b, ways) in boards {
        n += 1;
        of += b.circuits.len();
        for (c, w) in b.circuits.iter().zip(ways).filter(|x| x.1.far > 0.0) {
            if w.far > far.0 {
                far = (w.far, format!("{} {}", b.name(), c.name));
            }
        }
    }
    let boards = if n == 1 { "board" } else { "boards" };
    let circuits = if of == 1 { "circuit" } else { "circuits" };
    Some(format!(
        "power: {of} {circuits} on {n} {boards}, the farthest point {:.1} m of cable away ({})",
        far.0 / 1000.0,
        far.1
    ))
}

fn json(p: &Project, f: &Found, ways: &[Vec<Way>]) -> String {
    let id = |i: usize| p.elements[i].id().to_string();
    let boards = f.boards.iter().zip(ways).map(|(b, ways)| {
        let circuits = b.circuits.iter().enumerate().map(|(k, c)| {
            let way = ways.get(k).map_or(String::new(), |w| {
                format!(",\"cable\":{:.0},\"farthest\":{:.0}", w.length, w.far)
            });
            let rooms: Vec<String> = c.rooms.iter().map(|r| format!("\"{}\"", id(*r))).collect();
            let points = c.points.iter().map(|i| format!("\"{}\"", f.points[*i].id));
            format!(
                "{{\"name\":\"{}\",\"sort\":\"{}\",\"count\":{},\"rooms\":[{}],\"points\":[{}]{way}}}",
                c.name,
                c.sort.word(),
                count(f, c),
                rooms.join(","),
                points.collect::<Vec<_>>().join(",")
            )
        });
        format!(
            "{{\"board\":\"{}\",\"piece\":{},\"circuits\":[{}]}}",
            b.id,
            b.at.map_or("null".into(), |i| format!("\"{}\"", id(i))),
            circuits.collect::<Vec<_>>().join(",\n")
        )
    });
    format!("[{}]", boards.collect::<Vec<_>>().join(",\n"))
}

/// What to write for a board: beside the way in, if a room is called so.
fn missing(p: &Project, path: &str, boards: &[&Board]) -> Option<String> {
    let first = boards.first()?;
    let rooms = || first.circuits.iter().flat_map(|c| &c.rooms);
    let hall = rooms().find(|r| {
        let name = &p.elements[**r].name;
        ["hall", "entrance", "entry", "corridor"]
            .iter()
            .any(|w| name.contains(w))
    });
    let room = &p.elements[*hall.or_else(|| rooms().next())?];
    let bare = !p.elements.iter().any(|e| {
        matches!(&e.data, ElementData::Piece(x) if x.room == room.name) && e.level == room.level
    });
    let place = match bare {
        true => format!(
            " (`bimowl furnish {path} {} --with fuseboard` finds a place)",
            room.name
        ),
        false => String::new(),
    };
    let room = &room.name;
    let more = match boards.len() {
        1 => String::new(),
        n => format!(" and {} more", n - 1),
    };
    Some(format!(
        "note: no board in {}{more}: `furnish {room}: fuseboard on <side>` puts one there{place}, its circuits begin with the rooms beside it",
        first.id
    ))
}

pub fn run(path: &str, as_json: bool) -> ExitCode {
    let mut m = load::model(path);
    let Some(p) = m.project.take() else {
        return m.fail();
    };
    let g = m.geometry(&p);
    let f = bimowl_power::circuits(&p, &g);
    let ways = bimowl_power::ways(&p, &g, &f);
    if as_json {
        println!("{}", json(&p, &f, &ways));
        return ExitCode::SUCCESS;
    }
    if f.boards.is_empty() {
        let rooms = p.elements.iter().any(|e| e.kind() == Kind::Space);
        println!(
            "{}: no circuits: {}",
            p.name,
            match rooms {
                true => "no room has a light or a socket",
                false => "the model has no rooms yet",
            }
        );
        return ExitCode::SUCCESS;
    }
    let all: usize = f.boards.iter().map(|b| b.circuits.len()).sum();
    let boards = match f.boards.len() {
        1 => "1 board".to_string(),
        n => format!("{n} boards"),
    };
    println!("{}: {boards}, {all} circuits", p.name);
    let groups = alike(&p, &f);
    for (who, lines) in groups.iter().take(SHOWN) {
        let ids: Vec<&str> = who.iter().map(|k| f.boards[*k].id.as_str()).collect();
        let more = match ids.len() {
            n if n > 3 => format!(" and {} more like it", n - 3),
            _ => String::new(),
        };
        let n = match lines.len() {
            1 => "1 circuit".to_string(),
            n => format!("{n} circuits"),
        };
        println!("{}{more}: {n}", ids[..ids.len().min(3)].join(", "));
        for (k, l) in lines.iter().enumerate() {
            println!("  {l}{}", metres(&ways, who, k));
        }
    }
    if groups.len() > SHOWN {
        println!(
            "and {} more boards; all of them with --json",
            groups.len() - SHOWN
        );
    }
    if let Some(s) = sums(&f, &ways) {
        println!("{s}");
    }
    let bare: Vec<&Board> = f.boards.iter().filter(|b| b.at.is_none()).collect();
    // a board on a landing serves the landing, not the homes beside it
    let landing = f.boards.iter().find(|b| {
        let level = |b: &Board| b.at.map(|i| p.elements[i].level.as_str());
        let near = |h: &&Board| h.home && h.id.starts_with(level(b).unwrap_or("-"));
        !b.home && b.at.is_some() && bare.iter().any(near)
    });
    if let Some(i) = landing.and_then(|b| b.at) {
        println!(
            "note: {} stands outside the homes and serves none of them: the board of a home belongs inside it",
            p.elements[i].id()
        );
    }
    if let Some(n) = missing(&p, path, &bare) {
        println!("{n}");
    }
    let s = &p.services;
    let own = match (s.lights.is_empty(), s.sockets.is_empty()) {
        (true, true) => format!(
            "at most {LIGHTS} lights or sockets in {SOCKETS} places on a circuit, usual numbers that `rule circuit sockets max 5` changes"
        ),
        _ => "as many on a circuit as `rule circuit` says".into(),
    };
    println!(
        "note: {own}; hob, washer and boiler alone; no design: breakers, cables and what protects a bath are an electrician's"
    );
    ExitCode::SUCCESS
}
