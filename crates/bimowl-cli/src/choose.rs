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
    pub room: &'a str,
    pub lux: f64,
    pub even: Option<f64>,
    /// The most it may dazzle.
    pub glare: Option<f64>,
    pub write: bool,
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
    fn lacks(&self, w: &Wish) -> Option<&'static str> {
        let dazzles = |m: f64| self.glare.is_none_or(|g| g.round() > m);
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
    fn worth(&self, w: &Wish) -> (u8, f64) {
        match self.lacks(w) {
            Some("too dark") => (0, self.field.mean()),
            Some("not even enough") => (1, self.even),
            Some(_) => (2, 0.0),
            None => (3, 0.0),
        }
    }
}

struct Lamp {
    name: String,
    /// The type of the model that has this very file.
    known: Option<String>,
    file: String,
    /// The best count, or what is wrong with the file.
    found: Result<Try, String>,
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

/// The way from a folder to a file, with `/`.
fn way(from: &Path, to: &Path) -> Option<String> {
    let (from, to) = (from.canonicalize().ok()?, to.canonicalize().ok()?);
    let (a, b): (Vec<Component>, Vec<Component>) =
        (from.components().collect(), to.components().collect());
    let same = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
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

/// The room a word means, or what to say.
fn room(p: &Project, word: &str) -> Result<usize, String> {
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
    let named = |i: usize| p.elements[i].name == word || p.elements[i].id().as_str() == word;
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
    Ok(found[0])
}

struct Place<'a> {
    w: &'a Wish<'a>,
    /// The file with the lines, after which line the type goes, and how many lines it has.
    entry: String,
    after: usize,
    lines: usize,
    room: String,
}

impl Place<'_> {
    fn edit(&self, name: &str, file: &str, rows: &str) -> (Edit, Vec<String>) {
        let lines = vec![
            format!("type lamp {name} file \"{file}\""),
            format!("points {}: {name} {rows}", self.room),
        ];
        let mut e = Edit::default();
        e.add(&self.entry, self.after, vec![lines[0].clone()]);
        e.add(&self.entry, self.lines, vec![lines[1].clone()]);
        (e, lines)
    }

    /// Rows of a lamp the model has already.
    fn more(&self, name: &str, rows: &str) -> (Edit, Vec<String>) {
        let lines = vec![format!("points {}: {name} {rows}", self.room)];
        let mut e = Edit::default();
        e.add(&self.entry, self.lines, lines.clone());
        (e, lines)
    }

    /// The room with these rows of the lamp.
    fn hang(&self, name: &str, file: &str, rows: &str) -> Option<Try> {
        let (q, _) = places::load(self.w.path, &self.edit(name, file, rows).0)?;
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

    fn best(&self, name: &str, file: &str) -> Result<Try, String> {
        let none = || "the room has no place for it".to_string();
        let one = self.hang(name, file, "x1").ok_or_else(none)?;
        if one.lacks(self.w).is_none() {
            return Ok(one);
        }
        // each lamp adds about the same to the mean
        let four = self.hang(name, file, "x4").ok_or_else(none)?;
        let each = (four.field.mean() - one.field.mean()) / 3.0;
        if each <= 0.0 {
            return Ok(four);
        }
        let need = 1.0 + (self.w.lux - one.field.mean()) / each;
        let first = ((0.93 * need).floor().max(2.0) as u32).min(MOST);
        let mut last = four;
        for n in (first..first + TRIES).filter(|n| *n <= MOST) {
            let Some(t) = self.hang(name, file, &format!("x{n}")) else {
                continue;
            };
            if t.lacks(self.w).is_none() {
                return Ok(t);
            }
            if t.worth(self.w) > last.worth(self.w) {
                last = t;
            }
        }
        Ok(last)
    }
}

pub fn run(w: &Wish) -> ExitCode {
    let say = |what: &str| {
        println!("light: {what}");
        ExitCode::from(1)
    };
    let mut m = crate::load::model(w.path);
    let Some(p) = m.project.take() else {
        return m.fail();
    };
    let at = match room(&p, w.room) {
        Ok(at) => at,
        Err(e) => return say(&e),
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
    let e = &p.elements[at];
    let place = Place {
        w,
        after: after(&text),
        lines: text.lines().count(),
        room: e.name.clone(),
        entry,
    };
    let base = Path::new(&place.entry).parent().map(Path::to_path_buf);
    let base = base
        .filter(|b| !b.as_os_str().is_empty())
        .unwrap_or_else(|| ".".into());
    let mut taken: Vec<String> = p.types.lamps.keys().cloned().collect();
    // a type and a word of points may not be the same
    taken.extend(bimowl_core::model::POINTS.map(str::to_string));
    let mut ready = Vec::new();
    for f in &all {
        let stem = f
            .file_stem()
            .map_or(String::new(), |s| s.to_string_lossy().into_owned());
        let name = name(&stem, &taken);
        taken.push(name.clone());
        ready.push((name, way(&base, f).unwrap_or_default(), f));
    }
    let mut lamps: Vec<Lamp> = places::each(&ready, |(name, rel, file)| {
        let read = std::fs::read(file).map_err(|e| e.to_string());
        let read = read.and_then(|b| bimowl_photo::read(&b).map_err(|e| e.to_string()));
        // but not one that says something else of it: other watts, another shape
        let plain = |n: &String, x: &bimowl_photo::Photo| {
            let t = p.types.lamps.get(n);
            t.is_some_and(|t| x.watts.is_some_and(|w| (t.watts - w).abs() < 1e-6))
        };
        let known = read.as_ref().ok().and_then(|x| {
            let mut all = p.types.photos.iter();
            all.find(|(n, y)| ***y == *x && plain(n, x))
                .map(|(n, _)| n.clone())
        });
        let found = match read {
            Ok(x) if x.watts.is_none() => Err("it says no watts".to_string()),
            Ok(_) => place.best(name, rel),
            Err(e) => Err(e),
        };
        Lamp {
            name: name.clone(),
            known,
            file: rel.clone(),
            found,
        }
    });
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
            .then(a.name.cmp(&b.name))
    });
    let rooms = lamps.iter().find_map(|l| l.found.as_ref().ok());
    let rooms = rooms.map_or(&[][..], |t| &t.rooms[..]);
    let many = rooms.len() > 1;
    let even = w.even.map_or(String::new(), |e| format!(" and {e} even"));
    let even = even + &w.glare.map_or(String::new(), |g| format!(" and glare {g}"));
    println!(
        "{}{}: {} lx{even} asked, {} files of lamps in even rows, the fewest watts first",
        place.room,
        if many {
            format!(
                " (`points {}` hangs so many in each of {}; the worst of them is told)",
                place.room,
                rooms.join(", ")
            )
        } else {
            String::new()
        },
        w.lux,
        lamps.len()
    );
    for l in lamps.iter().take(TOLD) {
        let (name, file) = (l.known.as_ref().unwrap_or(&l.name), &l.file);
        match &l.found {
            Ok(t) => {
                let on = if many {
                    format!(" in {}", t.id)
                } else {
                    String::new()
                };
                let f = &t.field;
                let less = t.lacks(w).map_or(String::new(), |l| format!(", {l}"));
                println!(
                    "  {name} x{}: {:.0} W ({:.1} per m2), {:.0} lx ({:.0}-{:.0}){on}, {:.2} even{}{less}; {file}",
                    t.count,
                    t.watts,
                    t.watts / t.area,
                    f.mean(),
                    f.least(),
                    f.most(),
                    t.even,
                    crate::light::glare(t.glare)
                );
            }
            Err(e) => println!("  {name}: {e}; {file}"),
        }
    }
    if lamps.len() > TOLD {
        println!("  and {} more", lamps.len() - TOLD);
    }
    println!(
        "note: the mean at the height of a table, 500 mm and more from walls, with the lamps the room has by other lines; no daylight or furniture{}",
        crate::light::GLARE
    );
    let best = lamps.iter().find_map(|l| {
        let t = l.found.as_ref().ok().filter(|t| t.lacks(w).is_none())?;
        Some((l, t))
    });
    let Some((l, t)) = best else {
        return say("none does\n  hint: fewer lux, less even, more glare, or files of other lamps");
    };
    let rows = format!("x{}", t.count);
    let (edit, lines) = match &l.known {
        Some(name) => place.more(name, &rows),
        None => place.edit(&l.name, &l.file, &rows),
    };
    if !w.write {
        println!("write: {}", lines.join("\n       "));
        return ExitCode::SUCCESS;
    }
    for (file, text) in edit.texts().unwrap_or_default() {
        if !crate::write_out(&file, text.as_bytes()) {
            return ExitCode::from(1);
        }
        println!("light: wrote {file}: {}", lines.join("; "));
    }
    crate::check(w.path, true)
}
