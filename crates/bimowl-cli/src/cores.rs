// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `core <model> <region> [--persons 8]`: a stair, a lift and a lobby on every storey of an empty core, as
//! lines of the model. Each way to lay them out is tried in memory; the one `check` has least against, with
//! the largest lobby, is told, or with `--write` written.

use crate::hints::{self, Lines};
use crate::mend::{self, GAP, Rect, SIDES, WIDE};
use crate::{flag, house, load};
use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{ElementData, Kind, Mm, Point2, Project};
use bimowl_geom::Geometry;
use std::process::ExitCode;

/// Room a lift takes beside and behind its car.
const BESIDE: Mm = 400.0;
const BEHIND: Mm = 350.0;
/// Before the doors of a lift and of a stair.
const LOBBY: Mm = 1500.0;
/// A rest beside the shaft one can use.
const STORE: Mm = 1400.0;

/// The cars one is likely to get: persons, along the door, into it. The maker has the last word.
const CARS: [(u32, Mm, Mm); 4] = [
    (8, 1200.0, 1500.0),
    (10, 1350.0, 1500.0),
    (13, 1600.0, 1500.0),
    (21, 1400.0, 2400.0),
];

/// A wall of the core.
#[derive(Clone, Default)]
struct Side {
    name: String,
    /// Where it starts, on the axis it runs along, and whether towards higher numbers.
    from: Mm,
    up: bool,
    /// Rooms beyond it on every storey: whether ways, and where along it they reach.
    rooms: Vec<(bool, Mm, Mm)>,
}

/// The core as the model has it.
struct Core {
    /// The flat roof the stair goes up to past the topmost of its storeys.
    out: Option<String>,
    name: String,
    /// On the lines of its walls.
    on: Rect,
    wall: String,
    thick: Mm,
    levels: Vec<String>,
    /// Lines of its `region`, and of its walls in each template that has them.
    region: (String, u32),
    walls: Vec<(String, u32)>,
    /// The one of them that stands on the last level of the model only.
    roof: Option<(String, u32)>,
    /// On each side the wall there, and what is beyond it on every storey.
    sides: [Side; 4],
}

/// What has to fit.
#[derive(Clone)]
struct Needs {
    flight: Mm,
    hole: Mm,
    car: (Mm, Mm),
    /// Lines of types the model lacks.
    types: Vec<String>,
    lift: String,
    door: String,
    door_wide: Mm,
    rail: String,
    stair: String,
}

/// One way to lay it out: the sides of the stair and of its landing.
struct Way {
    stair: usize,
    far: usize,
    /// The side the lobby has its door on.
    door: usize,
}

fn quoted_error(msg: &str, hint: &str) -> String {
    format!("bimowl core: {msg}\n  hint: {hint}")
}

/// Whether a line is a wall round the core.
fn round(l: &str, name: &str) -> bool {
    let all: Vec<&str> = l.split_whitespace().collect();
    l.trim_start().starts_with("wall ") && all.windows(2).any(|x| x == ["loop", name])
}

/// Walls round an empty core where the model has none: on each storey whose floor lies under all of it, but
/// the topmost level. Their lines go to the end of the file, as one block.
fn walled(path: &str, p: &Project, first: &Lines, entry: &str, name: &str) -> Option<Lines> {
    if first
        .texts()
        .values()
        .flat_map(|t| t.lines())
        .any(|l| round(l, name))
    {
        return None;
    }
    // the thinnest wall of concrete that does for a core
    let types =
        (p.types.wall.iter()).filter(|(_, t)| t.material == "concrete" && t.thickness >= 200.0);
    let wall = types
        .min_by(|a, b| a.1.thickness.total_cmp(&b.1.thickness))?
        .0;
    let end = first.len(entry)?;
    let on = |from: usize, to: usize| {
        let mut new = first.clone();
        let (a, b) = (&p.levels[from].name, &p.levels[to].name);
        let lines = [
            String::new(),
            format!("override {a}..{b}"),
            format!("  wall {wall} loop {name} as {name}"),
        ];
        new.add(entry, end, &lines);
        new
    };
    let top = p.levels.len().checked_sub(2)?;
    // on all of them, to see which have a floor there
    let mut m = hints::model(path, &on(0, top));
    let q = m.project.take()?;
    let g = m.geometry(&q);
    let floor = |l: &str| {
        let here = |k: Kind| (g.items.iter()).filter(move |i| i.kind == k && i.id.level() == l);
        let ours = here(Kind::Wall).filter(|i| {
            i.id.name()
                .strip_prefix(name)
                .is_some_and(|r| r.starts_with('.'))
        });
        let all: Vec<Point2> = ours.flat_map(mend::outline).collect();
        let Some(r) = Rect::of(&all) else {
            return false;
        };
        here(Kind::Slab)
            .any(|i| Rect::of(&mend::outline(i)).is_some_and(|s| s.wider(300.0).holds(&r)))
    };
    let with: Vec<usize> = (0..=top).filter(|i| floor(&p.levels[*i].name)).collect();
    let (from, to) = (*with.first()?, *with.last()?);
    (to > from && to - from + 1 == with.len()).then(|| on(from, to))
}

fn find(
    p: &Project,
    g: &Geometry,
    m: &load::Model,
    name: &str,
    lines: &Lines,
) -> Result<Core, String> {
    let texts = lines.texts();
    let line_of = |begins: &dyn Fn(&str) -> bool| {
        m.files.iter().find_map(|(f, _)| {
            let n = texts.get(f)?.lines().position(begins)?;
            Some((f.clone(), n as u32 + 1))
        })
    };
    let region = line_of(&|l| l.starts_with(&format!("region {name} "))).ok_or_else(|| {
        quoted_error(
            &format!("no region \"{name}\""),
            "region core within B/2 .. C/3: on the lines of the walls of the core",
        )
    })?;
    let mut walls: Vec<(String, u32)> = vec![];
    for (f, _) in &m.files {
        let Some(t) = texts.get(f) else { continue };
        let all = t.lines().enumerate().filter(|l| round(l.1, name));
        walls.extend(all.map(|l| (f.clone(), l.0 as u32 + 1)));
    }
    if walls.is_empty() {
        return Err(quoted_error(
            &format!("no walls stand round {name}"),
            &format!("in the template of its storeys: wall W20 loop {name} as {name}"),
        ));
    }
    let here = |i: &usize| {
        let (file, line, _) = &m.origins[*i];
        walls.iter().any(|w| w.0 == *file && w.1 == *line)
    };
    let own: Vec<usize> = (0..p.elements.len()).filter(here).collect();
    let all: Vec<_> = own
        .iter()
        .filter_map(|i| g.items.get(*i))
        .flat_map(mend::outline)
        .collect();
    let (Some(out), Some(first)) = (Rect::of(&all), own.first()) else {
        return Err(quoted_error(
            &format!("the walls of {name} stand on no level"),
            "use their template",
        ));
    };
    let ElementData::Wall(w) = &p.elements[*first].data else {
        return Err(quoted_error(
            "its walls are none",
            "wall W20 loop core as core",
        ));
    };
    let thick = p
        .types
        .wall
        .get(&w.wall_type)
        .map_or(200.0, |t| t.thickness);
    let on = out.wider(-thick / 2.0);
    let stands = |l: &&str| own.iter().any(|i| p.elements[*i].level == **l);
    let all = p.levels.iter().map(|l| l.name.as_str());
    let levels: Vec<String> = all.filter(stands).map(str::to_string).collect();
    if levels.len() < 2 {
        return Err(quoted_error(
            &format!("the walls of {name} stand on one level only"),
            "a stair and a lift need two at least",
        ));
    }
    let rect = |i: usize| g.items.get(i).and_then(|i| Rect::of(&mend::outline(i)));
    for (i, e) in p.elements.iter().enumerate() {
        let in_way = matches!(e.kind(), Kind::Stair | Kind::Space | Kind::Column)
            && levels.contains(&e.level);
        if in_way && rect(i).is_some_and(|r| on.wider(1.0).holds(&r)) {
            return Err(quoted_error(
                &format!("{name} is not empty: {} is in it", e.id()),
                "a stair that is there already: `bimowl stairs <model> --mend`",
            ));
        }
    }
    // its walls by side, and the rooms beyond them
    let near = on.wider(thick * 2.0);
    let ways = ["corridor", "hall", "lobby", "landing"];
    let sides = std::array::from_fn(|k| {
        let (_, x, up) = SIDES[k];
        let edge = |r: &Rect| {
            let ((a, b), _) = r.along(x);
            let ((c, d), _) = on.along(x);
            let at = if up { d } else { c };
            a < at && at < b && b - a < thick * 2.0
        };
        let wall = own
            .iter()
            .find(|i| p.elements[**i].level == levels[0] && rect(**i).is_some_and(|r| edge(&r)));
        let Some(i) = wall else {
            return Side::default();
        };
        let ElementData::Wall(w) = &p.elements[*i].data else {
            return Side::default();
        };
        let line = p.wall_track(&w.path);
        let (_, (lo, hi)) = on.along(x);
        let at = |q: Mm| {
            if x {
                Point2::new(0.0, q)
            } else {
                Point2::new(q, 0.0)
            }
        };
        let up_along = line
            .as_ref()
            .is_some_and(|l| l.local(at(hi)).0 > l.local(at(lo)).0);
        let beyond = |l: &str| -> Vec<(bool, Mm, Mm)> {
            let all = p.elements.iter().enumerate().filter(|(_, e)| e.level == l);
            all.filter_map(|(i, e)| {
                let ElementData::Space(s) = &e.data else {
                    return None;
                };
                let r = rect(i).filter(|r| !s.massing && near.meets(r))?;
                let ((a, b), (c, d)) = r.along(x);
                let ((e, f), _) = on.along(x);
                let over = if up { b > f + 1000.0 } else { a < e - 1000.0 };
                over.then_some((ways.contains(&s.usage.as_str()), c, d))
            })
            .collect()
        };
        let roomy = |l: &&String| {
            let mut all = p.elements.iter().filter(|e| e.level == **l);
            all.any(|e| matches!(&e.data, ElementData::Space(s) if !s.massing))
        };
        let mut rooms: Option<Vec<(bool, Mm, Mm)>> = None;
        for l in levels.iter().filter(roomy) {
            let here = beyond(l);
            let same = |r: &(bool, Mm, Mm)| {
                here.iter().find_map(|h| {
                    let (a, b) = (r.1.max(h.1), r.2.min(h.2));
                    (b > a).then_some((r.0 && h.0, a, b))
                })
            };
            rooms = Some(match &rooms {
                None => here.clone(),
                Some(r) => r.iter().filter_map(same).collect(),
            });
        }
        let rooms = rooms.unwrap_or_default();
        Side {
            name: p.elements[*i].name.clone(),
            from: if up_along { lo } else { hi },
            up: up_along,
            rooms,
        }
    });
    let last = p.levels.last().map(|l| l.name.as_str());
    let on_roof = |w: &(String, u32)| {
        let mut all = own
            .iter()
            .filter(|i| m.origins[**i].0 == w.0 && m.origins[**i].1 == w.1)
            .peekable();
        all.peek().is_some() && all.all(|i| Some(p.elements[*i].level.as_str()) == last)
    };
    let roof = walls.iter().find(|w| on_roof(w)).cloned();
    // where they stand in the files as they were
    let was = |w: (String, u32)| {
        let n = lines.first_line(&w.0, w.1 as usize);
        (w.0, n.map_or(w.1, |n| n as u32))
    };
    // a flat roof over the topmost of its storeys, with no walls of its own there
    let above = (p.levels.iter().position(|l| Some(&l.name) == levels.last()))
        .and_then(|i| p.levels.get(i + 1))
        .filter(|l| roof.is_none() && Some(l.name.as_str()) == last);
    let flat = |l: &&bimowl_core::model::Level| {
        let mut all = p.elements_on(&l.name).enumerate();
        all.any(|(_, e)| matches!(&e.data, ElementData::Slab(s) if !s.balcony && s.pitch.is_none()))
    };
    let out = above.filter(flat).map(|l| l.name.clone());
    Ok(Core {
        out,
        name: name.to_string(),
        on,
        wall: w.wall_type.clone(),
        thick,
        levels,
        region: was(region),
        roof: roof.map(was),
        walls: walls.into_iter().map(was).collect(),
        sides,
    })
}

fn needs(p: &Project, core: &Core, persons: u32) -> Needs {
    let least = |m: &str| {
        let of = p
            .rules
            .iter()
            .filter(|r| r.kind == Kind::Stair && r.measure == m);
        of.filter_map(|r| r.min).fold(0.0, f64::max)
    };
    let flight = WIDE.max(least("width"));
    let landing = flight.max(least("landing"));
    let z = |l: &str| p.level(l).map_or(0.0, |l| l.elevation);
    let all: Vec<&String> = core.levels.iter().chain(&core.out).collect();
    let rise = all
        .windows(2)
        .map(|w| z(w[1]) - z(w[0]))
        .fold(0.0, f64::max);
    let mut types = vec![];
    let lift = p.types.lift.iter().find(|t| t.1.persons >= persons);
    let (lift, car) = match lift {
        Some((n, t)) => (n.clone(), (t.width, t.depth)),
        None => {
            let (most, w, d) = *CARS.iter().find(|c| c.0 >= persons).unwrap_or(&CARS[3]);
            let doors =
                |t: &bimowl_core::model::DoorType| t.slides && (1000.0..1300.0).contains(&t.width);
            let door = p
                .types
                .door
                .iter()
                .find(|t| doors(t.1))
                .map(|t| t.0.clone());
            let door = door.unwrap_or_else(|| {
                types.push(
                    "type door L100 size 1000x2150 opens slide material steel   # of the lift"
                        .into(),
                );
                "L100".into()
            });
            types.push(format!(
                "type lift P{most} size {w:.0}x{d:.0} door {door} persons {most} speed 1.0"
            ));
            (format!("P{most}"), (w, d))
        }
    };
    let turns = |t: &bimowl_core::model::DoorType| {
        !t.slides && !t.hatch() && (1000.0..1200.0).contains(&t.width)
    };
    let door = p
        .types
        .door
        .iter()
        .find(|t| turns(t.1))
        .map(|t| t.0.clone());
    let door = door.unwrap_or_else(|| {
        types.push("type door D100 size 1000x2100".into());
        "D100".into()
    });
    let rail = p
        .types
        .railing
        .iter()
        .find(|r| r.1.height >= 1100.0)
        .map(|r| r.0.clone());
    let rail = rail.unwrap_or_else(|| {
        types.push("type railing R11 height 1100 infill bars material steel".into());
        "R11".into()
    });
    let stair = p
        .types
        .stair
        .keys()
        .next()
        .map_or(String::new(), |s| format!("{s} "));
    let door_wide = p.types.door.get(&door).map_or(1000.0, |t| t.width);
    let hole = mend::hole(rise, flight) - flight + landing;
    Needs {
        flight,
        hole,
        car,
        types,
        lift,
        door,
        door_wide,
        rail,
        stair,
    }
}

/// The storey it takes at least: along the stair, and across.
fn least(c: &Core, n: &Needs) -> (Mm, Mm) {
    let strip = 2.0 * n.flight + 2.0 * GAP;
    let along = n.hole + n.flight + GAP;
    let rest = (n.car.0 + BESIDE).max(LOBBY);
    let deep = n.car.1 + BEHIND + c.thick + LOBBY;
    (along.max(deep), strip + c.thick + rest)
}

/// A way as changes of the lines.
fn put(c: &Core, n: &Needs, w: &Way, first: &Lines, entry: &str) -> Option<(Lines, u8, Mm)> {
    let (_, x, up) = SIDES[w.far];
    let ((a, b), (p, q)) = c.on.along(x);
    let (deep, wide) = (b - a, q - p);
    let (least_deep, least_wide) = least(c, n);
    if deep - c.thick < least_deep || wide - c.thick < least_wide {
        return None;
    }
    let name = |s: &str| format!("{}-{s}", c.name);
    let side = |k: usize| SIDES[k].0.name();
    let from = SIDES.iter().position(|s| s.1 == x && s.2 != up)?;
    let inner = SIDES
        .iter()
        .position(|s| s.1 == SIDES[w.stair].1 && s.2 != SIDES[w.stair].2)?;
    let half = c.thick / 2.0;
    let strip = 2.0 * n.flight + 2.0 * GAP + c.thick;
    let hole = n.hole + c.thick;
    let back = ((n.car.1 + BEHIND + c.thick) / 50.0).ceil() * 50.0;
    let rest = wide - strip;
    let shaft = n.car.0 + BESIDE + c.thick;
    let store = rest - shaft - c.thick >= STORE;
    let (stairs, flight, floor) = (name("stairs"), name("flight"), name("floor"));
    let (beside, end, lift, lobby) = (name("rest"), name("back"), name("lift"), name("lobby"));
    let mut above = vec![
        format!("region {stairs} of {} {} {strip:.0}", c.name, side(w.stair)),
        format!(
            "region {flight} of {stairs} {} {hole:.0} inset {half:.0}   # the hole: two flights and a landing",
            side(w.far)
        ),
        format!(
            "region {floor} of {stairs} {} {:.0}",
            side(from),
            deep - hole
        ),
        format!("region {beside} of {} without {stairs}", c.name),
        format!("region {end} of {beside} {} {back:.0}", side(w.far)),
        format!("region {lobby} of {beside} without {end}"),
    ];
    match store {
        true => above.extend([
            format!("region {lift} of {end} {} {shaft:.0}", side(inner)),
            format!("region {} of {end} without {lift}", name("store")),
        ]),
        false => above.push(format!("region {lift} of {end}")),
    }
    let (low, top) = (c.levels.first()?, c.levels.last()?);
    above.push(format!(
        "shaft {lift} within {lift} levels {low}..{top} cars {} doors {}",
        n.lift,
        side(from)
    ));
    above.extend(n.types.iter().cloned());
    // the corners of an edge, as regions name them
    let corners = |r: &str, k: usize| {
        let (a, b) = match side(k) {
            "north" => ("nw", "ne"),
            "south" => ("sw", "se"),
            "east" => ("se", "ne"),
            _ => ("sw", "nw"),
        };
        format!("from {r}.{a} to {r}.{b}")
    };
    let turn = {
        // one goes up towards the landing; the second flight is on the side away from the core's wall
        let (_, _, right) = SIDES[inner];
        match (x, up == right) {
            (false, same) => {
                if same {
                    "right"
                } else {
                    "left"
                }
            }
            (true, same) => {
                if same {
                    "left"
                } else {
                    "right"
                }
            }
        }
    };
    let wall = &c.wall;
    let mut block = vec![
        format!(
            "  wall {wall} {} as {}",
            corners(&stairs, inner),
            name("side")
        ),
        format!("  wall {wall} {} as {}", corners(&end, from), name("front")),
        format!("  space stairs within {floor} as {stairs}"),
        format!("  space lobby within {lobby} as {lobby}"),
        format!(
            "  door {} between {lobby} and {stairs} into {stairs} as {}",
            n.door,
            name("stair-door")
        ),
        format!(
            "  stair {}width {:.0} within {flight} from {} turn {turn} railing {} both as {}",
            n.stair,
            n.flight,
            side(from),
            n.rail,
            name("stair")
        ),
        format!("  void within {flight} as {}", name("void")),
        format!("  railing {} round {flight} as {}", n.rail, name("guard")),
    ];
    // the door of the lobby: in the middle of its wall, where a room is beyond it
    let wall_of = &c.sides[w.door];
    let (lo, hi) = match w.door == from {
        // along the end of the core, beside the stair
        true if SIDES[inner].2 => (p + strip, q),
        true => (p, q - strip),
        false if up => (a, b - back),
        false => (a + back, b),
    };
    let middle = f64::midpoint(lo, hi);
    let wide = n.door_wide;
    let at = if wall_of.up {
        middle - wall_of.from
    } else {
        wall_of.from - middle
    } - wide / 2.0;
    let beyond = wall_of
        .rooms
        .iter()
        .find(|r| r.1 < middle - wide && middle + wide < r.2);
    block.push(format!(
        "  door {} in {} at {at:.0} into {lobby} as {}",
        n.door,
        wall_of.name,
        name("door")
    ));
    if store {
        let store = name("store");
        let other = SIDES
            .iter()
            .position(|s| s.1 == SIDES[inner].1 && s.2 != SIDES[inner].2)?;
        block.push(format!(
            "  wall {wall} {} as {}",
            corners(&lift, other),
            name("between")
        ));
        block.push(format!("  space store within {store} as {store}"));
        block.push(format!(
            "  door {} between {lobby} and {store} into {lobby} as {store}",
            n.door
        ));
    }
    let mut last = vec![
        format!("override {low}"),
        format!("  remove void {}", name("void")),
        format!("  remove railing {}", name("guard")),
    ];
    match &c.out {
        // up to the roof: its hole, and no edge open until the house stands over it
        Some(roof) => last.extend([
            format!("override {roof}"),
            format!("  void within {flight} as {}", name("void")),
            format!("  railing {} round {flight} as {}", n.rail, name("guard")),
        ]),
        None if c.roof.is_none() => last.extend([
            format!("override {top}"),
            format!("  remove stair {}", name("stair")),
        ]),
        None => {}
    }
    let mut new = first.clone();
    new.add(&c.region.0, c.region.1 as usize, &above);
    for (file, line) in &c.walls {
        // no stair goes up from the roof
        let roof = c
            .roof
            .as_ref()
            .is_some_and(|r| r.0 == *file && r.1 == *line);
        let stays = |l: &&String| !(roof && l.starts_with("  stair "));
        let block: Vec<String> = block.iter().filter(stays).cloned().collect();
        new.add(file, *line as usize, &block);
    }
    let end = new.len(entry)?;
    new.add(entry, end, &[vec![String::new()], last].concat());
    let free = (rest - c.thick) * (deep - back - c.thick);
    let to = beyond.map_or(0, |r| if r.0 { 2 } else { 1 });
    Some((new, to, free))
}

/// A way that holds.
struct Found {
    /// Warnings of the whole model.
    left: usize,
    lines: Lines,
    /// What the door of the lobby leads to: 0 nothing, 1 a room, 2 a way.
    to: u8,
    /// Of the lobby, mm2.
    free: Mm,
}

pub fn run(args: &[String]) -> ExitCode {
    let all = crate::positionals(args);
    let [path, name] = all[..] else {
        eprintln!(
            "bimowl core: needs a model and the region of its core\n  hint: bimowl core . core --persons 8 [--write]"
        );
        return ExitCode::from(2);
    };
    let persons = match flag(args, "--persons").map(str::parse::<u32>) {
        None => 8,
        Some(Ok(n)) if (1..=21).contains(&n) => n,
        Some(_) => {
            eprintln!("bimowl core: --persons is a number up to 21");
            return ExitCode::from(2);
        }
    };
    let read = load::model(path);
    let Some(p) = &read.project else {
        return read.fail();
    };
    let first = Lines::read(&read);
    let entry = load::entry(path);
    let with_walls = walled(path, p, &first, &entry, name);
    let base = with_walls.as_ref().unwrap_or(&first);
    let m = hints::model(path, base);
    let Some(p) = &m.project else { return m.fail() };
    let core = match find(p, &bimowl_geom::build(p), &m, name, base) {
        Ok(mut c) => {
            if args.iter().any(|a| a == "--no-roof") {
                c.out = None;
            }
            c
        }
        Err(e) => {
            println!("{e}");
            return ExitCode::from(1);
        }
    };
    let needs = needs(p, &core, persons);
    let Some(before) = hints::warnings(path, &first) else {
        return m.fail();
    };
    if with_walls.is_some() {
        println!(
            "core: no walls stood round {name}: walls {} come with it on {}..{}",
            core.wall,
            core.levels[0],
            core.levels[core.levels.len() - 1]
        );
    }
    // why a way that fits is none
    let mut wrong = None;
    let mut ways: Vec<(Lines, u8, Mm)> = vec![];
    for (far, side) in SIDES.iter().enumerate() {
        for stair in (0..4).filter(|s| SIDES[*s].1 != side.1) {
            // not behind the stair, and not behind the lift
            for door in (0..4).filter(|d| *d != far && *d != stair) {
                let way = Way { stair, far, door };
                ways.extend(put(&core, &needs, &way, base, &entry));
            }
        }
    }
    let texts: Vec<Lines> = ways.iter().map(|w| w.0.clone()).collect();
    let mut found: Vec<(Found, Vec<Diagnostic>)> = vec![];
    for ((lines, to, free), w) in ways.into_iter().zip(hints::all_warnings(path, &texts)) {
        let Some(w) = w else {
            wrong = wrong.or_else(|| hints::error(path, &lines));
            continue;
        };
        let way = Found {
            left: w.len(),
            lines,
            to,
            free,
        };
        found.push((way, w));
    }
    let rank = |f: &Found| (f.left, 2 - f.to, (-f.free) as i64);
    found.sort_by_key(|f| rank(&f.0));
    // the best of them with the hints that are exact put in
    let better = found.into_iter().take(3).map(|(f, w)| {
        let (lines, w) = hints::helped(path, f.lines, w, &before);
        Found {
            left: w.len(),
            lines,
            ..f
        }
    });
    let best = better.min_by_key(rank);
    let size = core.on.wider(-core.thick / 2.0).size();
    let (along, across) = least(&core, &needs);
    let asks = format!(
        "two flights of {:.0} up {} storeys, a lift for {persons} persons and a lobby need {along:.0} along the stair x {across:.0} between walls",
        needs.flight,
        core.levels.len() - 1
    );
    let Some(Found {
        left,
        lines,
        to,
        free,
    }) = best
    else {
        println!("core: {asks}; {name} has {:.0} x {:.0}", size.0, size.1);
        if let Some(w) = wrong {
            println!("no way to lay it out holds: {w}");
        }
        return ExitCode::from(1);
    };
    println!(
        "core: {asks}; {name} has {:.0} x {:.0}, the lobby gets {:.1} m2",
        size.0,
        size.1,
        free / 1e6
    );
    if to == 0 {
        println!(
            "core: no room is beyond the door of its lobby: rooms on every storey, or another place for it"
        );
    }
    if left > before.len() {
        println!(
            "core: `check` has {} warnings more with it",
            left - before.len()
        );
    }
    // over a stair that comes out on the roof
    let mut m = hints::model(path, &lines);
    let house = m.project.take().and_then(|p| {
        let g = m.geometry(&p);
        house::over(path, &p, &g, &lines, &entry)
    });
    let lines = match house {
        Some(Ok(h)) if h.warnings.len() <= left.max(before.len()) => {
            println!("core: {} (`--no-roof`: it ends below)", h.told);
            h.lines
        }
        Some(Ok(_)) => {
            println!(
                "core: no house over the stair: `check` has more against each place for its door"
            );
            lines
        }
        Some(Err(why)) => {
            println!("core: {why}");
            lines
        }
        None => lines,
    };
    hints::told(
        "core",
        path,
        &first,
        &lines,
        args.iter().any(|a| a == "--write"),
        "",
    )
}
