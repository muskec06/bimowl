// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl light`: how bright the lights of a room make it.

use crate::load;
use bimowl_core::model::{ElementData, Point2, Project};
use bimowl_light::{KEPT, Room, TABLE, USUAL};
use std::process::ExitCode;

/// So many rooms of a level are told one by one.
const SHOWN: usize = 12;

/// `note: PANEL makes house.wc 412 lx bright, 100 were asked for: one of 1000 lm would do`
fn too_strong(p: &Project, g: &bimowl_geom::Geometry, rooms: &[Room]) -> Vec<String> {
    let all = bimowl_light::strong(p, g, rooms);
    let one = |s: &bimowl_light::Strong| {
        let r = &rooms[s.at];
        let lamp = s.lamp.as_deref().unwrap_or("its lamp");
        let name = &p.elements[r.room].name;
        let does = match s.enough > 0.0 {
            true => format!("lamps of {:.0} lm would do", s.enough),
            false => "its other lamps are enough".into(),
        };
        format!(
            "note: {lamp} makes {name} {:.0} lx bright, {} were asked for: {does}, on a `points {name}` line of its own",
            r.lux(),
            s.asked
        )
    };
    all.iter().map(one).collect()
}

/// What the numbers rest on.
const NOTE: &str = "note: the mean at the height of a table, by light that goes from surface to surface; no daylight, furniture, floor lamps or glare; what a room needs is for you to say (--lux)";

fn usage(p: &Project, r: &Room) -> String {
    match &p.elements[r.room].data {
        ElementData::Space(s) => s.usage.clone(),
        _ => String::new(),
    }
}

/// `house.living (living, 32.4 m2, 2640 high): 3 lights, 4500 lm, 78 lx`
fn line(p: &Project, r: &Room, wanted: Option<f64>) -> String {
    let lights = match r.lights {
        1 => "1 light".to_string(),
        n => format!("{n} lights"),
    };
    let lit = match (r.line > 0.0, r.up > 0.0) {
        (false, _) => String::new(),
        (_, true) => format!(" and {:.1} m of lit border", r.line),
        _ => " and a lit border (not counted, `type lamp cove` says what a metre gives)".into(),
    };
    let watts = r.watts.map_or(String::new(), |w| {
        format!(", {w:.0} W ({:.1} per m2)", w / r.shape.area)
    });
    let takes = wanted.map_or(String::new(), |lux| {
        let more = r.lacks(lux);
        match more > 0.0 {
            true => format!("; {lux} lx take {more:.0} lm more"),
            false => format!("; {lux} lx are there"),
        }
    });
    format!(
        "{} ({}, {:.1} m2, {:.0} high): {lights}{lit}, {:.0} lm{watts}, {:.0} lx{takes}",
        p.elements[r.room].name,
        usage(p, r),
        r.shape.area,
        r.shape.over + TABLE,
        r.lumens + r.up,
        r.lux()
    )
}

fn json(p: &Project, rooms: &[Room]) -> String {
    let one = |r: &Room| {
        let [c, w, f] = r.shape.back;
        format!(
            "{{\"room\":\"{}\",\"area\":{:.3},\"over\":{:.0},\"back\":[{c:.3},{w:.3},{f:.3}],\"used\":[{:.4},{:.4}],\"lights\":{},\"line\":{:.3},\"lumens\":[{:.0},{:.0}],\"watts\":{},\"lux\":{:.1}}}",
            p.elements[r.room].id(),
            r.shape.area,
            r.shape.over,
            r.shape.used,
            r.shape.used_up,
            r.lights,
            r.line,
            r.lumens,
            r.up,
            r.watts.map_or("null".into(), |w| format!("{w:.1}")),
            r.lux()
        )
    };
    let all: Vec<String> = rooms.iter().map(one).collect();
    format!("{{\"rooms\":[{}],\"kept\":{KEPT}}}", all.join(",\n"))
}

/// The list of lamps: what hangs where, and what all of them take.
fn list(p: &Project, g: &bimowl_geom::Geometry, as_json: bool) {
    let all = bimowl_light::list(p, g);
    let name = |e: &bimowl_light::Entry| e.name.clone().unwrap_or_else(|| "no type".into());
    if as_json {
        let one = |e: &bimowl_light::Entry| {
            let rooms = e.rooms.iter();
            let rooms = rooms.map(|r| format!("\"{}\":{}", p.elements[r.0].id(), r.1));
            let rooms = rooms.collect::<Vec<_>>().join(",");
            let own = e.lamp.map_or(String::new(), |l| {
                format!(
                    ",\"shape\":\"{}\",\"size\":{},\"lumens\":{},\"watts\":{}",
                    l.shape, l.size, l.lumens, l.watts
                )
            });
            format!(
                "{{\"lamp\":\"{}\",\"count\":{},\"metres\":{:.3}{own},\"rooms\":{{{rooms}}}}}",
                name(e),
                e.count,
                e.metres
            )
        };
        let all: Vec<String> = all.iter().map(one).collect();
        println!("[{}]", all.join(",\n"));
        return;
    }
    let count: u32 = all.iter().map(|e| e.count).sum();
    let watts: f64 = all
        .iter()
        .filter_map(|e| Some(e.lamp?.watts * e.many()))
        .sum();
    let types = all.iter().filter(|e| e.lamp.is_some()).count();
    println!("{}: {count} lamps, {types} types, {watts:.0} W", p.name);
    for e in &all {
        let many = match e.metres > 0.0 {
            true => format!("{:.1} m", e.metres),
            false => e.count.to_string(),
        };
        let own = match e.lamp {
            Some(l) if e.metres > 0.0 => {
                format!(" ({} lm and {} W a metre)", l.lumens, l.watts)
            }
            Some(l) => format!(" ({} {}, {} lm, {} W)", l.shape, l.size, l.lumens, l.watts),
            None => " (`type lamp light lumens … watts …` says what they are)".into(),
        };
        let takes = e
            .lamp
            .map_or(String::new(), |l| format!(", {:.0} W", l.watts * e.many()));
        let some = e.rooms.iter().take(SHOWN).map(|r| {
            let room = p.elements[r.0].id().to_string();
            let room = room.replace("/space/", " ");
            match r.1 {
                0 => room,
                n => format!("{room} {n}"),
            }
        });
        let mut rooms: Vec<String> = some.collect();
        match e.rooms.len() - rooms.len() {
            0 => {}
            1 => rooms.push("and 1 room more".into()),
            n => rooms.push(format!("and {n} rooms more")),
        }
        println!("  {}{own}: {many}{takes}: {}", name(e), rooms.join(", "));
    }
}

/// So many columns a map of a room has at most.
const ACROSS: usize = 14;

/// What the numbers of places rest on.
const PLACES: &str = "note: lux at the height of a table, after some years, 500 mm and more from walls; no daylight, furniture or light through doors";

/// What the number of glare is.
pub const GLARE: &str = "; glare: the rating of the CIE (UGR, by its formula) for the worst of the seats before the middle of the walls, less is better, to compare lamps and not a proof";

/// `, glare 17` where it is known.
pub fn glare(g: Option<f64>) -> String {
    g.map_or(String::new(), |g| format!(", glare {g:.1}"))
}

fn field_line(p: &Project, f: &bimowl_lux::Field) -> String {
    let usage = match &p.elements[f.room].data {
        ElementData::Space(s) => s.usage.as_str(),
        _ => "",
    };
    format!(
        "{} ({usage}): {:.0} least, {:.0} mean, {:.0} most, {:.2} even{}",
        p.elements[f.room].name,
        f.least(),
        f.mean(),
        f.most(),
        f.even(),
        glare(f.glare)
    )
}

/// Whether a room goes by this word: its name, the last part of it, with its level, or its id.
pub(crate) fn called(p: &Project, i: usize, word: &str) -> bool {
    let e = &p.elements[i];
    let last = e.name.rsplit('.').next();
    e.name == word
        || last == Some(word)
        || e.id().to_string() == word
        || format!("{}/{}", e.level, e.name) == word
}

/// The corner of a room in the south-west, from which its map counts.
pub(crate) fn corner(p: &Project, g: &bimowl_geom::Geometry, room: usize) -> Point2 {
    let ring = bimowl_geom::furniture::clear(p, &g.items, &g.items[room]);
    let low = |v: fn(&Point2) -> f64| ring.iter().map(v).fold(f64::INFINITY, f64::min);
    Point2::new(low(|q| q.x), low(|q| q.y))
}

/// The numbers where they are, north above; every second or third place of a large room.
pub(crate) fn map(
    points: &[(Point2, f64)],
    step: f64,
    corner: Point2,
    digits: usize,
) -> Vec<String> {
    let place = |v: f64| (v / step).round() as i64;
    let Some((first, _)) = points.first() else {
        return Vec::new();
    };
    let at: Vec<(i64, i64, f64)> = (points.iter())
        .map(|(q, v)| (place(q.x - first.x), place(q.y - first.y), *v))
        .collect();
    let range = |g: fn(&(i64, i64, f64)) -> i64| {
        let all = at.iter().map(g);
        all.fold((i64::MAX, i64::MIN), |r, v| (r.0.min(v), r.1.max(v)))
    };
    let (xs, ys) = (range(|a| a.0), range(|a| a.1));
    let wide = (xs.1 - xs.0).max(ys.1 - ys.0) as usize + 1;
    let every = wide.div_ceil(ACROSS);
    let from = |k: i64, first: f64, corner: f64| first + k as f64 * step - corner;
    let cols: Vec<i64> = (xs.0..=xs.1).step_by(every).collect();
    let rows: Vec<i64> = (ys.0..=ys.1).step_by(every).collect();
    let head = cols
        .iter()
        .map(|k| format!("{:>6.0}", from(*k, first.x, corner.x)));
    let mut out = vec![format!("  from west {}", head.collect::<String>())];
    for y in rows.iter().rev() {
        let one = |x: &i64| match at.iter().find(|a| (a.0, a.1) == (*x, *y)) {
            Some(a) => format!("{:>6.digits$}", a.2),
            None => format!("{:>6}", "."),
        };
        let line: String = cols.iter().map(one).collect();
        let south = from(*y, first.y, corner.y);
        let word = if y == &rows[rows.len() - 1] {
            "south"
        } else {
            ""
        };
        out.push(format!("  {word:<5}{south:>5.0} {line}"));
    }
    out
}

/// `--points [room]`: how bright it is from place to place.
pub fn points(path: &str, room: Option<&str>, as_json: bool) -> ExitCode {
    let mut m = load::model(path);
    let Some(p) = m.project.take() else {
        return m.fail();
    };
    let g = m.geometry(&p);
    let all = bimowl_lux::fields(&p, &g, |i| room.is_none_or(|r| called(&p, i, r)));
    if as_json {
        let one = |f: &bimowl_lux::Field| {
            let at = |x: &(bimowl_core::model::Point2, f64)| {
                format!("[{:.0},{:.0},{:.1}]", x.0.x, x.0.y, x.1)
            };
            let at: Vec<String> = f.points.iter().map(at).collect();
            format!(
                "{{\"room\":\"{}\",\"least\":{:.1},\"mean\":{:.1},\"most\":{:.1},\"even\":{:.3},\"glare\":{},\"step\":{:.0},\"points\":[{}]}}",
                p.elements[f.room].id(),
                f.least(),
                f.mean(),
                f.most(),
                f.even(),
                f.glare.map_or("null".into(), |g| format!("{g:.1}")),
                f.step,
                at.join(",")
            )
        };
        let all: Vec<String> = all.iter().map(one).collect();
        println!("{{\"rooms\":[{}]}}", all.join(",\n"));
        return ExitCode::SUCCESS;
    }
    if all.is_empty() {
        let which = room.map_or("no room".into(), |r| format!("no room {r}"));
        println!(
            "light: {which} with a light in it\n  hint: `bimowl light {path}` lists those that have one"
        );
        return ExitCode::from(u8::from(room.is_some()));
    }
    println!("{}: lux from place to place", p.name);
    for l in &p.levels {
        let here = |f: &&bimowl_lux::Field| p.elements[f.room].level == l.name;
        let mut here: Vec<&bimowl_lux::Field> = all.iter().filter(here).collect();
        if here.is_empty() {
            continue;
        }
        println!("{}", l.name);
        // the least even come first where not all are told
        let n = here.len();
        if n > SHOWN {
            here.sort_by(|a, b| a.even().total_cmp(&b.even()));
        }
        for f in here.iter().take(SHOWN) {
            println!("  {}", field_line(&p, f));
            if room.is_some() && all.len() == 1 {
                for row in map(&f.points, f.step, corner(&p, &g, f.room), 0) {
                    println!("  {row}");
                }
            }
        }
        if n > SHOWN {
            println!("  and {} more, all more even", n - SHOWN);
        }
    }
    let (plain, lamps) = (all.iter()).fold((0, 0), |s, f| (s.0 + f.plain, s.1 + f.lamps));
    let who = match plain {
        0 => String::new(),
        n if n == lamps => "; lamps without a file shine by the cosine".into(),
        n => format!("; {n} of {lamps} lamps have no file and shine by the cosine"),
    };
    let glare = if all.iter().any(|f| f.glare.is_some()) {
        GLARE
    } else {
        ""
    };
    println!("{PLACES}{who}{glare}");
    ExitCode::SUCCESS
}

/// `--file lamps/spot.ies [-o spot.svg]`: what the file of a maker holds, and its light by angle as a picture.
pub fn file(path: &str, out: Option<&str>) -> ExitCode {
    use bimowl_core::resolve::{FsLoader, Loader};
    let read = FsLoader
        .bytes(path)
        .map_err(|e| format!("cannot read file: {e}"));
    let x = match read.and_then(|b| bimowl_photo::read(&b).map_err(|e| e.to_string())) {
        Ok(x) => x,
        Err(e) => {
            println!("{path}: {e}\n  hint: IES LM-63 (.ies) and EULUMDAT (.ldt) are read");
            return ExitCode::from(1);
        }
    };
    let name = match x.name.is_empty() {
        true => String::new(),
        false => format!(", \"{}\"", x.name),
    };
    println!("{path}: {}{name}", x.format.name());
    let watts = x.watts.map_or(", it says no watts".into(), |w| {
        format!(", {w} W, {:.0} lm/W", x.lumens / w)
    });
    let bare = x.bare.filter(|b| (b - x.lumens).abs() > 0.005 * b);
    let bare = bare.map_or(String::new(), |b| {
        format!(", {:.0} % of the {b:.0} lm inside", 100.0 * x.lumens / b)
    });
    println!("  {:.0} lm{bare}{watts}", x.lumens);
    if (x.summed - x.lumens).abs() > 0.05 * x.lumens {
        println!("  warning: its candela make {:.0} lm", x.summed);
    }
    let beam = match x.beam() {
        [Some(a), Some(b)] if x.even() || (a - b).abs() < 1.0 => format!("beam {a:.0} degrees"),
        [Some(a), Some(b)] => format!("beam {a:.0} degrees along it, {b:.0} across"),
        _ => "brightest beside its middle".into(),
    };
    println!(
        "  {beam}, at most {:.0} cd, {:.0} % of the light goes down",
        x.brightest(),
        100.0 * x.down()
    );
    let o = x.opening;
    match (o.long > 0.0, o.wide > 0.0) {
        (false, _) => println!("  it says no size"),
        (_, false) => println!("  round, {:.0} mm", o.long),
        _ => println!("  {:.0} x {:.0} mm", o.long, o.wide),
    }
    println!(
        "  in the model: type lamp SPOT file \"{path}\"  (the path beside the file with the line)"
    );
    if let Some(out) = out {
        if !crate::write_out(out, bimowl_photo::svg(&x).as_bytes()) {
            return ExitCode::from(1);
        }
        println!("light: wrote {out}");
    }
    ExitCode::SUCCESS
}

pub fn run(path: &str, wanted: Option<&str>, lamps: bool, as_json: bool) -> ExitCode {
    let wanted = match wanted.map(str::parse::<f64>) {
        None => None,
        Some(Ok(n)) if (1.0..=10_000.0).contains(&n) => Some(n),
        Some(_) => {
            eprintln!("bimowl light: --lux takes a number from 1 to 10000\n  hint: --lux 300");
            return ExitCode::from(2);
        }
    };
    let mut m = load::model(path);
    let Some(p) = m.project.take() else {
        return m.fail();
    };
    let g = m.geometry(&p);
    if lamps {
        list(&p, &g, as_json);
        return ExitCode::SUCCESS;
    }
    let rooms = bimowl_lux::rooms(&p, &g);
    if as_json {
        println!("{}", json(&p, &rooms));
        return ExitCode::SUCCESS;
    }
    if rooms.is_empty() {
        println!(
            "light: no room with a light in it\n  hint: a room of a home or an office has one in its middle by itself; else `points hall: light centre`"
        );
        return ExitCode::SUCCESS;
    }
    let lights: u32 = rooms.iter().map(|r| r.lights).sum();
    let guess = match rooms.iter().map(|r| r.plain).sum::<u32>() {
        0 => String::new(),
        n => format!(
            ", {n} of them with {USUAL:.0} lm as a guess (`type lamp light lumens … watts …` says it)"
        ),
    };
    println!(
        "{}: {} rooms, {lights} lights{guess}; after some years {:.0} % of it is left",
        p.name,
        rooms.len(),
        KEPT * 100.0
    );
    for l in &p.levels {
        let here: Vec<&Room> = (rooms.iter())
            .filter(|r| p.elements[r.room].level == l.name)
            .collect();
        if here.is_empty() {
            continue;
        }
        println!("{}", l.name);
        for r in here.iter().take(SHOWN) {
            println!("  {}", line(&p, r, wanted));
        }
        if here.len() > SHOWN {
            let rest = &here[SHOWN..];
            let least = rest.iter().map(|r| r.lux()).fold(f64::MAX, f64::min);
            println!("  and {} more, {least:.0} lx or more", rest.len());
        }
    }
    for x in too_strong(&p, &g, &rooms) {
        println!("{x}");
    }
    println!("{NOTE}");
    if !p.types.photos.is_empty() {
        println!(
            "note: where every lamp of a room has a file it is the mean of many places, 500 mm and more from walls (`--points` shows them); else lamps count by their lumens alone"
        );
    }
    ExitCode::SUCCESS
}
