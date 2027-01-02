// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl furnish`: a first layout for rooms, as lines for the model or written into it.

use crate::load;
use bimowl_core::model::{ElementData, PieceType, Project};
use bimowl_layout::{Layout, SETS};
use std::collections::{BTreeMap, BTreeSet};
use std::process::ExitCode;

#[derive(Clone, Copy)]
pub struct Ask<'a> {
    pub path: &'a str,
    /// Names or usages; none: every room that has a set and no furniture.
    pub rooms: &'a [&'a str],
    pub sets: Option<&'a str>,
    /// Each `--for` and how many of the rooms stand before it; one alone is for all of them.
    pub counts: &'a [(&'a str, usize)],
    /// Pieces besides those of the set.
    pub with: Option<&'a str>,
    pub level: Option<&'a str>,
    /// With curtains, lamps, a plant and a picture.
    pub dressed: bool,
    pub write: bool,
    /// In place of what stands there.
    pub anew: bool,
    /// Laid out for its waste pipes, also a room that is furnished.
    pub pipes: bool,
}

/// Lines to go into a file after one of its lines (from 1; 0: before the first).
type Inserts = BTreeMap<String, BTreeMap<usize, Vec<String>>>;

pub fn run(ask: &Ask) -> ExitCode {
    if load::refuse_ifc("furnish", ask.path) {
        return ExitCode::from(1);
    }
    let usage = |msg: String| {
        eprintln!(
            "bimowl furnish: {msg}\n  hint: bimowl furnish {} living --for 4",
            ask.path
        );
        ExitCode::from(2)
    };
    let mut sets = Vec::new();
    for word in ask.sets.map_or(Vec::new(), |s| s.split(',').collect()) {
        let Some(s) = bimowl_layout::known(word.trim()) else {
            let all = SETS.join(", ");
            return usage(format!("no set \"{word}\"; there are {all}"));
        };
        if !sets.contains(&s) {
            sets.push(s);
        }
    }
    let mut counts: Vec<(u32, usize)> = Vec::new();
    for (word, before) in ask.counts {
        match word.parse::<u32>() {
            Ok(n) if (1..=200).contains(&n) => counts.push((n, *before)),
            _ => return usage("--for takes a number from 1 to 200".into()),
        }
    }
    let count = match counts[..] {
        [(n, _)] => Some(n),
        _ => None,
    };
    // of several each has rooms of its own
    let mut named = 0;
    for (n, before) in counts.iter().filter(|_| count.is_none()) {
        if *before == named {
            return usage(format!(
                "--for {n} has no room before it: open --for 14 cafe --for 8"
            ));
        }
        named = *before;
    }
    let mut besides: Vec<&str> = Vec::new();
    for word in ask.with.map_or(Vec::new(), |s| s.split(',').collect()) {
        let word = bimowl_core::model::usual("piece", word.trim());
        match PieceType::built_in(word) {
            Some(t) if !t.flat() => besides.push(word),
            _ => {
                return usage(format!(
                    "--with takes pieces that stand by a wall, such as shower,washer; not \"{word}\""
                ));
            }
        }
    }
    let wet = |w: &str| PieceType::built_in(w).is_some_and(|t| t.sanitary());
    if !(besides.is_empty() || ask.rooms.len() == 1 || besides.iter().all(|w| wet(w))) {
        return usage(
            "--with goes with one room, or with a bath among them for shower,washer".into(),
        );
    }
    if ask.anew && (!ask.write || ask.rooms.is_empty() || ask.pipes) {
        return usage("--anew goes with the names of rooms and --write".into());
    }
    let sole = ask.rooms.len() == 1;
    let mut m = load::model(ask.path);
    let Some(p) = m.project.take() else {
        return m.fail();
    };
    // a room that the model has
    let first = (0..p.elements.len()).find(|i| bimowl_layout::set_of(&p, *i).is_some());
    let first = first.map_or("living", |i| p.elements[i].name.as_str());
    let usage = |msg: String| {
        eprintln!(
            "bimowl furnish: {msg}\n  hint: bimowl furnish {} {first} --for 4",
            ask.path
        );
        ExitCode::from(2)
    };
    if ask.rooms.is_empty() && !(counts.is_empty() && sets.is_empty()) {
        return usage("--as and --for need the name of a room".into());
    }
    if let Some(l) = ask.level.filter(|l| p.level(l).is_none()) {
        return usage(format!("no level \"{l}\""));
    }
    let g = m.geometry(&p);
    let rooms = match pick(&p, ask) {
        Ok(r) => r,
        Err(e) => return usage(e),
    };
    // each of several `--for` is for the room right before it
    let mut parts: Vec<(u32, Vec<usize>)> = Vec::new();
    for (n, before) in counts.iter().filter(|_| count.is_none()) {
        let rooms = &ask.rooms[*before - 1..*before];
        match pick(&p, &Ask { rooms, ..*ask }) {
            Ok(r) => parts.push((*n, r)),
            Err(e) => return usage(e),
        }
    }
    if ask.anew {
        return match take_out(&p, &m.origins, &rooms) {
            Some(n) => {
                println!("furnish: took out {n} lines of these rooms");
                run(&Ask {
                    anew: false,
                    ..*ask
                })
            }
            None => ExitCode::from(1),
        };
    }
    let own = |i: usize| bimowl_layout::set_of(&p, i);
    let shared = match bimowl_layout::share(
        &sets,
        &rooms.iter().map(|i| own(*i)).collect::<Vec<_>>(),
    ) {
        Ok(all) => grown_ups(&p, &g, rooms.iter().copied().zip(all).collect()),
        Err(set) => {
            return usage(format!(
                "no room of this call takes a {set}: `--as` names what its rooms are used for, each takes what suits it"
            ));
        }
    };
    let bath = |i: usize| match &p.elements[i].data {
        ElementData::Space(s) => ["bath", "wc"].contains(&s.usage.as_str()),
        _ => false,
    };
    if !(sole || besides.is_empty() || rooms.iter().any(|i| bath(*i))) {
        return usage("--with shower,washer needs a bath among the rooms".into());
    }
    let wet = |i: usize| matches!(bimowl_layout::set_of(&p, i), Some("bath" | "wc"));
    if ask.pipes && !(sole && !ask.dressed && rooms.iter().all(|i| wet(*i))) {
        return usage("--pipes goes with one bath or wc, its --with and --write".into());
    }
    // one line of a template makes a room on many levels
    let mut same: Vec<(usize, Vec<usize>)> = Vec::new();
    for i in rooms {
        let key = |j: usize| (&m.origins[j].0, m.origins[j].1, &p.elements[j].name);
        match same.iter_mut().find(|s| key(s.0) == key(i)) {
            Some(s) => s.1.push(i),
            None => same.push((i, Vec::new())),
        }
    }
    if same.is_empty() {
        println!("furnish: nothing to do, every room that has a set is furnished");
        return ExitCode::SUCCESS;
    }
    if ask.pipes {
        let (i, more) = same.swap_remove(0);
        let rooms: Vec<usize> = [i].into_iter().chain(more).collect();
        let a = crate::shafts::Ask {
            path: ask.path,
            p: &p,
            g: &g,
            origins: &m.origins,
            rooms: &rooms,
            with: &besides,
            write: ask.write,
        };
        return crate::shafts::run(&a);
    }
    let mut into = Inserts::new();
    let mut declared: Vec<String> = Vec::new();
    let mut count_lines = 0;
    let of = |i: usize| -> Vec<&'static str> { shared.get(&i).cloned().unwrap_or_default() };
    // homes that eat somewhere else than in the kitchen: now, or by what stands there
    let mut eats: Vec<String> = Vec::new();
    for i in same.iter().map(|s| s.0) {
        eats.extend(home(&p, i).filter(|_| of(i).contains(&"dining")));
    }
    eats.extend(tables(&p));
    let alone = same.len() == 1 && count.is_some();
    let firsts: Vec<usize> = same.iter().map(|s| s.0).collect();
    let mut beds = share_beds(&p, &g, &firsts, &of, count);
    for (n, part) in &parts {
        let rooms: Vec<usize> = (firsts.iter().copied())
            .filter(|i| part.contains(i))
            .collect();
        let shared = share_beds(&p, &g, &rooms, &of, Some(*n));
        beds.extend(rooms.iter().map(|i| (*i, *n)));
        beds.extend(shared);
    }
    for (i, others) in same {
        let e = &p.elements[i];
        let of = of(i);
        let there = of == ["kitchen"] && home(&p, i).is_some_and(|h| eats.contains(&h));
        let count = match beds.get(&i) {
            Some(n) => Some(*n),
            None if there && !alone => Some(0),
            None => count,
        };
        let more: &[&str] = if sole || bath(i) { &besides } else { &[] };
        let Some((l, n)) = bimowl_layout::layout(&p, &g, i, &of, count, more, ask.dressed) else {
            println!("{}: no floor between walls, left out", e.id());
            continue;
        };
        report(&p, i, &of, n, &l, others.len());
        let not: Vec<&str> = (others.iter())
            .filter(|j| !bimowl_layout::holds(&p, &g, **j, &l))
            .map(|j| p.elements[*j].level.as_str())
            .collect();
        if !not.is_empty() {
            let on = not.join(", ");
            println!("  does not do as it is on {on}; write that level's own in `override`");
        }
        let (file, line, _) = &m.origins[i];
        let Ok(text) = std::fs::read_to_string(file) else {
            continue;
        };
        let (after, indent) = end_of_block(&text, *line as usize);
        let new: Vec<String> = (l.text(&e.name).into_iter())
            .map(|t| format!("{indent}{t}"))
            .collect();
        for t in &new {
            println!("{t}");
        }
        count_lines += new.len();
        let at = into.entry(file.clone()).or_default();
        at.entry(after).or_default().extend(new);
        for t in l.declarations() {
            if !declared.contains(&t) {
                println!("{t}");
                count_lines += 1;
                let top = types_end(&text, *line as usize);
                at.entry(top).or_default().push(t.clone());
                declared.push(t);
            }
        }
    }
    if !ask.write {
        println!("furnish: {count_lines} lines, not written; --write puts them into the model");
        return ExitCode::SUCCESS;
    }
    for (file, at) in &into {
        let Ok(text) = std::fs::read_to_string(file) else {
            return ExitCode::from(1);
        };
        if !crate::write_out(file, with(&text, at, &BTreeSet::new()).as_bytes()) {
            return ExitCode::from(1);
        }
        let n: usize = at.values().map(Vec::len).sum();
        // where they are now, so that nobody has to read the file for it
        let mut before = 0;
        let mut places = Vec::new();
        for (after, new) in at {
            let first = after + before + 1;
            places.push(match new.len() {
                1 => format!("{first}"),
                k => format!("{first}-{}", first + k - 1),
            });
            before += new.len();
        }
        println!(
            "furnish: wrote {n} lines into {file}, at {}",
            places.join(", ")
        );
    }
    crate::check(ask.path, true)
}

fn report(p: &Project, i: usize, sets: &[&str], n: u32, l: &Layout, more: usize) {
    let e = &p.elements[i];
    let also = match more {
        0 => String::new(),
        n => format!(" and {n} more like it"),
    };
    let what = match l.lines.is_empty() {
        true => "nothing fits".to_string(),
        false => l.summary(),
    };
    let whom = match n {
        0 => ", no table".to_string(),
        n => format!(" for {n}"),
    };
    match sets.is_empty() {
        true => println!("{}{also}: {what}", e.id()),
        false => println!("{}{also} ({}{whom}): {what}", e.id(), sets.join(", ")),
    }
    if !l.left.is_empty() {
        println!("  no room: {}", l.left.join("; "));
    }
}

fn home(p: &Project, room: usize) -> Option<String> {
    bimowl_homes::home_at(p, room).map(str::to_string)
}

fn floor(g: &bimowl_geom::Geometry, i: usize) -> f64 {
    let all = g.items[i].solids.iter();
    all.map(bimowl_geom::Prism::volume).sum()
}

/// Of the bedrooms of a home that may be for children too, the largest is for the grown-ups, the others for the children.
fn grown_ups(
    p: &Project,
    g: &bimowl_geom::Geometry,
    mut of: BTreeMap<usize, Vec<&'static str>>,
) -> BTreeMap<usize, Vec<&'static str>> {
    let mut homes: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, sets) in &of {
        if ["bedroom", "child"].iter().all(|s| sets.contains(s)) {
            let at = home(p, *i).unwrap_or_else(|| p.elements[*i].level.clone());
            homes.entry(at).or_default().push(*i);
        }
    }
    for mut all in homes.into_values().filter(|a| a.len() > 1) {
        all.sort_by(|a, b| floor(g, *b).total_cmp(&floor(g, *a)));
        for (k, i) in all.into_iter().enumerate() {
            let not = if k == 0 { "child" } else { "bedroom" };
            of.entry(i).and_modify(|sets| sets.retain(|s| *s != not));
        }
    }
    of
}

/// How many sleep in each bedroom of a home when `count` live there: one in each, and a second first in the largest.
fn share_beds(
    p: &Project,
    g: &bimowl_geom::Geometry,
    rooms: &[usize],
    of: &dyn Fn(usize) -> Vec<&'static str>,
    count: Option<u32>,
) -> BTreeMap<usize, u32> {
    let mut homes: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for i in rooms {
        if matches!(of(*i).first(), Some(&("bedroom" | "child"))) {
            let at = home(p, *i).unwrap_or_else(|| p.elements[*i].level.clone());
            homes.entry(at).or_default().push(*i);
        }
    }
    let mut out = BTreeMap::new();
    let Some(count) = count else { return out };
    for mut all in homes.into_values().filter(|a| a.len() > 1) {
        all.sort_by(|a, b| floor(g, *b).total_cmp(&floor(g, *a)));
        let n = all.len() as u32;
        for (k, i) in (0..n).zip(all) {
            out.insert(i, (count / n + u32::from(k < count % n)).max(1));
        }
    }
    out
}

/// Homes with a table for a meal in a room that is no kitchen.
fn tables(p: &Project) -> Vec<String> {
    let mut out = Vec::new();
    for (i, e) in p.elements.iter().enumerate() {
        let is = |k: &usize| {
            let t = p.elements[*k].type_name().unwrap_or_default();
            p.types.piece(t).is_some_and(|t| t.shape == "table")
        };
        if matches!(&e.data, ElementData::Space(s) if s.usage != "kitchen")
            && p.pieces_in(i).any(|k| is(&k))
        {
            out.extend(home(p, i));
        }
    }
    out
}

/// Radiators, meters and the like are no furniture: it stands clear of them.
fn service(p: &Project, t: &str) -> bool {
    let word = |t: &PieceType| {
        [
            "boiler",
            "manifold",
            "meter",
            "fuseboard",
            "air-unit",
            "cooler",
            "tank",
        ]
        .contains(&t.shape)
    };
    p.types.piece(t).is_some_and(|t| t.heater() || word(&t))
}

/// Takes the lines out of the model that furnish these rooms, and says how many; those of radiators and the
/// like stay.
fn take_out(p: &Project, origins: &[(String, u32, u32)], rooms: &[usize]) -> Option<usize> {
    let mut lines: BTreeMap<(&str, usize), bool> = BTreeMap::new();
    for i in rooms {
        for (e, at) in p.elements.iter().zip(origins) {
            let ElementData::Piece(x) = &e.data else {
                continue;
            };
            if e.level == p.elements[*i].level && x.room == p.elements[*i].name {
                let all = lines.entry((&at.0, at.1 as usize)).or_insert(true);
                *all &= !service(p, &x.piece_type);
            }
        }
    }
    let mut files: BTreeMap<&str, BTreeSet<usize>> = BTreeMap::new();
    for ((file, line), _) in lines.iter().filter(|x| *x.1) {
        files.entry(file).or_default().insert(*line);
    }
    for (file, gone) in &files {
        let text = std::fs::read_to_string(file).ok()?;
        if !crate::write_out(file, with(&text, &BTreeMap::new(), gone).as_bytes()) {
            return None;
        }
    }
    Some(files.values().map(BTreeSet::len).sum())
}

/// The rooms asked for, in the order of the model.
fn pick(p: &Project, ask: &Ask) -> Result<Vec<usize>, String> {
    let on = |level: &str| ask.level.is_none_or(|l| l == level);
    let spaces = p.elements.iter().enumerate().filter_map(|(i, e)| {
        let ElementData::Space(s) = &e.data else {
            return None;
        };
        (!s.massing && on(&e.level)).then_some((i, e, s))
    });
    let spaces: Vec<_> = spaces.collect();
    let furnished = |level: &str, room: &str| {
        let mut all = p.elements.iter();
        let own = |x: &bimowl_core::model::Piece| x.room == room && !service(p, &x.piece_type);
        all.any(|e| e.level == level && matches!(&e.data, ElementData::Piece(x) if own(x)))
    };
    if ask.rooms.is_empty() {
        let open = spaces.iter().filter(|(i, e, _)| {
            bimowl_layout::set_of(p, *i).is_some() && !furnished(&e.level, &e.name)
        });
        return Ok(open.map(|x| x.0).collect());
    }
    let mut out = Vec::new();
    for word in ask.rooms {
        let end = format!(".{word}");
        let by = |f: &dyn Fn(
            &(
                usize,
                &bimowl_core::model::Element,
                &bimowl_core::model::Space,
            ),
        ) -> bool| {
            let hits = spaces.iter().filter(|x| f(x)).map(|x| x.0);
            hits.collect::<Vec<usize>>()
        };
        let mut hits = by(&|x| x.1.name == **word);
        if hits.is_empty() {
            hits = by(&|x| x.1.name.ends_with(&end));
        }
        if hits.is_empty() {
            let word = bimowl_core::model::usual("room", word);
            hits = by(&|x| x.2.usage == word);
        }
        if hits.is_empty() {
            let mut all: Vec<&str> = spaces.iter().map(|x| x.1.name.as_str()).collect();
            all.sort_unstable();
            all.dedup();
            all.truncate(8);
            return Err(format!(
                "no room \"{word}\"; rooms include {}",
                all.join(", ")
            ));
        }
        for i in hits {
            let e = &p.elements[i];
            if !(ask.pipes || ask.anew) && furnished(&e.level, &e.name) {
                return Err(format!(
                    "{} is furnished; --anew --write puts others in place of its lines",
                    e.id()
                ));
            }
            let ElementData::Space(s) = &e.data else {
                continue;
            };
            // a hall has no set, but a board or a wardrobe may stand in it
            let bare = ask.sets.is_none() && ask.with.is_none();
            if bare && bimowl_layout::set_of(p, i).is_none() {
                let all = SETS.join(", ");
                return Err(format!(
                    "no set for a {}; say one with --as: {all}",
                    s.usage
                ));
            }
            if !out.contains(&i) {
                out.push(i);
            }
        }
    }
    Ok(out)
}

/// The last line of the block that line `n` is in, and how far its lines are indented.
pub(crate) fn end_of_block(text: &str, n: usize) -> (usize, String) {
    let lines: Vec<&str> = text.lines().collect();
    let first = lines.get(n.wrapping_sub(1)).copied().unwrap_or("");
    let deep = |l: &str| l.len() - l.trim_start().len();
    let own = deep(first);
    let mut last = n;
    for (i, l) in lines.iter().enumerate().skip(n) {
        if l.trim().is_empty() {
            continue;
        }
        if deep(l) < own {
            break;
        }
        last = i + 1;
    }
    (last, first[..own].to_string())
}

/// After the last `type` line of the file, or before the block that line `n` is in.
pub(crate) fn types_end(text: &str, n: usize) -> usize {
    let lines: Vec<&str> = text.lines().collect();
    if let Some(i) = lines.iter().rposition(|l| l.starts_with("type ")) {
        return i + 1;
    }
    let top = lines[..n.min(lines.len())].iter();
    let top = top
        .rev()
        .position(|l| !l.starts_with([' ', '\t', '#']) && !l.trim().is_empty());
    top.map_or(0, |back| n - back - 1)
}

/// The text with the new lines in it, and without those `gone`.
pub(crate) fn with(
    text: &str,
    at: &BTreeMap<usize, Vec<String>>,
    gone: &BTreeSet<usize>,
) -> String {
    let end = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out = String::new();
    let add = |out: &mut String, i: usize| {
        for l in at.get(&i).into_iter().flatten() {
            *out += l;
            *out += end;
        }
    };
    add(&mut out, 0);
    for (i, l) in text.split_inclusive('\n').enumerate() {
        if !gone.contains(&(i + 1)) {
            out += l;
            if !l.ends_with('\n') {
                out += end;
            }
        }
        add(&mut out, i + 1);
    }
    out
}
