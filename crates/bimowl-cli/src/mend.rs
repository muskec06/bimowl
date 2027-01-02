// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `stairs <model> --mend`: a stair that is too steep, or starts right before a wall, as two flights and a
//! landing in the room its walls leave, with floor for its doors and steps; or that room made longer, where
//! nothing stands beside it. The answer is lines of the model.

use crate::edit::{Place, replace_all};
use crate::hints::{self, Lines};
use crate::load::{self, Model};
use crate::{house, lints};
use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{ElementData, Kind, Look, Mm, Point2, Project, Stair};
use bimowl_geom::{Geometry, Item, Profile};
use std::collections::BTreeMap;
use std::process::ExitCode;

/// A tread one walks well on.
const TREAD: Mm = 280.0;
/// Two flights side by side are no wider than people need, and no narrower.
pub const WIDE: Mm = 1200.0;
const LEAST: Mm = 1000.0;
/// Between a wall and the hole beside it.
pub const GAP: Mm = 50.0;
/// Farther than this from the stair a wall is not one of its room.
const FAR: Mm = 20_000.0;

/// A rectangle in plan.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub lo: Point2,
    pub hi: Point2,
}

impl Rect {
    pub fn of(q: &[Point2]) -> Option<Rect> {
        let mut all = q.iter();
        let a = *all.next()?;
        Some(all.fold(Rect { lo: a, hi: a }, |r, q| Rect {
            lo: Point2::new(r.lo.x.min(q.x), r.lo.y.min(q.y)),
            hi: Point2::new(r.hi.x.max(q.x), r.hi.y.max(q.y)),
        }))
    }

    /// The same seen along an axis: its ends on it, and across.
    pub fn along(&self, x: bool) -> ((Mm, Mm), (Mm, Mm)) {
        let (a, b) = ((self.lo.x, self.hi.x), (self.lo.y, self.hi.y));
        if x { (a, b) } else { (b, a) }
    }

    pub fn size(&self) -> (Mm, Mm) {
        (self.hi.x - self.lo.x, self.hi.y - self.lo.y)
    }

    /// Farther out on all sides.
    pub fn wider(&self, by: Mm) -> Rect {
        Rect {
            lo: Point2::new(self.lo.x - by, self.lo.y - by),
            hi: Point2::new(self.hi.x + by, self.hi.y + by),
        }
    }

    pub fn meets(&self, r: &Rect) -> bool {
        self.lo.x < r.hi.x && r.lo.x < self.hi.x && self.lo.y < r.hi.y && r.lo.y < self.hi.y
    }

    pub fn holds(&self, r: &Rect) -> bool {
        self.lo.x <= r.lo.x && r.hi.x <= self.hi.x && self.lo.y <= r.lo.y && r.hi.y <= self.hi.y
    }

    pub fn middle(&self) -> Point2 {
        let mid = |a: Mm, b: Mm| f64::midpoint(a, b);
        Point2::new(mid(self.lo.x, self.hi.x), mid(self.lo.y, self.hi.y))
    }
}

pub fn outline(i: &Item) -> Vec<Point2> {
    let of = |p: &Profile| match p {
        Profile::Polygon { outer, .. } => outer.clone(),
        Profile::Circle {
            center: c,
            radius: r,
        } => {
            vec![Point2::new(c.x - r, c.y - r), Point2::new(c.x + r, c.y + r)]
        }
    };
    i.solids.iter().flat_map(|s| of(&s.profile)).collect()
}

/// The four sides, each with whether it looks along x and whether towards higher numbers.
pub const SIDES: [(Look, bool, bool); 4] = [
    (Look::North, false, true),
    (Look::South, false, false),
    (Look::East, true, true),
    (Look::West, true, false),
];

/// The room of a stair: what is free between walls, and the wall on each side as an index of the elements.
pub struct Well {
    pub clear: Rect,
    pub walls: [usize; 4],
}

/// The nearest walls round a point of a level.
pub fn well(p: &Project, g: &Geometry, level: &str, at: Point2) -> Option<Well> {
    let mut walls = [0; 4];
    let mut clear = Rect { lo: at, hi: at };
    for (k, (_, x, up)) in SIDES.into_iter().enumerate() {
        let (q, across) = if x { (at.x, at.y) } else { (at.y, at.x) };
        let near = p.elements.iter().enumerate().filter_map(|(i, e)| {
            if e.level != level || e.kind() != Kind::Wall {
                return None;
            }
            let r = Rect::of(&outline(g.items.get(i)?))?;
            let ((a, b), (c, d)) = r.along(x);
            let face = if up { a } else { b };
            let off = if up { face - q } else { q - face };
            (c <= across && across <= d && (0.0..FAR).contains(&off)).then_some((off, i, face))
        });
        let (_, i, face) = near.min_by(|a, b| a.0.total_cmp(&b.0))?;
        walls[k] = i;
        match (x, up) {
            (true, true) => clear.hi.x = face,
            (true, false) => clear.lo.x = face,
            (false, true) => clear.hi.y = face,
            (false, false) => clear.lo.y = face,
        }
    }
    Some(Well { clear, walls })
}

/// How far the wall on a side can move out until something else stands there.
fn free(p: &Project, g: &Geometry, levels: &[String], w: &Well, side: usize, own: &[usize]) -> Mm {
    let (_, x, up) = SIDES[side];
    let ((a, b), (c, d)) = w.clear.along(x);
    let from = if up { b } else { a };
    let middle = w.clear.middle();
    let mut out = FAR;
    for (i, e) in p.elements.iter().enumerate() {
        let solid = matches!(
            e.kind(),
            Kind::Wall | Kind::Column | Kind::Space | Kind::Opening
        );
        if !solid || own.contains(&i) || !levels.contains(&e.level) {
            continue;
        }
        let Some(r) = g.items.get(i).and_then(|i| Rect::of(&outline(i))) else {
            continue;
        };
        let inside =
            r.lo.x < middle.x && middle.x < r.hi.x && r.lo.y < middle.y && middle.y < r.hi.y;
        // the room that holds the stair may hold more of it; its own hole goes with it
        if matches!(e.kind(), Kind::Space | Kind::Opening) && inside {
            continue;
        }
        let ((ra, rb), (rc, rd)) = r.along(x);
        if rd <= c + 1.0 || rc >= d - 1.0 {
            continue;
        }
        let off = if up { ra - from } else { from - rb };
        let past = if up { rb > from + 1.0 } else { ra < from - 1.0 };
        if past {
            out = out.min(off.max(0.0));
        }
    }
    out
}

/// A way to put the stair right.
#[derive(Debug, Clone, PartialEq)]
struct Plan {
    /// Where the landing is: one steps on from the other side.
    far: usize,
    width: Mm,
    /// Length of the hole.
    long: Mm,
    /// How far the wall there has to move out.
    more: Mm,
}

/// What one needs, whatever the room: the hole, and floor before it.
pub fn hole(rise: Mm, width: Mm) -> Mm {
    let risers = Stair::risers(rise, Stair::MAX_RISER);
    let treads = Stair::first(risers).max(2) - 1;
    treads as Mm * TREAD + width
}

/// The best place in a well: the one that moves its wall least. `doors`: on each side how far from the low
/// end a door begins and ends.
fn planned(
    clear: &Rect,
    doors: &[(usize, Mm, Mm)],
    free: [Mm; 4],
    (rise, width): (Mm, Mm),
) -> Option<Plan> {
    let long = hole(rise, width);
    let all = SIDES.iter().enumerate().filter_map(|(k, (_, x, up))| {
        let ((a, b), (c, d)) = clear.along(*x);
        if d - c < 2.0 * width + 2.0 * GAP {
            return None;
        }
        // the floor one comes to has all doors on it, and a door in the far wall leads to none
        let mut floor = width;
        for (side, from, to) in doors {
            let (_, sx, _) = SIDES[*side];
            if *side == k {
                return None;
            }
            if sx != *x {
                floor = floor.max(if *up { to - a } else { b - from } + 100.0);
            }
        }
        let more = (floor + long + GAP - (b - a)).max(0.0);
        let more = (more / 50.0).ceil() * 50.0;
        (more <= free[k]).then_some(Plan {
            far: k,
            width,
            long,
            more,
        })
    });
    all.min_by(|a, b| a.more.total_cmp(&b.more))
}

/// An anchor as it is written, moved: `C/2+(350,1200)`.
fn moved(text: &str, dx: Mm, dy: Mm) -> Option<String> {
    let (at, by) = match text.split_once("+(") {
        None => (text, (0.0, 0.0)),
        Some((at, by)) => {
            let (x, y) = by.strip_suffix(')')?.split_once(',')?;
            (
                at,
                (x.trim().parse::<f64>().ok()?, y.trim().parse::<f64>().ok()?),
            )
        }
    };
    let (x, y) = (by.0 + dx, by.1 + dy);
    at.contains('/').then(|| match (x, y) {
        (0.0, 0.0) => at.to_string(),
        _ => format!("{at}+({x},{y})"),
    })
}

/// A line of the model with the number after a word made larger.
fn number_after(line: &str, word: &str, more: Mm) -> Option<String> {
    let key = format!(" {word} ");
    let at = line.find(&key)? + key.len();
    let rest = &line[at..];
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    let n: f64 = rest[..end].parse().ok()?;
    Some(format!("{}{}{}", &line[..at], n + more, &rest[end..]))
}

/// One stair of the model as it is written: its line, and the levels it stands on.
struct Written {
    first: usize,
    at: (String, u32),
    levels: Vec<String>,
    rise: Mm,
}

fn stairs(p: &Project, origins: &[(String, u32, u32)]) -> Vec<Written> {
    let mut all: BTreeMap<(String, u32), Written> = BTreeMap::new();
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Stair(s) = &e.data else {
            continue;
        };
        let at = (origins[i].0.clone(), origins[i].1);
        let z = |l: &str| p.level(l).map_or(0.0, |l| l.elevation);
        let rise = z(&s.to_level) - z(&e.level);
        let w = all.entry(at.clone()).or_insert(Written {
            first: i,
            at,
            levels: vec![],
            rise: 0.0,
        });
        w.levels.push(e.level.clone());
        w.rise = w.rise.max(rise);
    }
    all.into_values().collect()
}

/// The lines that put one stair right, as places of `edit`; what is told of it.
struct Mend {
    told: String,
    places: Vec<Place>,
}

fn mend(
    p: &Project,
    g: &Geometry,
    origins: &[(String, u32, u32)],
    w: &Written,
    files: &[String],
) -> Option<Mend> {
    let e = &p.elements[w.first];
    let ElementData::Stair(s) = &e.data else {
        return None;
    };
    let middle = Rect::of(&outline(g.items.get(w.first)?))?.middle();
    let id = e.id();
    let head = format!("{}:{} {id}", w.at.0, w.at.1);
    let need = |width: Mm| (2.0 * width + 2.0 * GAP, hole(w.rise, width) + width + GAP);
    let widths: Vec<Mm> = [s.width.max(WIDE), s.width.max(LEAST), LEAST].to_vec();
    let storey = format!("a storey of {:.0}", w.rise);
    let bare = |why: String| {
        let (a, b) = need(widths[0]);
        let (c, d) = need(LEAST);
        Some(Mend {
            told: format!(
                "{head}: two flights and a landing for {storey} need {a:.0} x {b:.0} between walls, {c:.0} x {d:.0} at least; {why}"
            ),
            places: vec![],
        })
    };
    let Some(well) = well(p, g, &e.level, middle) else {
        return bare("no walls stand round it: give it a region of that size".into());
    };
    let (wide, deep) = well.clear.size();
    // walls of the same lines, on all levels
    let lines: Vec<(&str, u32)> = well
        .walls
        .iter()
        .map(|i| (origins[*i].0.as_str(), origins[*i].1))
        .collect();
    let own: Vec<usize> = (0..p.elements.len())
        .filter(|i| lines.contains(&(origins[*i].0.as_str(), origins[*i].1)))
        .collect();
    let loops = lines.iter().all(|l| *l == lines[0]);
    let mut levels = w.levels.clone();
    levels.extend(
        p.elements[w.first + 1..]
            .iter()
            .filter_map(|x| match &x.data {
                ElementData::Stair(s) => Some(s.to_level.clone()),
                _ => None,
            }),
    );
    let free: [Mm; 4] = std::array::from_fn(|k| match loops {
        true => free(p, g, &levels, &well, k, &own),
        false => 0.0,
    });
    // doors in the walls of the well, on every level
    let mut doors: Vec<(usize, Mm, Mm)> = vec![];
    let mut lines_of_doors: BTreeMap<(String, u32), usize> = BTreeMap::new();
    for (i, d) in p.elements.iter().enumerate() {
        let ElementData::Door(door) = &d.data else {
            continue;
        };
        let wall = |k: &usize| {
            own.iter().any(|o| {
                p.elements[*o].level == d.level
                    && p.elements[*o].name == door.wall
                    && p.elements[*o].name == p.elements[well.walls[*k]].name
            })
        };
        let Some(k) = (0..4).find(wall) else { continue };
        let Some(r) = g.items.get(i).and_then(|i| Rect::of(&outline(i))) else {
            continue;
        };
        let (_, (a, b)) = r.along(SIDES[k].1);
        doors.push((k, a, b));
        lines_of_doors.insert((origins[i].0.clone(), origins[i].1), k);
    }
    let plan = widths
        .iter()
        .find_map(|v| planned(&well.clear, &doors, free, (w.rise, *v)));
    let Some(plan) = plan else {
        return bare(format!(
            "its walls leave {wide:.0} x {deep:.0}, and there is no place beside them"
        ));
    };
    let places = written(p, g, origins, (w, files), &well, &plan, &lines_of_doors);
    let side = SIDES[plan.far].0.name();
    let walls = match plan.more > 0.0 {
        true => format!(
            "its walls go {:.0} further {side}, where nothing stands",
            plan.more
        ),
        false => "in the walls it has".to_string(),
    };
    let told = format!(
        "{head}: two flights of {:.0} and a landing for {storey}, {walls}; its walls leave {wide:.0} x {deep:.0} now",
        plan.width
    );
    match places {
        Some(places) => Some(Mend { told, places }),
        None => bare(format!(
            "{told}: its walls are not a `loop` of four grid points, move them by hand"
        )),
    }
}

/// A plan as lines of the model.
fn written(
    p: &Project,
    g: &Geometry,
    origins: &[(String, u32, u32)],
    (w, files): (&Written, &[String]),
    well: &Well,
    plan: &Plan,
    doors: &BTreeMap<(String, u32), usize>,
) -> Option<Vec<Place>> {
    let text = |file: &str, line: u32| -> Option<String> {
        let all = std::fs::read_to_string(file).ok()?;
        all.lines().nth(line as usize - 1).map(str::to_string)
    };
    let place = |file: &str, line: u32, new: String| -> Option<Place> {
        Some(Place {
            file: file.to_string(),
            line: line as usize,
            old: text(file, line)?,
            new,
        })
    };
    let e = &p.elements[w.first];
    let ElementData::Stair(s) = &e.data else {
        return None;
    };
    // the walls: a loop by four grid points
    let (file, line) = (&origins[well.walls[0]].0, origins[well.walls[0]].1);
    let old = text(file, line)?;
    let words: Vec<&str> = old.split_whitespace().collect();
    let from = words.iter().position(|x| *x == "loop")? + 1;
    let corners = words.get(from..from + 4)?;
    if words.get(from + 4).is_some_and(|x| x.contains('/'))
        || corners.iter().any(|c| !c.contains('/'))
    {
        return None;
    }
    let names: Vec<&str> = well
        .walls
        .iter()
        .map(|i| p.elements[*i].name.as_str())
        .collect();
    let (_, x, up) = SIDES[plan.far];
    let by = if up { plan.more } else { -plan.more };
    // wall n of a loop goes from corner n to the next
    let n: usize = names[plan.far].rsplit_once('.')?.1.parse().ok()?;
    let both = [n - 1, n % 4];
    let mut at: Vec<String> = corners.iter().map(ToString::to_string).collect();
    for k in both {
        at[k] = moved(&at[k], if x { by } else { 0.0 }, if x { 0.0 } else { by })?;
    }
    let mut out = vec![];
    if plan.more > 0.0 {
        let mut new = old.clone();
        for (k, c) in corners.iter().enumerate() {
            new = new.replacen(c, &format!("\u{1}{k}"), 1);
        }
        for (k, c) in at.iter().enumerate() {
            new = new.replacen(&format!("\u{1}{k}"), c, 1);
        }
        out.push(place(file, line, new)?);
        // doors in a wall that begins at a corner that moves keep their place
        for ((f, l), side) in doors {
            let m: usize = names[*side].rsplit_once('.')?.1.parse().ok()?;
            if both.contains(&(m - 1)) && *side != plan.far {
                let t = text(f, *l)?;
                out.push(place(f, *l, number_after(&t, "at", plan.more)?)?);
            }
        }
    }
    // the hole in a corner of the well, by regions over the block of the stair
    let thick = match &p.elements[well.walls[0]].data {
        ElementData::Wall(x) => p.types.wall.get(&x.wall_type)?.thickness,
        _ => return None,
    };
    let all: Vec<Point2> = corner_points(p, &at)?;
    let low = (0..4).min_by(|a, b| (all[*a].x + all[*a].y).total_cmp(&(all[*b].x + all[*b].y)))?;
    let high = (low + 2) % 4;
    let free_name = |want: &str| {
        let taken = |n: &str| {
            let head = format!("region {n} ");
            let mut all = files.iter().filter_map(|f| std::fs::read_to_string(f).ok());
            all.any(|t| t.lines().any(|l| l.starts_with(&head)))
        };
        match taken(want) {
            false => want.to_string(),
            true => format!("{}-{want}", e.name.replace('.', "-")),
        }
    };
    let (room, flight) = (free_name("well"), free_name("flight"));
    let cross = if x { "south" } else { "west" };
    let far = SIDES[plan.far].0.name();
    let inset = (thick / 2.0 + GAP).round();
    let mut above = vec![
        format!(
            "region {room} within {} .. {} inset {inset}   # between the walls of the stair",
            at[low], at[high]
        ),
        format!(
            "region {flight} of {room} {far} {:.0} {cross} {:.0}   # its hole: two flights and a landing",
            plan.long,
            2.0 * plan.width
        ),
    ];
    let rail = p
        .types
        .railing
        .iter()
        .find(|r| r.1.height >= 1000.0)
        .map(|r| r.0.clone());
    let rail = rail.unwrap_or_else(|| {
        above.push("type railing R11 height 1100 infill bars material steel".into());
        "R11".into()
    });
    let (sf, sl) = (&w.at.0, w.at.1);
    let src = std::fs::read_to_string(sf).ok()?;
    let head = src
        .lines()
        .take(sl as usize)
        .enumerate()
        .filter(|(_, l)| l.starts_with("template ") || l.starts_with("override "));
    let (k, block) = head.last()?;
    above.push(block.to_string());
    out.push(place(sf, k as u32 + 1, above.join("\n"))?);
    // one steps on from the other side; the first flight is by the wall
    let from = SIDES.iter().find(|q| q.1 == x && q.2 != up)?.0.name();
    let turn = match (x, up) {
        (false, true) | (true, false) => "right",
        _ => "left",
    };
    let kind = match s.stair_type.is_empty() {
        true => String::new(),
        false => format!("{} ", s.stair_type),
    };
    let mut lines = vec![format!(
        "  stair {kind}width {:.0} within {flight} from {from} turn {turn} railing {rail} both as {}",
        plan.width, e.name
    )];
    // its hole
    let middle = Rect::of(&outline(g.items.get(w.first)?))?.middle();
    let holes = p.elements.iter().enumerate().filter(|(i, h)| {
        h.kind() == Kind::Opening
            && g.items
                .get(*i)
                .and_then(|i| Rect::of(&outline(i)))
                .is_some_and(|r| {
                    r.lo.x < middle.x && middle.x < r.hi.x && r.lo.y < middle.y && middle.y < r.hi.y
                })
    });
    // one line each, in the floors and in the roof
    let mut lines_of_holes: BTreeMap<(String, u32), String> = BTreeMap::new();
    for (i, h) in holes {
        let (f, l, _) = &origins[i];
        if text(f, *l).is_some_and(|t| t.trim_start().starts_with("void")) {
            lines_of_holes.insert((f.clone(), *l), h.name.clone());
        }
    }
    let guard = format!("  railing {rail} round {flight} as {}-guard", e.name);
    if lines_of_holes.is_empty() {
        let void = format!("  void within {flight} as {}-void", e.name);
        lines.extend([void, guard.clone()]);
    }
    for ((f, l), name) in &lines_of_holes {
        let new = format!("  void within {flight} as {name}\n{guard}");
        out.push(place(f, *l, new)?);
    }
    out.push(place(sf, sl, lines.join("\n"))?);
    Some(out)
}

/// Where grid points written in a line are.
fn corner_points(p: &Project, all: &[String]) -> Option<Vec<Point2>> {
    use bimowl_core::model::{Anchor, GridRef};
    all.iter()
        .map(|t| {
            let (at, by) = t.split_once("+(").unwrap_or((t, "0,0)"));
            let (gx, gy) = at.split_once('/')?;
            let (x, y) = by.strip_suffix(')')?.split_once(',')?;
            let r = GridRef {
                x: gx.into(),
                y: gy.into(),
            };
            let a = Anchor::at(r).offset(x.trim().parse().ok()?, y.trim().parse().ok()?);
            p.grid.resolve(&a)
        })
        .collect()
}

/// For each stair that is warned of: what is told of it, and the lines that mend it.
pub fn proposed(
    p: &Project,
    g: &Geometry,
    m: &Model,
    warned: &[Diagnostic],
) -> Vec<(String, Vec<Place>)> {
    let of_stairs = |d: &&Diagnostic| ["W0566", "W0568"].contains(&d.code);
    let bad: Vec<(&str, u32)> = (warned.iter().filter(of_stairs))
        .map(|d| (d.file.as_str(), d.line))
        .collect();
    let files: Vec<String> = m.files.iter().map(|f| f.0.clone()).collect();
    let mut all = stairs(p, &m.origins);
    all.retain(|w| bad.contains(&(w.at.0.as_str(), w.at.1)));
    let of = |w: &Written| match mend(p, g, &m.origins, w, &files) {
        Some(m) => (m.told, m.places),
        None => {
            let (file, line) = &w.at;
            (
                format!("{file}:{line} not understood: is it in a room of walls?"),
                vec![],
            )
        }
    };
    all.iter().map(of).collect()
}

pub fn run(path: &str, write: bool) -> ExitCode {
    let Some((p, g, m)) = load::load_all(path, false) else {
        return ExitCode::from(1);
    };
    let all = proposed(&p, &g, &m, &lints(&p, &g, &m.origins));
    if all.is_empty() {
        // none is too steep or too narrow: what is left is the rain
        let (first, entry) = (Lines::read(&m), load::entry(path));
        match house::over(path, &p, &g, &first, &entry) {
            Some(Ok(h)) => {
                println!("stairs: {}", h.told);
                let before = hints::warnings(path, &first).map_or(0, |w| w.len());
                if h.warnings.len() > before {
                    let more = h.warnings.len() - before;
                    println!("stairs: `check` has {more} warnings more with it");
                }
                return hints::told("stairs", path, &first, &h.lines, write, "");
            }
            Some(Err(why)) => println!("stairs: {why}"),
            None => {}
        }
        let n = stairs(&p, &m.origins).len();
        println!("stairs: {n} in the model, none too steep and all with floor before their steps");
        return ExitCode::SUCCESS;
    }
    let mut places = vec![];
    for (told, more) in all {
        println!("{told}");
        places.extend(more);
    }
    if places.is_empty() {
        return ExitCode::from(1);
    }
    if write {
        return replace_all(&places, path);
    }
    for q in &places {
        println!("{}:{}: {}", q.file, q.line, q.old);
        q.new.lines().for_each(|l| println!("  -> {l}"));
    }
    println!(
        "stairs: {} lines to change, not written; --write puts them in and runs check",
        places.len()
    );
    ExitCode::SUCCESS
}
