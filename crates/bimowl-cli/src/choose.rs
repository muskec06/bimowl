// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `bimowl light --choose lamps/ --room office --lux 500`: which of the lamps one has a file for would do in
//! a room, in even rows. Each is tried as the lines that would be written, so that what is told is what the
//! model then says.

use crate::places::{self, Edit};
use bimowl_core::model::{ElementData, Project};
use bimowl_lux::Field;
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

/// So many counts of a lamp are tried, from the first that could do on.
const TRIES: u32 = 14;
/// More of one lamp are not hung in a room.
const MOST: u32 = 400;
/// So many lamps are told.
const TOLD: usize = 8;

pub struct Wish<'a> {
    pub path: &'a str,
    pub folder: &'a str,
    /// One room and what it needs; else all that a rule of the model asks light for.
    pub room: Option<(&'a str, f64)>,
    pub even: Option<f64>,
    /// The most it may dazzle.
    pub glare: Option<f64>,
    pub write: bool,
}

/// What a room is to have.
#[derive(Debug, Clone, Copy)]
struct Need {
    lux: f64,
    even: Option<f64>,
    glare: Option<f64>,
}

impl std::fmt::Display for Need {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{} lx", self.lux)?;
        if let Some(e) = self.even {
            write!(f, " and {e} even")?;
        }
        if let Some(g) = self.glare {
            write!(f, " and glare {g}")?;
        }
        Ok(())
    }
}

/// A lamp in the room, so many of it.
struct Try {
    count: u32,
    /// Of all lamps of the room.
    watts: f64,
    /// The darkest of the rooms the line hangs it in, m² and id of it.
    field: Field,
    area: f64,
    id: String,
    /// The least even and the most dazzling of them.
    even: f64,
    glare: Option<f64>,
    /// All of them.
    rooms: Vec<String>,
}

impl Try {
    /// What is not as asked for, the first of brightness, evenness and glare; `None` if it does.
    fn lacks(&self, w: &Need) -> Option<&'static str> {
        let dazzles = |m: f64| self.glare.is_none_or(|g| g > m + 0.05);
        if self.field.mean() < w.lux {
            Some("too dark")
        } else if w.even.is_some_and(|e| self.even < e) {
            Some("not even enough")
        } else if w.glare.is_some_and(dazzles) {
            Some("dazzles too much")
        } else {
            None
        }
    }

    /// The more, the nearer to what is asked for.
    fn worth(&self, w: &Need) -> (u8, f64) {
        match self.lacks(w) {
            Some("too dark") => (0, self.field.mean()),
            Some("not even enough") => (1, self.even),
            Some(_) => (2, 0.0),
            None => (3, 0.0),
        }
    }
}

/// A file of the folder.
struct Ready {
    /// What its type would be called.
    name: String,
    /// The type of the model that has this very file.
    known: Option<String>,
    /// From the model to it.
    file: String,
    wrong: Option<String>,
}

impl Ready {
    fn line(&self) -> String {
        format!("type lamp {} file \"{}\"", self.name, self.file)
    }
}

struct Lamp<'a> {
    of: &'a Ready,
    /// The best count, or what is wrong with the file.
    found: Result<Try, String>,
}

impl Lamp<'_> {
    fn name(&self) -> &str {
        self.of.known.as_ref().unwrap_or(&self.of.name)
    }
    fn does(&self, w: &Need) -> Option<&Try> {
        self.found.as_ref().ok().filter(|t| t.lacks(w).is_none())
    }
}

/// `spot-90.ies` is `SPOT-90`, another name if the model has that.
fn name(stem: &str, taken: &[String]) -> String {
    let letter = |c: char| {
        if c.is_ascii_alphanumeric() {
            c.to_ascii_uppercase()
        } else {
            '-'
        }
    };
    let words: String = stem.chars().map(letter).collect();
    let words: Vec<&str> = words.split('-').filter(|w| !w.is_empty()).collect();
    let mut plain = words.join("-");
    if !plain.starts_with(|c: char| c.is_ascii_alphabetic()) {
        plain = format!("LAMP-{plain}");
    }
    let plain = plain.trim_end_matches('-').to_string();
    let free = |n: &String| !taken.iter().any(|t| t.eq_ignore_ascii_case(n));
    let more = (2..).map(|k| format!("{plain}-{k}"));
    std::iter::once(plain.clone())
        .chain(more)
        .find(free)
        .unwrap_or(plain)
}

/// The way from a folder to a file, with `/`; from another drive of Windows the whole path.
fn way(from: &Path, to: &Path) -> Option<String> {
    let (from, to) = (from.canonicalize().ok()?, to.canonicalize().ok()?);
    let (a, b): (Vec<Component>, Vec<Component>) =
        (from.components().collect(), to.components().collect());
    let same = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    if same == 0 {
        let whole = to.to_string_lossy().replace('\\', "/");
        return Some(whole.trim_start_matches("//?/").to_string());
    }
    let up = a[same..].iter().map(|_| "..".to_string());
    let down = b[same..]
        .iter()
        .map(|c| c.as_os_str().to_string_lossy().into_owned());
    Some(up.chain(down).collect::<Vec<_>>().join("/"))
}

/// The files of lamps in a folder, by name.
fn files(folder: &str) -> Result<Vec<PathBuf>, String> {
    let all = std::fs::read_dir(folder).map_err(|e| format!("cannot read {folder}: {e}"))?;
    let lamp = |p: &PathBuf| {
        let end = p
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase());
        end.is_some_and(|e| ["ies", "ldt"].contains(&e.as_str()))
    };
    let mut all: Vec<PathBuf> = all.flatten().map(|e| e.path()).filter(lamp).collect();
    all.sort();
    Ok(all)
}

/// After which line of the text the type goes: the last lamp, the last type, or the last level.
fn after(text: &str) -> usize {
    let lines: Vec<&str> = text.lines().collect();
    let last = |w: &str| lines.iter().rposition(|l| l.starts_with(w)).map(|i| i + 1);
    ["type lamp ", "type ", "level"]
        .into_iter()
        .find_map(last)
        .unwrap_or(1)
}

/// The room a word means and what a line of points calls it, or what to say.
fn room(p: &Project, word: &str) -> Result<(usize, String), String> {
    if let Some((level, name)) = word.split_once('/') {
        let name = name.strip_prefix("space/").unwrap_or(name);
        let word = format!("{level}/{name}");
        return match p.rooms_called(&word)[..] {
            [one] => Ok((one, word)),
            _ => Err(format!("no room \"{word}\" or more than one")),
        };
    }
    let usage = |i: usize| match &p.elements[i].data {
        ElementData::Space(s) => Some(s.usage.as_str()),
        _ => None,
    };
    let rooms: Vec<usize> = (0..p.elements.len())
        .filter(|i| usage(*i).is_some())
        .collect();
    let by = |f: &dyn Fn(usize) -> bool| -> Vec<usize> {
        rooms.iter().copied().filter(|i| f(*i)).collect()
    };
    let named = |i: usize| p.elements[i].name == word;
    let short = |i: usize| p.elements[i].name.rsplit('.').next() == Some(word);
    let ways = [by(&named), by(&short), by(&|i| usage(i) == Some(word))];
    let Some(found) = ways.iter().find(|w| !w.is_empty()) else {
        let mut all: Vec<&str> = rooms.iter().map(|i| p.elements[*i].name.as_str()).collect();
        all.sort_unstable();
        all.dedup();
        all.truncate(12);
        return Err(format!(
            "no room \"{word}\"\n  hint: rooms: {}",
            all.join(", ")
        ));
    };
    // rooms of one name on several levels get one line
    let name = |i: &usize| p.elements[*i].name.as_str();
    if found.iter().any(|i| name(i) != name(&found[0])) {
        let mut all: Vec<&str> = found.iter().map(name).collect();
        all.dedup();
        all.truncate(12);
        return Err(format!(
            "\"{word}\" is more than one room\n  hint: one of {}",
            all.join(", ")
        ));
    }
    Ok((found[0], name(&found[0]).to_string()))
}

struct Place<'a> {
    path: &'a str,
    need: Need,
    /// The file with the lines, after which line the type goes, and how many lines it has.
    entry: &'a str,
    after: usize,
    lines: usize,
    room: String,
}

impl Place<'_> {
    fn line(&self, name: &str, count: u32) -> String {
        format!("points {}: {name} x{count}", self.room)
    }

    fn edit(&self, lamp: &Ready, count: u32) -> Edit {
        let mut e = Edit::default();
        e.add(self.entry, self.after, vec![lamp.line()]);
        e.add(self.entry, self.lines, vec![self.line(&lamp.name, count)]);
        e
    }

    /// The room with these rows of the lamp.
    fn hang(&self, lamp: &Ready, count: u32) -> Option<Try> {
        let name = lamp.name.as_str();
        let (q, _) = places::load(self.path, &self.edit(lamp, count))?;
        let g = bimowl_geom::build(&q);
        let points = bimowl_points::points(&q, &g).points;
        let own: Vec<_> = (points.iter())
            .filter(|x| x.lamp.as_deref() == Some(name))
            .collect();
        let ours = |i: usize| own.iter().any(|x| x.room == i);
        let mut fields = bimowl_lux::fields(&q, &g, ours);
        fields.sort_by(|a, b| a.mean().total_cmp(&b.mean()));
        let even = fields.iter().map(Field::even).fold(f64::MAX, f64::min);
        let glare = fields.iter().map(|f| f.glare).collect::<Option<Vec<f64>>>();
        let id = |i: usize| q.elements[i].id().to_string();
        let mut rooms: Vec<String> = fields.iter().map(|f| id(f.room)).collect();
        rooms.sort_unstable();
        let field = fields.into_iter().next()?;
        let count = own.iter().filter(|x| x.room == field.room);
        let all = bimowl_light::rooms(&q, &g);
        let room = all.iter().find(|r| r.room == field.room)?;
        Some(Try {
            count: count.map(|x| x.count).sum(),
            watts: room.watts.unwrap_or(0.0),
            area: room.shape.area,
            id: id(field.room),
            field,
            even,
            glare: glare.and_then(|g| g.into_iter().reduce(f64::max)),
            rooms,
        })
    }

    fn best(&self, lamp: &Ready) -> Result<Try, String> {
        if let Some(e) = &lamp.wrong {
            return Err(e.clone());
        }
        let none = || "the room has no place for it".to_string();
        let one = self.hang(lamp, 1).ok_or_else(none)?;
        if one.lacks(&self.need).is_none() {
            return Ok(one);
        }
        // each lamp adds about the same to the mean
        let four = self.hang(lamp, 4).ok_or_else(none)?;
        let each = (four.field.mean() - one.field.mean()) / 3.0;
        if each <= 0.0 {
            return Ok(four);
        }
        let need = 1.0 + (self.need.lux - one.field.mean()) / each;
        let first = ((0.93 * need).floor().max(2.0) as u32).min(MOST);
        let mut last = four;
        for n in (first..first + TRIES).filter(|n| *n <= MOST) {
            let Some(t) = self.hang(lamp, n) else {
                continue;
            };
            if t.lacks(&self.need).is_none() {
                return Ok(t);
            }
            if t.worth(&self.need) > last.worth(&self.need) {
                last = t;
            }
        }
        Ok(last)
    }
}

/// The files with what they would be called, none twice.
fn ready(p: &Project, entry: &str, all: &[PathBuf]) -> Vec<Ready> {
    let base = Path::new(entry).parent().map(Path::to_path_buf);
    let base = base
        .filter(|b| !b.as_os_str().is_empty())
        .unwrap_or_else(|| ".".into());
    let mut taken: Vec<String> = p.types.lamps.keys().cloned().collect();
    // a type and a word of points may not be the same
    taken.extend(bimowl_core::model::POINTS.map(str::to_string));
    let one = |f: &PathBuf| {
        let stem = f.file_stem().unwrap_or_default().to_string_lossy();
        let name = name(&stem, &taken);
        taken.push(name.clone());
        let read = std::fs::read(f).map_err(|e| e.to_string());
        let read = read.and_then(|b| bimowl_photo::read(&b).map_err(|e| e.to_string()));
        // but not one that says something else of it: other watts
        let plain = |n: &String, x: &bimowl_photo::Photo| {
            let t = p.types.lamps.get(n);
            t.is_some_and(|t| x.watts.is_some_and(|w| (t.watts - w).abs() < 1e-6))
        };
        let known = read.as_ref().ok().and_then(|x| {
            let mut all = p.types.photos.iter();
            all.find(|(n, y)| ***y == *x && plain(n, x))
                .map(|(n, _)| n.clone())
        });
        Ready {
            name,
            known,
            file: way(&base, f).unwrap_or_default(),
            wrong: match read {
                Ok(x) if x.watts.is_none() => Some("it says no watts".to_string()),
                Ok(_) => None,
                Err(e) => Some(e),
            },
        }
    };
    all.iter().map(one).collect()
}

/// The fewest watts first of those that do; then the nearest to it.
fn sort(lamps: &mut [Lamp], w: &Need) {
    let order = |l: &Lamp| match &l.found {
        Ok(t) if t.lacks(w).is_none() => (0, t.watts, t.count),
        Ok(t) => (1, -f64::from(t.worth(w).0), t.count),
        Err(_) => (2, 0.0, 0),
    };
    lamps.sort_by(|a, b| {
        let (x, y) = (order(a), order(b));
        x.0.cmp(&y.0)
            .then(x.1.total_cmp(&y.1))
            .then(x.2.cmp(&y.2))
            .then(a.of.name.cmp(&b.of.name))
    });
}

/// `336 lx (280-400), 0.83 even, glare 19.2`.
fn numbers(t: &Try, on: &str) -> String {
    let f = &t.field;
    format!(
        "{:.0} lx ({:.0}-{:.0}){on}, {:.2} even{}",
        f.mean(),
        f.least(),
        f.most(),
        t.even,
        crate::light::glare(t.glare)
    )
}

/// The lines that hang lamps in a room already.
fn hung(p: &Project, room: usize) -> Vec<String> {
    use bimowl_core::model::PointItem;
    let lamp = |x: &PointItem| match x {
        PointItem::No { .. } => false,
        _ => x.lamp().is_some(),
    };
    let own = p.points.iter();
    let own = own.filter(|l| l.rooms.contains(&room) && l.items.iter().any(lamp));
    own.map(|l| format!("{}:{}", l.at.0, l.at.1)).collect()
}

const NOTE: &str = "note: the mean at the height of a table, 500 mm and more from walls, with the lamps the room has by other lines; no daylight or furniture";

pub fn run(w: &Wish) -> ExitCode {
    let say = |what: &str| {
        println!("light: {what}");
        ExitCode::from(1)
    };
    let mut m = crate::load::model(w.path);
    let Some(p) = m.project.take() else {
        return m.fail();
    };
    let one = match w.room.map(|(r, lux)| (room(&p, r), lux)) {
        None => None,
        Some((Ok(r), lux)) => Some((r, lux)),
        Some((Err(e), _)) => return say(&e),
    };
    let all = match files(w.folder) {
        Ok(all) if all.is_empty() => {
            let what = format!("no files of lamps (.ies, .ldt) in {}", w.folder);
            return say(&format!("{what}\n  hint: makers offer them for each lamp"));
        }
        Ok(all) => all,
        Err(e) => return say(&e),
    };
    let entry = crate::load::entry(w.path);
    let text = match std::fs::read_to_string(&entry) {
        Ok(t) => t,
        Err(e) => return say(&format!("cannot read {entry}: {e}")),
    };
    let ready = ready(&p, &entry, &all);
    let place = |room: String, need: Need| Place {
        path: w.path,
        need,
        entry: &entry,
        after: after(&text),
        lines: text.lines().count(),
        room,
    };
    let Some(((at, word), lux)) = one else {
        let g = m.geometry(&p);
        return building(w, &p, &g, &ready, &place);
    };
    let need = Need {
        lux,
        even: w.even,
        glare: w.glare,
    };
    let place = place(word, need);
    let mut lamps: Vec<Lamp> = places::each(&ready, |of| Lamp {
        of,
        found: place.best(of),
    });
    sort(&mut lamps, &need);
    let rooms = lamps.iter().find_map(|l| l.found.as_ref().ok());
    let rooms = rooms.map_or(&[][..], |t| &t.rooms[..]);
    let many = rooms.len() > 1;
    println!(
        "{}{}: {need} asked, {} files of lamps in even rows, the fewest watts first",
        place.room,
        if many {
            format!(
                " (`points {}` hangs so many in each of {}; the worst of them is told; `--room {}/{}` for one alone)",
                place.room,
                rooms.join(", "),
                p.elements[at].level,
                p.elements[at].name
            )
        } else {
            String::new()
        },
        lamps.len()
    );
    for l in lamps.iter().take(TOLD) {
        let (name, file) = (l.name(), &l.of.file);
        match &l.found {
            Ok(t) => {
                let on = if many {
                    format!(" in {}", t.id)
                } else {
                    String::new()
                };
                let less = t.lacks(&need).map_or(String::new(), |l| format!(", {l}"));
                println!(
                    "  {name} x{}: {:.0} W ({:.1} per m2), {}{less}; {file}",
                    t.count,
                    t.watts,
                    t.watts / t.area,
                    numbers(t, &on)
                );
            }
            Err(e) => println!("  {name}: {e}; {file}"),
        }
    }
    if lamps.len() > TOLD {
        println!("  and {} more", lamps.len() - TOLD);
    }
    println!("{NOTE}{}", crate::light::GLARE);
    println!(
        "note: with `rule room light min …` lines and no --room it lights all rooms in one go, each level by itself"
    );
    let there = hung(&p, at);
    if !there.is_empty() {
        println!(
            "note: {} hangs lamps in it already, these come on top; to choose anew take it from there first",
            there.join(" and ")
        );
    }
    let best = lamps.iter().find_map(|l| Some((l, l.does(&need)?)));
    let Some((l, t)) = best else {
        return say("none does\n  hint: fewer lux, less even, more glare, or files of other lamps");
    };
    write(w, &place, &[(l.of, place.line(l.name(), t.count))])
}

/// The lines into the model, or told.
fn write(w: &Wish, place: &Place, lines: &[(&Ready, String)]) -> ExitCode {
    let mut types: Vec<String> = Vec::new();
    for (of, _) in lines.iter().filter(|x| x.0.known.is_none()) {
        if !types.contains(&of.line()) {
            types.push(of.line());
        }
    }
    let points: Vec<String> = lines.iter().map(|x| x.1.clone()).collect();
    if !w.write {
        println!("write: {}", [types, points].concat().join("\n       "));
        return ExitCode::SUCCESS;
    }
    let mut edit = Edit::default();
    edit.add(place.entry, place.after, types.clone());
    edit.add(place.entry, place.lines, points.clone());
    for (file, text) in edit.texts().unwrap_or_default() {
        if !crate::write_out(&file, text.as_bytes()) {
            return ExitCode::from(1);
        }
        println!(
            "light: wrote {file}: {}",
            [&types[..], &points].concat().join("; ")
        );
    }
    crate::check(w.path, true)
}

/// So many rooms are lit in one go.
const ROOMS: usize = 80;

/// Every room that `rule room light min` asks light for and that has no lamps of a type yet.
fn building<'a>(
    w: &Wish,
    p: &Project,
    g: &bimowl_geom::Geometry,
    ready: &'a [Ready],
    place: &dyn Fn(String, Need) -> Place<'a>,
) -> ExitCode {
    let lit = bimowl_lux::rooms(p, g);
    let mut asked: Vec<(usize, Place)> = Vec::new();
    let mut there = 0;
    for (i, e) in p.elements.iter().enumerate() {
        let ElementData::Space(s) = &e.data else {
            continue;
        };
        let Some(lux) = p.least("light", &s.usage).filter(|_| !s.massing) else {
            continue;
        };
        if lit.iter().any(|r| r.room == i && r.lights > r.plain) {
            there += 1;
            continue;
        }
        let need = Need {
            lux,
            even: p.least("even", &s.usage).or(w.even),
            glare: p.most("glare", &s.usage).or(w.glare),
        };
        let word = bimowl_light::word(p, i);
        asked.push((i, place(word, need)));
    }
    if there > 0 {
        println!(
            "note: {there} rooms have lamps of a type already and keep them; `check` says if they are enough"
        );
    }
    if asked.is_empty() && there > 0 {
        println!("light: no other room to light by a rule");
        return ExitCode::SUCCESS;
    }
    if asked.is_empty() || asked.len() > ROOMS {
        println!(
            "light: {}\n  hint: one room: --room office --lux 500; all rooms: `rule room light min 500 for office`, also `even 0.6`, `glare max 20`",
            match asked.len() {
                0 => "no room to light by a rule".to_string(),
                n => format!("{n} rooms are too many for one go ({ROOMS})"),
            }
        );
        return ExitCode::from(1);
    }
    let pairs: Vec<(usize, &Ready)> = (0..asked.len())
        .flat_map(|k| ready.iter().map(move |r| (k, r)))
        .collect();
    let mut tried = places::each(&pairs, |(k, of)| Lamp {
        of,
        found: asked[*k].1.best(of),
    })
    .into_iter();
    println!(
        "{} rooms by the rules, {} files of lamps:",
        asked.len(),
        ready.len()
    );
    // of each room the lamp, its count and its line
    let mut chosen: Vec<(usize, &Ready, String, u32)> = Vec::new();
    let (mut watts, mut bad) = (0.0, 0);
    for (i, place) in &asked {
        let mut lamps: Vec<Lamp> = tried.by_ref().take(ready.len()).collect();
        sort(&mut lamps, &place.need);
        let e = &p.elements[*i];
        let head = format!("  {}/{} ({})", e.level, e.name, place.need);
        let Some((l, t)) = lamps
            .first()
            .and_then(|l| Some((l, l.found.as_ref().ok()?)))
        else {
            println!("{head}: no lamp of the folder fits");
            bad += 1;
            continue;
        };
        let what = format!(
            "{} x{}, {:.0} W, {}",
            l.name(),
            t.count,
            t.watts,
            numbers(t, "")
        );
        if let Some(lack) = t.lacks(&place.need) {
            println!("{head}: none does; {what}, {lack}");
            bad += 1;
            continue;
        }
        let second = lamps.get(1).and_then(|l| Some((l, l.does(&place.need)?)));
        let second = second.map_or(String::new(), |(l, t)| {
            format!(
                "; or {} x{}, {:.0} W, {:.2} even{}",
                l.name(),
                t.count,
                t.watts,
                t.even,
                crate::light::glare(t.glare)
            )
        });
        println!("{head}: {what}{second}");
        watts += t.watts;
        chosen.push((*i, l.of, l.name().to_string(), t.count));
    }
    println!("{watts:.0} W in all");
    println!("{NOTE}{}", crate::light::GLARE);
    // one line for rooms of one name that get the same
    let mut lines: Vec<(&Ready, String)> = Vec::new();
    for (i, of, name, count) in &chosen {
        let e = &p.elements[*i];
        let kin = p.rooms_called(&e.name);
        let same = |k: &usize| {
            let mut all = chosen.iter();
            all.any(|c| c.0 == *k && c.2 == *name && c.3 == *count)
        };
        let word = match kin.iter().all(same) {
            true => e.name.clone(),
            false => format!("{}/{}", e.level, e.name),
        };
        let line = format!("points {word}: {name} x{count}");
        if !lines.iter().any(|l| l.1 == line) {
            lines.push((of, line));
        }
    }
    if bad > 0 {
        println!(
            "light: {bad} rooms go without\n  hint: less even or more glare for them, or files of other lamps"
        );
    }
    if lines.is_empty() {
        return ExitCode::from(1);
    }
    let code = write(w, &asked[0].1, &lines);
    if bad > 0 { ExitCode::from(1) } else { code }
}
