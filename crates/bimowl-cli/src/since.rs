// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `draw --since`: the sheets of the issue before, and what of each is different now.

use crate::load;
use bimowl_core::model::{Look, Project};
use bimowl_draw::lists::List;
use bimowl_draw::revised::{Revised, listed, revised};

use bimowl_draw::set::{Entry, View, draw};
use bimowl_draw::works::Worked;
use bimowl_draw::{Allowed, Drawing, Paper, say};
use bimowl_geom::Geometry;

/// The issue before.
pub struct Since {
    p: Project,
    g: Geometry,
    lists: Vec<List>,
    risers: Vec<(String, Drawing)>,
    /// The rooms asked for, by the names of their sheets.
    rooms: Vec<(String, Drawing)>,
    limits: Allowed,
    worked: Option<Worked>,
    /// Sheets that are the same, that are different, and new ones.
    count: [usize; 3],
}

/// The model of today, and what may be built on its plot.
pub type Now<'a> = (&'a Project, &'a Geometry, Known<'a>);

/// What may be built on the plot, and the works on the building.
pub type Known<'a> = (&'a Allowed, Option<&'a Worked>);

/// What became of a sheet: clouds, and the words of the cover.
pub struct Fate {
    pub revised: Revised,
    pub said: String,
}

/// The view a sheet of the set shows; `None` for lists.
pub fn view<'a>(name: &'a str, kind: u8, (limits, worked): Known<'a>) -> Option<View<'a>> {
    Some(match kind {
        1 => View::Section(name),
        2 => View::Elevation(Look::parse(name)?),
        23 => View::Garden(Look::parse(name)?),
        3 => View::Services(name),
        13 => View::Power(name),
        15 => View::Ceilings(name),
        16 => View::Lux(name),
        17 => View::Fire(name),
        19 => View::Sound(name),
        18 => View::Ways(name),
        20 => View::Cars(name),
        21 => View::Access(name),
        22 => View::Day(name),
        4 => View::Foundations(name),
        5 => View::Site(limits),
        6 | 8 | 11 | 14 => return None,
        7 => View::Works(name, worked?),
        12 => View::WorksPipes(name, worked?),
        9 => View::WorksSection(name, worked?),
        10 => View::WorksElevation(Look::parse(name)?, worked?),
        _ => View::Plan(name),
    })
}

impl Since {
    /// Loads the issue before the model at `path`; says why if it cannot.
    pub fn load(old: &str, path: &str) -> Option<Since> {
        if load::is_ifc(old) != load::is_ifc(path) {
            println!(
                "bimowl draw: one state is an IFC file, which does not say all a model says\n  hint: --since takes a model for a model, an IFC file for an IFC file"
            );
            return None;
        }
        let mut m = load::model(old);
        let Some(p) = m.project.take() else {
            println!("bimowl draw: the state of --since does not resolve");
            let _ = m.fail();
            return None;
        };
        let g = m.geometry(&p);
        Some(Since {
            rooms: Vec::new(),
            risers: Vec::new(),
            lists: {
                let mut all = bimowl_draw::lists::lists(&p, &g);
                all.extend(bimowl_draw::areas::list(&p, &g));
                all
            },
            limits: crate::allowed(old),
            worked: Worked::of(&p, &g),
            p,
            g,
            count: [0; 3],
        })
    }

    /// Draws the rooms of the issue before that today's words name.
    pub fn rooms(&mut self, words: &[String], largest: &Paper) {
        self.risers = bimowl_draw::risers::sheets(&self.p, &self.g, largest);
        if !bimowl_draw::power::levels(&self.p, &self.g).is_empty() {
            let boards = bimowl_draw::power::boards(&self.p, &self.g, largest);
            self.risers.extend(boards);
        }
        self.rooms = bimowl_draw::room::sheets(&self.p, &self.g, words, largest);
    }

    /// The words of the title block, with the issue before named beside this one.
    pub fn words(&self, p: &Project) -> Vec<(&'static str, String)> {
        let mut all = bimowl_draw::set::words(p);
        let before = self.p.title.iter().find(|w| w.0 == "issue");
        for w in all.iter_mut().filter(|w| w.0 == "issue") {
            if let Some((_, b)) = before.filter(|b| b.1 != w.1) {
                w.1 = say::say(&p.language, "{0} (since {1})", &[&w.1, b]);
            }
        }
        all
    }

    /// Whether there is nothing to tell this issue from the one before in the title block.
    pub fn unnamed(&self, p: &Project) -> bool {
        let issue = |p: &Project| p.title.iter().find(|w| w.0 == "issue").map(|w| w.1.clone());
        issue(p).is_none() || issue(p) == issue(&self.p)
    }

    /// What is different on the sheet `name` of the model `now`.
    fn drawn(&self, now: Now, name: &str, kind: u8, d: &Drawing) -> Option<Revised> {
        let scale = bimowl_draw::svg::scale;
        let view = |known| view(name, kind, known);
        let was = (&self.limits, self.worked.as_ref());
        let old = draw(&self.p, &self.g, &view(was)?, &d.paper)?;
        if scale(&old) == scale(d) {
            return Some(revised(&old, d, d));
        }
        // it grew or shrank: both in the scale of today
        let paper = Paper {
            scale: Some(scale(d)),
            ..d.paper
        };
        let old = draw(&self.p, &self.g, &view(was)?, &paper)?;
        let new = draw(now.0, now.1, &view(now.2)?, &paper)?;
        Some(revised(&old, &new, d))
    }

    /// What is different on `d`, the sheet `name`.
    pub fn sheet(&mut self, now: Now, name: &str, kind: u8, d: &Drawing) -> Fate {
        let new = match kind {
            6 => {
                // rooms, rooms-2, …
                let of = |l: &&List| {
                    let more = name.strip_prefix(l.name.as_str());
                    more.is_some_and(|m| m.is_empty() || m.starts_with('-'))
                };
                let old = self.lists.iter().find(of);
                old.map(|l| {
                    let all: Vec<&Drawing> = l.sheets.iter().collect();
                    listed(&all, d, name == l.name)
                })
            }
            11 | 14 => {
                let old = self.risers.iter().find(|r| r.0 == name);
                old.map(|r| revised(&r.1, d, d))
            }
            8 => {
                let old = self.rooms.iter().find(|r| r.0 == name);
                old.map(|r| revised(&r.1, d, d))
            }
            _ => self.drawn(now, name, kind, d),
        };
        let at = match &new {
            Some(r) if r.is_same() => 0,
            Some(_) => 1,
            None => 2,
        };
        self.count[at] += 1;
        match new {
            Some(r) => Fate {
                said: r.said(&d.language),
                revised: r,
            },
            None => Fate {
                revised: Revised::default(),
                said: say::word(&d.language, "new").into(),
            },
        }
    }

    /// Rows for the plans and sections that this issue has no longer.
    pub fn gone(&self, p: &Project) -> Vec<Entry> {
        let levels = self.p.levels.iter().map(|l| (l.name.as_str(), 0));
        let levels = levels.filter(|l| p.levels.iter().all(|x| x.name != l.0));
        let sections = self.p.sections.iter().map(|s| (s.name.as_str(), 1));
        let sections = sections.filter(|s| p.sections.iter().all(|x| x.name != s.0));
        let row = |(name, kind): (&str, u8)| {
            let view = view(name, kind, (&self.limits, self.worked.as_ref()))?;
            let mut d = draw(&self.p, &self.g, &view, &Paper::default())?;
            // a row in the words of this issue
            d.language.clone_from(&p.language);
            Some(Entry {
                scale: String::new(),
                paper: "",
                change: Some(say::word(&p.language, "gone").into()),
                ..Entry::of(&self.p, &d, "")
            })
        };
        let rooms = self
            .p
            .sheets
            .iter()
            .filter(|w| p.rooms_called(w).is_empty() || !p.sheets.contains(w));
        let rooms = match rooms.cloned().collect::<Vec<_>>() {
            w if w.is_empty() => Vec::new(),
            w => bimowl_draw::room::sheets(&self.p, &self.g, &w, &Paper::default()),
        };
        let rooms = rooms.into_iter().map(|(_, mut d)| {
            d.language.clone_from(&p.language);
            Entry {
                scale: String::new(),
                paper: "",
                change: Some(say::word(&p.language, "gone").into()),
                ..Entry::of(&self.p, &d, "")
            }
        });
        levels
            .chain(sections)
            .filter_map(row)
            .chain(rooms)
            .collect()
    }

    pub fn summary(&self, old: &str, gone: usize) -> String {
        let [same, other, new] = self.count;
        let all = same + other + new;
        let mut s = format!("since {old}: {other} of {all} sheets changed, {same} not");
        for (n, what) in [(new, "new"), (gone, "gone")] {
            if n > 0 {
                s += &format!(", {n} {what}");
            }
        }
        s
    }
}
