// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl furnish <model> <room> --pipes`: of all layouts of a wet room that pass the checks the one
//! whose waste pipes hang the least under the slab, whether that is enough for the rooms below, and if
//! not a shaft of its own (`places.rs`).

use crate::places::Edit;
use bimowl_ceilings::Over;
use bimowl_core::model::{Element, ElementData, Mm, PieceType, Project};
use bimowl_geom::Geometry;
use bimowl_layout::Layout;
use std::process::ExitCode;

/// So many layouts are looked at with their pipes, evenly from all that were found.
const LOOKED_AT: usize = 48;

/// What a layout comes to; the smaller the better, the first counting most.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Worth {
    /// Pieces no pipe leads to.
    pub lost: usize,
    /// Rooms that no ceiling the rules allow would hide it in, nor a strip along a wall.
    low: usize,
    /// The deepest drop a room needs that may not lose so much, and all drops together.
    pub deepest: Mm,
    all: Mm,
}

pub struct Ask<'a> {
    pub path: &'a str,
    pub p: &'a Project,
    pub g: &'a Geometry,
    pub origins: &'a [(String, u32, u32)],
    /// One room, on every level that has it as the same line makes it.
    pub rooms: &'a [usize],
    pub with: &'a [&'a str],
    pub write: bool,
}

/// The best of the layouts of a room.
pub struct Best {
    pub worth: Worth,
    /// Rooms that no ceiling hides its waste in.
    pub bad: Vec<String>,
    pub layout: Layout,
    /// How many there are, and the drop of the worst that was looked at.
    pub found: usize,
    pub worst: Mm,
}

impl Best {
    pub fn enough(&self) -> bool {
        self.bad.is_empty() && self.worth.lost == 0
    }
}

/// The best of `most` layouts, evenly from all that pass the checks.
pub fn best(
    p: &Project,
    g: &Geometry,
    rooms: &[usize],
    with: &[&str],
    most: usize,
) -> Option<Best> {
    let mut all = bimowl_layout::layouts(p, g, *rooms.first()?, with);
    let found = all.len();
    if found > most {
        let mut k = 0;
        all.retain(|_| {
            k += 1;
            (k * most) / found != ((k - 1) * most) / found
        });
    }
    let come = crate::places::each(&all, |l| {
        let q = put(p, rooms, l);
        let (w, over) = worth(&q, &bimowl_geom::build(&q));
        (w, told(&q, &over))
    });
    let worst = come.iter().map(|x| x.0.deepest).fold(0.0, Mm::max);
    // the first of equal ones
    let two = all.into_iter().zip(come);
    let (layout, (worth, bad)) = two.reduce(|a, b| if b.1.0 < a.1.0 { b } else { a })?;
    Some(Best {
        worth,
        bad,
        layout,
        found,
        worst,
    })
}

pub fn run(a: &Ask) -> ExitCode {
    let (p, g, rooms) = (a.p, a.g, a.rooms);
    let Some(room) = rooms.first().copied() else {
        return ExitCode::from(1);
    };
    let e = &p.elements[room];
    let own: Vec<(usize, &Element)> = p
        .pieces_in(room)
        .map(|i| (i, &p.elements[i]))
        .filter(|x| !heats(p, x.1))
        .collect();
    // what stands there goes with it, a shower in place of a bath too
    let mut besides: Vec<&str> = a.with.to_vec();
    for (_, x) in &own {
        let t = x.type_name().unwrap_or_default();
        let set = ["bath", "toilet", "basin"].contains(&t);
        if !set && !besides.contains(&t) && PieceType::built_in(t).is_some_and(|t| !t.flat()) {
            besides.push(t);
        }
    }
    let Some(b) = best(p, g, rooms, &besides, LOOKED_AT) else {
        let hint = match besides.contains(&"shower") {
            true => "",
            false => "\n  hint: --with shower takes less room than a bath",
        };
        println!(
            "{}: no layout found with a place for everything{hint}",
            e.id()
        );
        return ExitCode::from(1);
    };
    let (now, _) = worth(p, g);
    println!(
        "{}: {} layouts pass the checks; waste comes to {:.0} mm under a slab with the best, {:.0} with the worst",
        e.id(),
        b.found,
        b.worth.deepest,
        b.worst
    );
    let say = |l: &Layout| {
        for t in l.text(&e.name).into_iter().chain(l.declarations()) {
            println!("{t}");
        }
    };
    say(&b.layout);
    if !own.is_empty() {
        println!(
            "  in place of what stands there, which comes to {:.0} mm{}",
            now.deepest,
            if b.worth < now {
                ""
            } else {
                ": it is no better"
            }
        );
    }
    if b.worth.lost > 0 {
        println!("  {} pieces have no way to a shaft", b.worth.lost);
    }
    let bare = bare(a);
    if b.enough() {
        println!("  a ceiling hides it in every room, `check` says which");
        if !a.write {
            return ExitCode::SUCCESS;
        }
        if b.worth >= now && !own.is_empty() {
            println!("furnish: nothing written, what stands there is as good");
            return ExitCode::SUCCESS;
        }
        return written(a, bare, None, &b.layout);
    }
    if !b.bad.is_empty() {
        println!("  no layout is enough: {}", b.bad.join("; "));
    }
    let Some(edit) = bare else {
        return written(a, None, None, &b.layout);
    };
    let ask = crate::places::Ask {
        path: a.path,
        p,
        g,
        origins: a.origins,
        rooms,
        with: &besides,
        bare: &edit,
    };
    let (found, tried) = crate::places::search(&ask);
    let Some(first) = found.first() else {
        println!(
            "  a shaft of its own: {tried} free places by its walls were tried and none does\n  hint: a wall, a window or a piece below may have to move first, or `rule room height` asks for much"
        );
        return ExitCode::from(1);
    };
    println!("  a shaft of its own does, the best of {tried} free places by its walls:");
    for f in &found {
        println!("{}", f.line);
        say(&f.best.layout);
        let takes = f.takes.iter().map(|(r, m2)| format!("{m2:.2} m2 of {r}"));
        println!(
            "  waste comes to {:.0} mm; it takes {}{}",
            f.best.worth.deepest,
            takes.collect::<Vec<_>>().join(", "),
            if f.alone {
                "; it stands free in a room"
            } else {
                ""
            }
        );
    }
    match a.write {
        true => written(a, Some(edit), Some(&first.line), &first.best.layout),
        false => {
            println!(
                "furnish: not written; --write puts the first of them into the model, in place of what stands there"
            );
            ExitCode::SUCCESS
        }
    }
}

/// Takes the lines out that furnish the rooms; `None` if one of them also makes something that stays.
fn bare(a: &Ask) -> Option<Edit> {
    let old: Vec<usize> = (a.rooms.iter())
        .flat_map(|r| a.p.pieces_in(*r))
        .filter(|i| !heats(a.p, &a.p.elements[*i]))
        .collect();
    let line = |i: usize| (&a.origins[i].0, a.origins[i].1);
    let goes: Vec<_> = old.iter().map(|i| line(*i)).collect();
    let stays = |i: usize| !old.contains(&i) && goes.contains(&line(i));
    if (0..a.p.elements.len()).any(stays) {
        return None;
    }
    let mut e = Edit::default();
    for (file, n) in goes {
        e.remove(file, n as usize);
    }
    Some(e)
}

/// Adds the lines of a layout behind the block that makes the room.
pub fn lines(
    e: &mut Edit,
    p: &Project,
    origins: &[(String, u32, u32)],
    room: usize,
    l: &Layout,
) -> Option<()> {
    let (file, line, _) = &origins[room];
    let text = std::fs::read_to_string(file).ok()?;
    let (after, indent) = crate::furnish::end_of_block(&text, *line as usize);
    let new = l.text(&p.elements[room].name);
    let new = new.into_iter().map(|t| format!("{indent}{t}")).collect();
    e.add(file, after, new);
    let types = l.declarations();
    if !types.is_empty() {
        e.add(
            file,
            crate::furnish::types_end(&text, *line as usize),
            types,
        );
    }
    Some(())
}

fn written(a: &Ask, bare: Option<Edit>, shaft: Option<&str>, l: &Layout) -> ExitCode {
    let Some(mut e) = bare else {
        println!(
            "furnish: nothing written, and no shaft looked for: a line that furnishes this room also makes something that stays (a radiator); give it a line of its own"
        );
        return ExitCode::from(1);
    };
    let room = a.rooms[0];
    let (file, line, _) = &a.origins[room];
    if let Some(s) = shaft {
        let text = std::fs::read_to_string(file).unwrap_or_default();
        let after = crate::places::top(&text, *line as usize);
        e.add(file, after, vec![s.to_string()]);
    }
    let texts = lines(&mut e, a.p, a.origins, room, l).and_then(|()| e.texts());
    let Some(texts) = texts else {
        return ExitCode::from(1);
    };
    for (file, text) in &texts {
        if !crate::write_out(file, text.as_bytes()) {
            return ExitCode::from(1);
        }
        println!("furnish: wrote {file}");
    }
    crate::check(a.path, true)
}

/// Rooms that no ceiling hides it in.
fn told(p: &Project, over: &[Over]) -> Vec<String> {
    let of = |o: &Over| {
        let may = o.may.unwrap_or(0.0);
        let id = p.elements[o.room].id();
        format!(
            "{id} needs {:.0} mm and may lose {may:.0}{}",
            o.needs,
            bimowl_pipes::enough(may)
        )
    };
    over.iter().filter(|o| hopeless(o)).map(of).collect()
}

fn heats(p: &Project, e: &Element) -> bool {
    let t = e.type_name().unwrap_or_default();
    p.types.piece(t).is_some_and(|t| t.heater())
}

fn hopeless(o: &Over) -> bool {
    o.low() && o.strip.is_none()
}

fn worth(p: &Project, g: &Geometry) -> (Worth, Vec<Over>) {
    let nets = bimowl_pipes::water(p, g);
    let over = bimowl_ceilings::over(p, g);
    let waste = nets
        .iter()
        .filter(|n| n.medium == bimowl_pipes::Medium::Waste);
    let deepest = waste.clone().flat_map(|n| {
        let on = n.levels.iter();
        on.filter_map(|l| bimowl_pipes::least(p, n, l))
    });
    let w = Worth {
        lost: waste.clone().map(|n| n.lost.len()).sum(),
        low: over.iter().filter(|o| hopeless(o)).count(),
        deepest: deepest.fold(0.0, Mm::max),
        all: over.iter().map(|o| o.needs).sum(),
    };
    (w, over)
}

/// The model with this layout in place of what stands in these rooms.
fn put(p: &Project, rooms: &[usize], l: &Layout) -> Project {
    let mut q = p.clone();
    let old: Vec<usize> = rooms.iter().flat_map(|r| p.pieces_in(*r)).collect();
    let mut i = 0;
    q.elements.retain(|x| {
        i += 1;
        !old.contains(&(i - 1)) || heats(p, x)
    });
    for (n, t) in &l.types {
        q.types.pieces.insert(n.clone(), *t);
    }
    for r in rooms {
        let e = &p.elements[*r];
        for (name, x) in l.lines.iter().flatten().flat_map(|x| x.pieces(&e.name)) {
            q.elements.push(Element {
                level: e.level.clone(),
                name,
                data: ElementData::Piece(x),
                arcs: Vec::new(),
            });
        }
    }
    q
}
