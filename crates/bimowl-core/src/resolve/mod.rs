// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Resolver: syntax trees of a project's files → semantic [`Project`] plus diagnostics
//! (codes E01xx, W01xx). Imports, level ranges, grid references, types, template expansion
//! and overrides are handled here; docs/LANGUAGE.md is the contract.

mod balconies;
mod casings;
mod dormers;
mod drains;
mod elements;
mod facing;
mod files;
mod flights;
mod footings;
mod furnish;
mod heads;
mod homes;
mod lamps;
mod lifts;
mod rails;
mod regions;
mod rooms;
mod routes;
mod swap;

pub use files::{FsLoader, Loader, MemLoader, join};
pub use swap::swap_words;
pub use swap::{Swapped, swap};

use crate::diag::{Diagnostic, Severity};
use crate::lang::ast::{
    BodyStmt, Name, NameItem, SiteStmt, Spacing, Span, StandPat, StmtKind, When,
};
use crate::lang::ast::{Prop, PropValue};
use crate::model::{
    Asked, Axis, AxisDir, BeamType, Beside, Blades, ColumnType, Curtain, Demand, Descent, DoorType,
    DrainType, Element, ElementData, FALL, Finish, Fire, FootingType, Frame, Grid, GridRef,
    HEAT_PARTS, HeatRule, Infill, Kind, Layer, Level, LiftType, Load, Look, Mm, OWN, PartRule,
    People, Per, PieceType, Point2, Product, Project, Quiet, RailingType, Rule, RunType, Section,
    SectionCut, Services, Shot, Site, SlabType, StairType, Stand, Style, Tour, Turned, Types,
    WINDOW_OPENS, WallType, WindowType, Works, Worn, styles,
};
use std::collections::{BTreeSet, HashMap};

/// Loads `entry` and its imports through `loader` and resolves them. Returns the project when
/// there are no errors (warnings allowed), and every diagnostic, sorted by file and location.
/// Beside lines that cannot be read only what does not follow from them is said.
pub fn load(entry: &str, loader: &dyn Loader) -> (Option<Project>, Vec<Diagnostic>) {
    let l = load_sources(entry, loader);
    (l.project, l.diags)
}

/// Result of [`load_sources`].
#[derive(Clone)]
pub struct Loaded {
    pub project: Option<Project>,
    pub diags: Vec<Diagnostic>,
    /// Every file read, in include order, with its line count.
    pub files: Vec<(String, usize)>,
    /// Where each element of the project was written (file, line, col), parallel to
    /// `project.elements`: the statement that made it, or the template line for template
    /// elements; after those, where each shot was. Empty when there is no project.
    pub origins: Vec<(String, u32, u32)>,
    /// Names of the model's `option` blocks, in source order.
    pub options: Vec<String>,
    /// Where (file, line, col) an `at` counts from another axis than before 0.1.0, and what to write.
    pub recount: Vec<((String, u32, u32), String)>,
    /// Pieces that go because their room was removed, by id.
    pub along: Vec<String>,
}

/// Like [`load`], and also reports the files read.
pub fn load_sources(entry: &str, loader: &dyn Loader) -> Loaded {
    load_with(entry, loader, &Variant::default())
}

/// What to change in a model for one run.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Variant {
    /// Values of `let` parameters; they win over the option's.
    pub sets: Vec<(String, f64)>,
    /// The `option` block to apply.
    pub option: Option<String>,
    /// The style to take in place of the model's; the words the model sets stay.
    pub style: Option<String>,
    /// The state before the `works` line of the model.
    pub before: bool,
}

/// Like [`load_sources`], with an option and other parameter values.
pub fn load_with(entry: &str, loader: &dyn Loader, v: &Variant) -> Loaded {
    let state = |before: bool, stood: Stood| {
        let v = Variant {
            before,
            ..v.clone()
        };
        load_state(entry, loader, &v, stood)
    };
    let (first, stands) = state(v.before, Stood::new());
    let Some(stands) = stands else { return first };
    let was = match v.before {
        true => first.clone(),
        false => state(true, Stood::new()).0,
    };
    // what was in a wall or floor stays where it was
    let mut stood = Stood::new();
    if let Some(p) = &was.project {
        for (e, (file, line, _)) in p.elements.iter().zip(&was.origins) {
            stood.insert(e.id().to_string(), (file.clone(), *line, e.data.clone()));
        }
    }
    let is = state(false, stood).0;
    let (mut l, o) = if v.before { (was, is) } else { (is, was) };
    let same =
        |d: &Diagnostic, x: &Diagnostic| (d.code, d.line, &d.file) == (x.code, x.line, &x.file);
    if !v.before {
        // the last room of a use may go: that is no mistake
        l.diags.retain(|d| {
            let stood = stands.contains(&(d.file.clone(), d.line));
            d.code != "W0005" || !stood || o.diags.iter().any(|x| same(d, x))
        });
        for d in &o.diags {
            if d.severity == Severity::Error && !l.diags.iter().any(|x| same(d, x)) {
                let mut d = d.clone();
                d.message = format!("before the works: {}", d.message);
                l.diags.push(d);
                l.project = None;
                l.origins.clear();
            }
        }
        l.diags = finish_diags(l.diags);
    }
    if let (Some(p), Some(x)) = (&mut l.project, o.project) {
        p.works = Some(Box::new(match v.before {
            true => {
                // what is found in it, as pipes are, goes by what stands
                let mut x = x;
                x.works = Some(Box::new(Works::Before(p.clone())));
                Works::After(x)
            }
            false => Works::Before(x),
        }));
    }
    l
}

/// `rule exit` lines.
fn exits(stmts: &[FileStmt]) -> Vec<crate::model::ExitRule> {
    let one = |s: &FileStmt| match &s.kind {
        StmtKind::Exit {
            of,
            value,
            from,
            uses,
            ..
        } => Some(crate::model::ExitRule {
            of,
            value: *value,
            from: *from,
            uses: uses.iter().map(|n| n.text.clone()).collect(),
        }),
        _ => None,
    };
    stmts.iter().filter_map(one).collect()
}

/// `rule compartment` lines.
fn compartments(stmts: &[FileStmt]) -> Vec<crate::model::CompartmentRule> {
    let one = |s: &FileStmt| match &s.kind {
        StmtKind::Compartment {
            of,
            max,
            least,
            uses,
            ..
        } => Some(crate::model::CompartmentRule {
            of,
            max: *max,
            least: least.clone(),
            uses: uses.iter().map(|n| n.text.clone()).collect(),
        }),
        _ => None,
    };
    stmts.iter().filter_map(one).collect()
}

/// File and line of each statement before the `works` line.
/// What `rule` lines ask of fire and sound of parts, and from room to room.
type Asks = (
    Vec<PartRule<Fire>>,
    Vec<PartRule<Quiet>>,
    Vec<PartRule<crate::model::Calm>>,
);

type Stands = BTreeSet<(String, u32)>;

/// Elements before the works by id: file and line that made them, and what they are.
type Stood = HashMap<String, (String, u32, ElementData)>;

/// One state of the building; and what stands before the works, if the model has any.
fn load_state(
    entry: &str,
    loader: &dyn Loader,
    v: &Variant,
    stood: Stood,
) -> (Loaded, Option<Stands>) {
    let files::Collected {
        files,
        stmts,
        mut diags,
        stands,
        photos,
    } = files::collect(entry, loader, v);
    let mut options: Vec<String> = Vec::new();
    for s in &stmts {
        let StmtKind::Option { name, .. } = &s.kind else {
            continue;
        };
        if options.contains(&name.text) {
            let msg = format!("duplicate option \"{}\"", name.text);
            let (l, c) = (name.span.line, name.span.col);
            diags.push(Diagnostic::error(&files[s.file].0, l, c, "E0102", msg));
        } else {
            options.push(name.text.clone());
        }
    }
    if diags.iter().any(|d| d.severity == Severity::Error) {
        diags.extend(besides(&files, &stmts, &diags, loader));
        let diags = finish_diags(diags);
        let l = Loaded {
            project: None,
            diags,
            files,
            origins: Vec::new(),
            options,
            recount: Vec::new(),
            along: Vec::new(),
        };
        return (l, stands);
    }
    let names: Vec<String> = files.iter().map(|f| f.0.clone()).collect();
    let mut cx = Ctx::new(&names);
    cx.stood = stood;
    cx.photos = photos;
    cx.declare(&stmts);
    cx.style(&stmts, v.style.as_deref());
    let project = cx.build(&stmts);
    diags.append(&mut cx.diags);
    let diags = finish_diags(diags);
    let ok = !diags.iter().any(|d| d.severity == Severity::Error);
    let origins = if ok {
        cx.origins
            .iter()
            .map(|l| (names[l.file].clone(), l.span.line, l.span.col))
            .collect()
    } else {
        Vec::new()
    };
    let at = |l: &Loc| (names[l.file].clone(), l.span.line, l.span.col);
    let mut recount: Vec<_> = cx.recount.iter().map(|(l, m)| (at(l), m.clone())).collect();
    recount.sort();
    recount.dedup_by(|a, b| a.0 == b.0);
    let l = Loaded {
        project: ok.then_some(project),
        diags,
        files,
        origins,
        options,
        recount,
        along: cx.along,
    };
    (l, stands)
}

/// Errors that do not follow from a line that could not be read.
const SURE: [&str; 5] = ["E0125", "E0126", "E0127", "E0128", "E0145"];
/// Names nobody has declared: they do, if that line has the name.
const UNKNOWN: [&str; 5] = ["E0031", "E0104", "E0106", "E0121", "E0129"];

/// What is wrong besides the lines that could not be read, so that one answer has all of it.
fn besides(
    files: &[(String, usize)],
    stmts: &[FileStmt],
    unread: &[Diagnostic],
    loader: &dyn Loader,
) -> Vec<Diagnostic> {
    let errors = || unread.iter().filter(|d| d.severity == Severity::Error);
    if errors().any(|d| !d.code.starts_with("E00")) {
        return Vec::new();
    }
    let line = |d: &Diagnostic| {
        let text = loader.read(&d.file).ok()?;
        (text.lines().nth((d.line as usize).checked_sub(1)?)).map(str::to_string)
    };
    let Some(lines) = errors().map(line).collect::<Option<Vec<String>>>() else {
        return Vec::new();
    };
    let names: Vec<String> = files.iter().map(|f| f.0.clone()).collect();
    let mut cx = Ctx::new(&names);
    cx.declare(stmts);
    cx.build(stmts);
    let follows = |d: &Diagnostic| {
        let name = d.message.split('"').nth(1).unwrap_or("");
        lines.iter().any(|l| l.contains(name))
    };
    cx.diags
        .retain(|d| SURE.contains(&d.code) || (UNKNOWN.contains(&d.code) && !follows(d)));
    cx.diags
}

/// Sorts and merges diagnostics that repeat at one location (a template used by many levels):
/// the first message is kept and `(×N)` appended.
pub fn finish_diags(diags: Vec<Diagnostic>) -> Vec<Diagnostic> {
    let mut out: Vec<(Diagnostic, usize)> = Vec::new();
    let mut seen: HashMap<(String, u32, u32, &'static str), usize> = HashMap::new();
    for d in diags {
        let key = (d.file.clone(), d.line, d.col, d.code);
        match seen.get(&key) {
            Some(&i) => out[i].1 += 1,
            None => {
                seen.insert(key, out.len());
                out.push((d, 1));
            }
        }
    }
    let mut v: Vec<Diagnostic> = out
        .into_iter()
        .map(|(mut d, n)| {
            if n > 1 {
                d.message = format!("{} (×{n})", d.message);
            }
            d
        })
        .collect();
    v.sort_by(|a, b| (&a.file, a.line, a.col).cmp(&(&b.file, b.line, b.col)));
    v
}

/// One-line result of a check: `ok: 31 levels, 1,488 columns, …` (with `, N warnings` when
/// there are any) or the error/warning count.
pub fn summary(project: Option<&Project>, diags: &[Diagnostic]) -> String {
    let base = crate::diag::summary(diags);
    let Some(p) = project else { return base };
    let mut parts = vec![count(p.own_levels().count(), "level")];
    for (k, n) in p.count_by_kind() {
        // a row, not a bay: how many bays fit is geometry
        let word = if k == Kind::Parking {
            "parking row"
        } else {
            k.as_str()
        };
        parts.push(count(n, word));
    }
    let head = if diags.is_empty() {
        "ok".to_string()
    } else {
        format!("ok with {base}")
    };
    format!("{head}: {}", parts.join(", "))
}

/// `1,488 columns`, `1 stair`.
pub fn count(n: usize, word: &str) -> String {
    let plural = if n == 1 { "" } else { "s" };
    format!("{} {word}{plural}", thousands(n))
}

/// `1488` → `1,488`.
pub fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut s = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            s.push(',');
        }
        s.push(c);
    }
    s
}

/// Where something was written: file index and position.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Loc {
    pub file: usize,
    pub span: Span,
}

/// A statement together with the file it came from.
pub(crate) struct FileStmt {
    pub file: usize,
    pub span: Span,
    pub kind: StmtKind,
}

/// What `rule ramp rise max …` and `landing min … for people` say; no pack of rules speaks of them.
fn walked(stmts: &[FileStmt]) -> (crate::model::Mm, crate::model::Mm) {
    let own = |of: &str, most: bool| {
        stmts.iter().find_map(|s| match &s.kind {
            StmtKind::Rule {
                kind: Kind::Ramp,
                measure,
                max,
                min,
                types,
                ..
            } if *measure == of && types.iter().any(|t| t.text == crate::model::PEOPLE) => {
                if most {
                    *max
                } else {
                    *min
                }
            }
            _ => None,
        })
    };
    (
        own("rise", true).unwrap_or(crate::model::LEG),
        own("landing", false).unwrap_or(crate::model::REST),
    )
}

pub(crate) struct Ctx<'a> {
    /// What the files of lamps hold.
    photos: files::Photos,
    pub files: &'a [String],
    pub diags: Vec<Diagnostic>,
    pub name: Option<String>,
    pub grid: Grid,
    /// Sorted by elevation, with the template named in `use` and where the level was declared.
    pub levels: Vec<(Level, Option<Name>, Loc)>,
    pub types: Types,
    pub templates: HashMap<String, (usize, &'a [BodyStmt])>,
    /// Source location of each built element, parallel to `Project::elements`, then of each shot.
    pub origins: Vec<Loc>,
    /// `look` statements, and the look and material words types name (materials unlocated).
    looks_at: Vec<(Loc, String)>,
    pub site: Site,
    /// First line about the plot.
    site_at: Option<Loc>,
    /// Where each pool and paving is written.
    patches_at: Vec<Loc>,
    /// `site path to …`: laid when the doors stand.
    approaches: Vec<(Loc, crate::model::Approach)>,
    /// Types of lamps that `site lights` names.
    lit: Vec<(Loc, String)>,
    /// Terraces and pools that single trees stand by.
    alone: Vec<(Loc, String)>,
    look_refs: Vec<(Option<Loc>, String)>,
    /// Names of `look` statements: a material may be called so.
    own_looks: BTreeSet<&'a str>,
    /// Usages that `finish` names.
    finishes_at: Vec<(Loc, String)>,
    /// `finish … levels …`: a use or a room, and where.
    finishes_on: Vec<FinishOn>,
    /// How high a ramp for people goes without a landing, and how long that is (`rule ramp … for people`).
    pub walked: (crate::model::Mm, crate::model::Mm),
    /// Points outside the grid, with what to say if no floor reaches there either.
    pub outside: Vec<(Loc, Point2, String)>,
    /// For the state after works: what stood before.
    pub stood: Stood,
    /// Doors, windows and openings whose `at` counts from another axis than before 0.1.0.
    pub recount: Vec<(Loc, String)>,
    pub along: Vec<String>,
}

impl<'a> Ctx<'a> {
    fn new(files: &'a [String]) -> Self {
        Self {
            files,
            photos: Default::default(),
            diags: Vec::new(),
            name: None,
            grid: Grid::default(),
            levels: Vec::new(),
            types: Types::default(),
            templates: HashMap::new(),
            origins: Vec::new(),
            looks_at: Vec::new(),
            site: Site::default(),
            outside: Vec::new(),
            stood: Stood::new(),
            along: Vec::new(),
            recount: Vec::new(),
            site_at: None,
            patches_at: Vec::new(),
            approaches: Vec::new(),
            lit: Vec::new(),
            alone: Vec::new(),
            look_refs: Vec::new(),
            own_looks: BTreeSet::new(),
            walked: (crate::model::LEG, crate::model::REST),
            finishes_at: Vec::new(),
            finishes_on: Vec::new(),
        }
    }

    /// What a material is called here: a word of the author's own, or the one bimowl has for it.
    fn stuff(&self, word: &str) -> String {
        match self.own_looks.contains(word) {
            true => word.to_string(),
            false => crate::model::usual("material", word).to_string(),
        }
    }

    /// The level over another one.
    pub fn over(&self, level: &str) -> Option<String> {
        let all: Vec<&Level> = self.levels.iter().map(|l| &l.0).collect();
        let i = all.iter().position(|l| l.name == level)?;
        Some(all[crate::model::project::next(&all, i)?].name.clone())
    }

    pub fn error(
        &mut self,
        loc: Loc,
        code: &'static str,
        msg: impl Into<String>,
        hint: Option<String>,
    ) {
        let d = Diagnostic::error(
            &self.files[loc.file],
            loc.span.line,
            loc.span.col,
            code,
            msg,
        );
        self.diags.push(match hint {
            Some(h) => d.with_hint(h),
            None => d,
        });
    }

    pub fn warning(
        &mut self,
        loc: Loc,
        code: &'static str,
        msg: impl Into<String>,
        hint: Option<String>,
    ) {
        let d = Diagnostic::warning(
            &self.files[loc.file],
            loc.span.line,
            loc.span.col,
            code,
            msg,
        );
        self.diags.push(match hint {
            Some(h) => d.with_hint(h),
            None => d,
        });
    }

    /// First pass: building, grid, levels, types, templates.
    fn declare(&mut self, stmts: &'a [FileStmt]) {
        self.own_looks = (stmts.iter())
            .filter_map(|s| match &s.kind {
                StmtKind::Look { name, .. } => Some(name.text.as_str()),
                _ => None,
            })
            .collect();
        let mut seen_levels: HashMap<String, Loc> = HashMap::new();
        for s in stmts {
            let loc = Loc {
                file: s.file,
                span: s.span,
            };
            match &s.kind {
                StmtKind::Building(n) => {
                    if self.name.is_some() {
                        self.error(
                            loc,
                            "E0116",
                            "second `building` statement",
                            Some("a project has one building name".into()),
                        );
                    } else {
                        self.name = Some(n.clone());
                    }
                }
                StmtKind::Grid {
                    dir,
                    axes,
                    spacing,
                    turned,
                } => self.grid_stmt(loc, *dir, axes, (spacing, turned.as_ref())),
                StmtKind::Level {
                    name,
                    elevation,
                    template,
                    part,
                    stairhead,
                } => {
                    self.add_level(&mut seen_levels, s.file, name, *elevation, (template, part));
                    if *stairhead && let Some((l, ..)) = self.levels.last_mut() {
                        l.stairhead = l.name == name.text;
                    }
                }
                StmtKind::Levels {
                    first,
                    last,
                    from,
                    step,
                    template,
                    part,
                } => {
                    let Some(names) = expand_range(&first.text, &last.text) else {
                        let l = Loc {
                            file: s.file,
                            span: first.span,
                        };
                        self.error(l, "E0109", format!("bad level range {}..{}", first.text, last.text), Some("both ends need the same prefix and ascending numbers, e.g. L01..L28".into()));
                        continue;
                    };
                    for (i, n) in names.into_iter().enumerate() {
                        let name = Name {
                            text: n,
                            span: first.span,
                        };
                        self.add_level(
                            &mut seen_levels,
                            s.file,
                            &name,
                            from + step * i as Mm,
                            (template, part),
                        );
                    }
                }
                StmtKind::Look { name, finish } => {
                    let l = Loc {
                        file: s.file,
                        span: name.span,
                    };
                    if self
                        .types
                        .looks
                        .insert(name.text.clone(), *finish)
                        .is_some()
                    {
                        let msg = format!("duplicate look \"{}\"", name.text);
                        self.error(l, "E0102", msg, None);
                    }
                    self.looks_at.push((l, name.text.clone()));
                }
                StmtKind::Finish {
                    uses,
                    levels,
                    finish,
                } => {
                    // those of some levels wait for the levels
                    for u in uses.iter().filter(|_| levels.is_empty()) {
                        let l = Loc {
                            file: s.file,
                            span: u.span,
                        };
                        let f = &mut self.types.finishes;
                        if f.insert(u.text.clone(), finish.clone()).is_some() {
                            let msg = format!("duplicate finish for \"{u}\"");
                            self.error(l, "E0102", msg, None);
                        }
                        self.finishes_at.push((l, u.text.clone()));
                    }
                    let all = [
                        &finish.floor,
                        &finish.walls,
                        &finish.skirting,
                        &finish.ceiling,
                    ];
                    let all = all.into_iter().flatten();
                    self.look_refs.extend(all.map(|w| (None, w.clone())));
                }
                StmtKind::Site(x) => self.site_stmt(loc, x),
                StmtKind::Type { kind, name, props } => self.type_stmt(s.file, *kind, name, props),
                StmtKind::Template { name, body } => {
                    if self.templates.contains_key(&name.text) {
                        let l = Loc {
                            file: s.file,
                            span: name.span,
                        };
                        self.error(
                            l,
                            "E0102",
                            format!("duplicate template \"{}\"", name.text),
                            None,
                        );
                    } else {
                        self.templates.insert(name.text.clone(), (s.file, body));
                    }
                }
                StmtKind::Import(_)
                | StmtKind::Let { .. }
                | StmtKind::Works
                | StmtKind::Language(_)
                | StmtKind::Office { .. }
                | StmtKind::Title(_)
                | StmtKind::Board { .. }
                | StmtKind::Sheets { .. }
                | StmtKind::Points { .. }
                | StmtKind::Label { .. }
                | StmtKind::Style { .. }
                | StmtKind::Override { .. }
                | StmtKind::Region { .. }
                | StmtKind::Massing { .. }
                | StmtKind::Shaft { .. }
                | StmtKind::Needs { .. }
                | StmtKind::Home { .. }
                | StmtKind::Unit { .. }
                | StmtKind::Shares { .. }
                | StmtKind::People { .. }
                | StmtKind::Conducts { .. }
                | StmtKind::Vapour { .. }
                | StmtKind::Lamp { .. }
                | StmtKind::Demand { .. }
                | StmtKind::RoomShaft { .. }
                | StmtKind::RoomHeight { .. }
                | StmtKind::RoomPassage { .. }
                | StmtKind::Quiet { .. }
                | StmtKind::WetOver { .. }
                | StmtKind::Ratio { .. }
                | StmtKind::Quota { .. }
                | StmtKind::Circuit { .. }
                | StmtKind::Circuits { .. }
                | StmtKind::Load { .. }
                | StmtKind::Rule { .. }
                | StmtKind::Heat { .. }
                | StmtKind::Part { .. }
                | StmtKind::Compartment { .. }
                | StmtKind::Exit { .. }
                | StmtKind::By { .. }
                | StmtKind::Rules(_)
                | StmtKind::Option { .. }
                | StmtKind::Shot { .. }
                | StmtKind::Path { .. }
                | StmtKind::Section { .. } => {}
            }
        }
        self.levels
            .sort_by(|a, b| a.0.elevation.total_cmp(&b.0.elevation));
        let under = self.levels.len().saturating_sub(1);
        let low = self.levels[..under].iter().find(|l| l.0.stairhead);
        if let Some((l, _, at)) = low.cloned() {
            let msg = format!("{} is a stairhead and not the topmost level", l.name);
            let hint =
                "the roof of the house over a stair is above all others; else leave the word out";
            self.error(at, "E0152", msg, Some(hint.into()));
        }
        let half = |t: &Turned| t.x.is_empty() || t.y.is_empty();
        if self.grid.turned.iter().any(half) {
            let at = Loc {
                file: 0,
                span: Span { line: 1, col: 1 },
            };
            let msg = "a turned grid has axes of one direction only";
            let hint = "two lines with the same angle and point: grid x P..R … turned 30 at D/1, grid y 11..13 … turned 30 at D/1";
            self.error(at, "E0112", msg, Some(hint.into()));
        }
        let parts = self
            .grid
            .turned
            .iter_mut()
            .flat_map(|t| [&mut t.x, &mut t.y]);
        for ax in parts.chain([&mut self.grid.x, &mut self.grid.y]) {
            ax.sort_by(|a, b| a.position.total_cmp(&b.position));
        }
        let first = Loc {
            file: 0,
            span: Span { line: 1, col: 1 },
        };
        if self.grid.x.is_empty() || self.grid.y.is_empty() {
            let d = if self.grid.x.is_empty() { "x" } else { "y" };
            self.error(
                first,
                "E0112",
                format!("the grid has no {d} axes"),
                Some(format!(
                    "add e.g. `grid {d} {} every 7500`",
                    if d == "x" { "A..F" } else { "1..4" }
                )),
            );
        }
        if self.levels.is_empty() {
            self.error(
                first,
                "E0103",
                "the project has no levels",
                Some("add e.g. `level L00 at 0 use typical`".into()),
            );
        }
    }

    fn add_level(
        &mut self,
        seen: &mut HashMap<String, Loc>,
        file: usize,
        name: &Name,
        elevation: Mm,
        (template, part): (&Option<Name>, &Option<Name>),
    ) {
        let loc = Loc {
            file,
            span: name.span,
        };
        if seen.contains_key(&name.text) {
            self.error(
                loc,
                "E0102",
                format!("duplicate level \"{}\"", name.text),
                None,
            );
            return;
        }
        seen.insert(name.text.clone(), loc);
        let level = Level {
            name: name.text.clone(),
            elevation,
            part: part.as_ref().map(|p| p.text.clone()),
            stairhead: false,
        };
        self.levels.push((level, template.clone(), loc));
    }

    fn grid_stmt(
        &mut self,
        loc: Loc,
        dir: AxisDir,
        items: &[NameItem],
        (spacing, turned): (&Spacing, Option<&(f64, crate::lang::ast::AnchorPat)>),
    ) {
        let mut names = Vec::new();
        for it in items {
            match it {
                NameItem::One(n) => names.push(n.text.clone()),
                NameItem::Range(a, b) => match expand_range(&a.text, &b.text) {
                    Some(v) => names.extend(v),
                    None => {
                        let l = Loc {
                            file: loc.file,
                            span: a.span,
                        };
                        self.error(l, "E0109", format!("cannot count from \"{}\" to \"{}\"", a.text, b.text), Some("ranges count letters (A..F), numbers (1..4) or a prefix with numbers (X1..X9)".into()));
                        return;
                    }
                },
                NameItem::All(span) => {
                    let l = Loc {
                        file: loc.file,
                        span: *span,
                    };
                    self.error(
                        l,
                        "E0109",
                        "`*` cannot declare axes",
                        Some("name them: grid x A..F every 7500".into()),
                    );
                    return;
                }
            }
        }
        let positions: Vec<Mm> = match spacing {
            Spacing::Every { step, from } => {
                (0..names.len()).map(|i| from + step * i as Mm).collect()
            }
            Spacing::At(v) => {
                if v.len() != names.len() {
                    self.error(
                        loc,
                        "E0113",
                        format!("{} axes but {} positions", names.len(), v.len()),
                        Some("give one position per axis".into()),
                    );
                    return;
                }
                v.clone()
            }
        };
        let part = match turned.map(|t| self.part(loc.file, t)) {
            Some(None) => return,
            Some(at) => at,
            None => None,
        };
        for (name, position) in names.into_iter().zip(positions) {
            if self.grid.axis(&name).is_some() {
                self.error(loc, "E0102", format!("duplicate axis \"{name}\""), None);
                continue;
            }
            let (x, y) = match part {
                Some(i) => {
                    let t = &mut self.grid.turned[i];
                    (&mut t.x, &mut t.y)
                }
                None => (&mut self.grid.x, &mut self.grid.y),
            };
            match dir {
                AxisDir::X => x.push(Axis { name, position }),
                AxisDir::Y => y.push(Axis { name, position }),
            }
        }
    }

    /// The part turned by this angle about this point, a new one the first time.
    fn part(
        &mut self,
        file: usize,
        (degrees, at): &(f64, crate::lang::ast::AnchorPat),
    ) -> Option<usize> {
        let point = match &at.at {
            crate::lang::ast::PointPat::Grid(
                crate::lang::ast::NameItem::One(x),
                crate::lang::ast::NameItem::One(y),
            ) => self.grid.point(&GridRef::new(&x.text, &y.text)),
            _ => None,
        };
        let Some(mut q) = point else {
            let loc = Loc {
                file,
                span: at.span,
            };
            let msg = format!("{at} is no point of the grid above this line");
            let hint =
                "the grid of the building first, then grid x P..R every 6000 turned 30 at D/1";
            self.error(loc, "E0101", msg, Some(hint.into()));
            return None;
        };
        let (dx, dy) = at.offset.unwrap_or_default();
        q = Point2::new(q.x + dx, q.y + dy);
        let same = |t: &Turned| t.at == q && t.degrees == *degrees;
        if let Some(i) = self.grid.turned.iter().position(same) {
            return Some(i);
        }
        self.grid.turned.push(Turned {
            at: q,
            degrees: *degrees,
            x: Vec::new(),
            y: Vec::new(),
        });
        Some(self.grid.turned.len() - 1)
    }

    fn type_stmt(&mut self, file: usize, kind: Kind, name: &Name, props: &[Prop]) {
        let num = |k: &str| {
            props
                .iter()
                .find(|p| p.key == k)
                .and_then(|p| match p.value {
                    PropValue::Number(v) | PropValue::Of(v, _) => Some(v),
                    _ => None,
                })
        };
        let size = |k: &str| {
            props
                .iter()
                .find(|p| p.key == k)
                .and_then(|p| match p.value {
                    PropValue::Size(a, b) => Some((a, b)),
                    _ => None,
                })
        };
        let material = props
            .iter()
            .find_map(|p| match (&p.key, &p.value) {
                (&"material", PropValue::Word(w)) => Some(self.stuff(w)),
                _ => None,
            })
            .unwrap_or_default();
        let layers: Vec<Layer> = props
            .iter()
            .find_map(|p| match &p.value {
                PropValue::Layers(v) => Some(v.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let layers: Vec<Layer> = (layers.into_iter())
            .map(|l| Layer {
                material: self.stuff(&l.material),
                ..l
            })
            .collect();
        let heart = crate::model::core(&layers);
        let material = heart.map_or(material, |i| layers[i].material.clone());
        let thickness = match heart {
            Some(_) => layers.iter().map(Layer::total).sum(),
            None => num("thickness").unwrap_or_default(),
        };
        self.look_refs
            .extend(layers.iter().map(|l| (None, l.material.clone())));
        let section = || match (size("section"), num("diameter")) {
            (Some((width, depth)), _) => Section::Rect { width, depth },
            (None, d) => Section::Circle {
                diameter: d.unwrap_or_default(),
            },
        };
        let n = name.text.clone();
        let infill = props.iter().find_map(|p| match (&p.key, &p.value) {
            (&"infill", PropValue::Word(w)) => Some(w.as_str()),
            _ => None,
        });
        // the frame of a window or door: what the type says over the defaults
        let mut tight = None;
        let curtain = ["mullion", "every", "spandrel"].map(num);
        let head = props.iter().find_map(|p| match &p.value {
            PropValue::Of(_, w) => Some(w.clone()),
            _ => None,
        });
        let row = props.iter().find_map(|p| match &p.value {
            PropValue::Panels(all, shift) => Some((all, *shift)),
            _ => None,
        });
        let blades = [("fins", Blades::Fins), ("louvres", Blades::Louvres)]
            .into_iter()
            .find_map(|(k, b)| num(k).map(|thick| (thick, b)));
        let is = curtain.iter().any(Option::is_some) || row.is_some();
        let curtain = (kind == Kind::Wall && is).then(|| {
            let [mullion, every, spandrel] = curtain;
            Curtain {
                mullion: blades.map(|b| b.0).or(mullion).unwrap_or(50.0),
                blades: blades.map(|b| b.1),
                every: every.unwrap_or(1500.0),
                spandrel: spandrel.unwrap_or(0.0),
                head,
                panels: row.map_or_else(Vec::new, |(all, _)| {
                    let each = all.iter();
                    each.flat_map(|(w, n)| vec![w.clone(); *n as usize])
                        .collect()
                }),
                shift: row.map_or(0, |r| r.1 as usize),
            }
        });
        if let Some(c) = &curtain
            && c.blades.is_some()
            && (c.mullion <= 0.0 || c.every < 1.5 * c.mullion)
        {
            tight = Some(format!(
                "blades of {} every {} leave no room between them",
                c.mullion, c.every
            ));
        } else if let Some(c) = &curtain
            && (c.mullion <= 0.0 || c.every < 3.0 * c.mullion)
        {
            tight = Some(format!(
                "mullions of {} every {} leave no room for glass",
                c.mullion, c.every
            ));
        }
        let mut framed = |mut f: Frame, sill: bool| {
            if infill == Some("glass") {
                (f.glass, f.width) = (true, 90.0);
                f.material = "aluminium".into();
            }
            if !material.is_empty() {
                f.material = material.clone();
            }
            f.width = num("frame").unwrap_or(f.width);
            if let Some((a, b)) = size("panes") {
                f.panes = (a as u32, b as u32);
            }
            // a ribbon is judged by its widest pane
            let ribbon = num("every").map(|w| (w, num("height").unwrap_or_default()));
            let (w, h) = size("size").or(ribbon).unwrap_or_default();
            let (pw, ph) = f.pane(w, h, sill);
            if (ribbon.is_some() || w > 0.0 && h > 0.0) && (pw <= 0.0 || ph <= 0.0) {
                let (a, b) = f.panes;
                tight = Some(format!(
                    "a frame of {} leaves no room for {a}x{b} panes in {w}x{h}",
                    f.width
                ));
            }
            f
        };
        let word = |k: &str| {
            props.iter().find_map(|p| match &p.value {
                PropValue::Word(w) if p.key == k => Some(w.clone()),
                _ => None,
            })
        };
        let mut worn = Worn {
            look: word("look"),
            outside: word("outside"),
            inside: word("inside"),
        };
        // what is on the face of a layered type is what one sees
        if let ([first, .., last], None) = (&layers[..], &worn.look) {
            let face = |w: &mut Option<String>, l: &Layer| {
                w.get_or_insert_with(|| l.material.clone());
            };
            if kind == Kind::Wall {
                face(&mut worn.outside, first);
                face(&mut worn.inside, last);
            }
        }
        for p in props {
            let at = Loc { file, span: p.span };
            match &p.value {
                PropValue::Of(_, w) => self.look_refs.push((Some(at), w.clone())),
                PropValue::Panels(all, _) => {
                    let all = all.iter().map(|x| (Some(at), x.0.clone()));
                    self.look_refs.extend(all);
                }
                _ => {}
            }
            if let PropValue::Word(w) = &p.value
                && ["look", "outside", "inside", "material"].contains(&p.key)
            {
                let at = (p.key != "material").then_some(Loc { file, span: p.span });
                self.look_refs.push((at, w.clone()));
            }
        }
        let sided = props
            .iter()
            .find(|p| ["outside", "inside"].contains(&p.key));
        if let (Some(p), Some(_)) = (sided, &curtain) {
            let l = Loc { file, span: p.span };
            let hint = "`look` is for its mullions; `panels` names the glass";
            let msg = format!("a curtain wall has no {} look", p.key);
            self.error(l, "E0129", msg, Some(hint.into()));
        }
        let bears = props.iter().find(|p| p.key == "bears");
        if let Some((p, PropValue::Word(w))) = bears.map(|p| (p, &p.value)) {
            if curtain.is_some() && w.as_str() == "yes" {
                let l = Loc { file, span: p.span };
                let hint = "columns behind it carry; or a wall type of concrete, masonry or timber";
                self.error(
                    l,
                    "E0151",
                    "a curtain wall does not bear".to_string(),
                    Some(hint.into()),
                );
            }
            self.types.bears.insert(n.clone(), w.as_str() == "yes");
        }
        if let Some(d) = num("density") {
            self.types.density.insert((kind, n.clone()), d);
        }
        if let Some(w) = num("watts") {
            self.types.watts.insert(n.clone(), w);
        }
        if let Some(l) = num("litres") {
            self.types.litres.insert(n.clone(), l);
        }
        if let Some(w) = num("cools") {
            self.types.cools.insert(n.clone(), w);
        }
        if let Some(m3) = num("air") {
            self.types.moves.insert(n.clone(), m3);
        }
        if let Some(v) = num("recovers") {
            self.types.recovers.insert(n.clone(), v / 100.0);
        }
        if let Some(u) = num("u") {
            self.types.u.insert((kind, n.clone()), u);
        }
        if let Some(v) = num("g") {
            self.types.passes.insert((kind, n.clone()), v);
        }
        let fire = props.iter().find_map(|p| match &p.value {
            PropValue::Fire(x) => Some(x.clone()),
            _ => None,
        });
        if let Some(x) = fire {
            self.types.fire.insert((kind, n.clone()), x);
        }
        let sound = props.iter().find_map(|p| match &p.value {
            PropValue::Sound(x) => Some(x.clone()),
            _ => None,
        });
        if let Some(x) = sound {
            self.types.sound.insert((kind, n.clone()), x);
        }
        if worn != Worn::default() {
            self.types.worn.insert((kind, n.clone()), worn);
        }
        let medium = word("medium");
        let t = &mut self.types;
        let dup = match kind {
            Kind::Wall => t
                .wall
                .insert(
                    n,
                    WallType {
                        thickness,
                        material,
                        layers,
                        curtain,
                    },
                )
                .is_some(),
            Kind::Slab => t
                .slab
                .insert(
                    n,
                    SlabType {
                        thickness,
                        material,
                        layers,
                    },
                )
                .is_some(),
            Kind::Column => t
                .column
                .insert(
                    n,
                    ColumnType {
                        section: section(),
                        material,
                    },
                )
                .is_some(),
            Kind::Beam => t
                .beam
                .insert(
                    n,
                    BeamType {
                        section: section(),
                        material,
                    },
                )
                .is_some(),
            Kind::Door => {
                let (width, height) = size("size").unwrap_or_default();
                let slides = (props.iter())
                    .any(|p| p.key == "opens" && p.value == PropValue::Word("slide".into()));
                let mut frame = framed(Frame::door(width, height), false);
                frame.tracks = slides && frame.glass && frame.panes.0 > 1 && frame.width > 0.0;
                t.door
                    .insert(
                        n,
                        DoorType {
                            width,
                            height,
                            frame,
                            slides,
                            sill: num("sill").unwrap_or_default(),
                        },
                    )
                    .is_some()
            }
            Kind::Window => {
                // the windows get types of their own, as wide as they turn out
                let every = num("every");
                let width = every.unwrap_or_default();
                let height = num("height").unwrap_or_default();
                let (width, height) = size("size").unwrap_or((width, height));
                let sill = num("sill").unwrap_or_default();
                let mut frame = Frame::window(width, height);
                if every.is_some() {
                    frame.panes = (1, 1);
                }
                let frame = framed(frame, true);
                let opens = WINDOW_OPENS.into_iter().find(|w| {
                    let said = PropValue::Word(w.to_string());
                    props.iter().any(|p| p.key == "opens" && p.value == said)
                });
                t.window
                    .insert(
                        n,
                        WindowType {
                            width,
                            height,
                            every,
                            sill,
                            frame,
                            opens,
                        },
                    )
                    .is_some()
            }
            Kind::Railing => {
                let infill =
                    infill.and_then(|w| Infill::ALL.iter().find(|i| i.1 == w).map(|i| i.0));
                t.railing
                    .insert(
                        n,
                        RailingType {
                            height: num("height").unwrap_or_default(),
                            post: num("post").unwrap_or(40.0),
                            every: num("every").unwrap_or(1200.0),
                            infill: infill.unwrap_or(Infill::Bars),
                            material,
                        },
                    )
                    .is_some()
            }
            Kind::Stair => {
                let word = |k: &str| {
                    props.iter().find_map(|p| match &p.value {
                        PropValue::Word(w) if p.key == k => Some(w.as_str()),
                        _ => None,
                    })
                };
                let strings = word("strings").map(|w| self.stuff(w));
                if let Some(w) = &strings {
                    self.look_refs.push((None, w.clone()));
                }
                let usual = match material.as_str() {
                    "concrete" => 150.0,
                    _ => 45.0,
                };
                let of = StairType {
                    thickness: num("thickness").unwrap_or(usual),
                    open: word("steps") == Some("open"),
                    strings: strings.unwrap_or_else(|| material.clone()),
                    material,
                };
                self.types.stair.insert(n, of).is_some()
            }
            Kind::Lift => {
                let (width, depth) = size("size").unwrap_or_default();
                let door = props.iter().find_map(|p| match (&p.key, &p.value) {
                    (&"door", PropValue::Word(w)) => Some(w.clone()),
                    _ => None,
                });
                let lift = LiftType {
                    width,
                    depth,
                    height: num("height").unwrap_or(2200.0),
                    door: door.unwrap_or_default(),
                    persons: num("persons").unwrap_or_default() as u32,
                    speed: num("speed").unwrap_or_default(),
                };
                t.lift.insert(n, lift).is_some()
            }
            Kind::Footing => {
                let footing = FootingType {
                    size: size("size"),
                    width: num("width"),
                    thickness: num("thickness").unwrap_or_default(),
                    material,
                };
                t.footing.insert(n, footing).is_some()
            }
            Kind::Drain => {
                let drain = DrainType {
                    diameter: num("diameter").unwrap_or_default(),
                    gutter: size("gutter").unwrap_or((150.0, 100.0)),
                    material: match material.as_str() {
                        "" => "steel".into(),
                        _ => material,
                    },
                };
                t.drain.insert(n, drain).is_some()
            }
            Kind::Duct | Kind::Pipe | Kind::Tray => {
                let (width, depth) = size("section").unwrap_or_default();
                let section = match num("diameter") {
                    Some(diameter) => Section::Circle { diameter },
                    None => Section::Rect { width, depth },
                };
                let run = RunType {
                    section,
                    medium: medium.unwrap_or_default(),
                    sleeve: num("sleeve").unwrap_or(0.0),
                    material,
                };
                t.run.insert((kind, n), run).is_some()
            }
            Kind::Piece => {
                let said = |k: &str| {
                    props.iter().find_map(|p| match &p.value {
                        PropValue::Text(t) if p.key == k => Some(t.clone()),
                        _ => None,
                    })
                };
                let here = &self.files[file];
                let product = Product {
                    model: said("model").map(|m| join(here, &m)),
                    maker: said("maker"),
                    code: said("code"),
                    licence: said("licence"),
                    price: num("price"),
                    turn: num("turn").unwrap_or(0.0) as u32,
                    scale: num("scale").unwrap_or(1.0),
                    at: (here.clone(), name.span.line, name.span.col),
                };
                let own = ["model", "maker", "code", "licence", "price"];
                if props.iter().any(|p| own.contains(&p.key)) {
                    t.products.insert(n.clone(), product);
                }
                let usual = word("shape").or(Some(n.clone()));
                let mut made = usual.and_then(|w| PieceType::built_in(&w));
                if let Some(x) = &mut made {
                    (x.width, x.depth) = size("size").unwrap_or((x.width, x.depth));
                    x.height = num("height").unwrap_or(x.height);
                    if [x.width, x.depth, x.height]
                        .iter()
                        .any(|v| !(5.0..=20_000.0).contains(v))
                    {
                        tight = Some(format!(
                            "a piece of {}x{} and height {}",
                            x.width, x.depth, x.height
                        ));
                    }
                }
                made.is_some_and(|x| t.pieces.insert(n, x).is_some())
            }
            _ => false,
        };
        if let Some(msg) = tight {
            self.error(
                Loc {
                    file,
                    span: name.span,
                },
                "E0128",
                msg,
                Some(if kind == Kind::Wall {
                    "e.g. mullion 50 every 1500, or fins 50 every 600".into()
                } else if kind == Kind::Piece {
                    "millimetres: size width x depth, e.g. size 2200x950 height 800".into()
                } else {
                    "use a smaller `frame` or fewer `panes`".into()
                }),
            );
        }
        if dup {
            let l = Loc {
                file,
                span: name.span,
            };
            self.error(
                l,
                "E0102",
                format!("duplicate {kind} type \"{}\"", name.text),
                None,
            );
        }
    }

    /// One line of the site; what it needs from other lines is checked in `site`.
    fn site_stmt(&mut self, loc: Loc, x: &SiteStmt) {
        let look = match x {
            SiteStmt::Place(_)
            | SiteStmt::Pit(_)
            | SiteStmt::Climate(_)
            | SiteStmt::Cold(_)
            | SiteStmt::Hot(_)
            | SiteStmt::Months(_)
            | SiteStmt::Sun(_)
            | SiteStmt::Lights(_)
            | SiteStmt::Trees(_) => None,
            SiteStmt::Ground(g) => Some(&g.look),
            SiteStmt::Street(s) => Some(&s.look),
            SiteStmt::Neighbour(n) => Some(&n.look),
            SiteStmt::Patch(x) => Some(&x.look),
            SiteStmt::Approach(x) => Some(&x.look),
            SiteStmt::Edging(x) => Some(&x.look),
        };
        if let Some(w) = look {
            self.look_refs.push((Some(loc), w.clone()));
        }
        let twice = match x {
            SiteStmt::Pit(x) => self.site.pit.replace(*x).map(|_| "`site pit`"),
            SiteStmt::Climate(n) => {
                let old = self.site.climate.replace(*n);
                old.map(|_| "`site climate`")
            }
            SiteStmt::Cold(t) => self.site.cold.replace(*t).map(|_| "`site cold`"),
            SiteStmt::Hot(t) => self.site.hot.replace(*t).map(|_| "`site hot`"),
            SiteStmt::Months(v) => self.site.months.replace(*v).map(|_| "`site months`"),
            SiteStmt::Sun(v) => self.site.sun.replace(*v).map(|_| "`site sun`"),
            SiteStmt::Place(p) => self.site.place.replace(*p).map(|_| "`site latitude`"),
            SiteStmt::Ground(g) => {
                let old = self.site.ground.replace(g.clone());
                old.map(|_| "`site ground`")
            }
            SiteStmt::Street(s) => {
                let old = self.site.streets.iter().any(|x| x.side == s.side);
                self.site.streets.push(s.clone());
                old.then_some("street on this side")
            }
            SiteStmt::Trees(t) => {
                // rows behind each other have a `gap` each
                let same =
                    |x: &crate::model::Trees| x.side == t.side && x.gap == t.gap && x.by == t.by;
                if let Some(b) = &t.by {
                    self.alone.push((loc, b.name.clone()));
                }
                let old = self.site.trees.iter().any(same);
                self.site.trees.push(t.clone());
                old.then_some(match t.by {
                    Some(_) => "tree at this corner",
                    None => "row of trees on this side with this `gap`",
                })
            }
            SiteStmt::Edging(x) => {
                let from = (self.files[loc.file].clone(), loc.span.line, loc.span.col);
                self.site
                    .edgings
                    .push(crate::model::Edging { from, ..x.clone() });
                None
            }
            SiteStmt::Lights(x) => {
                // `type lamp` lines are all read later
                if let Some(l) = &x.lamp {
                    self.lit.push((loc, l.clone()));
                }
                let from = (self.files[loc.file].clone(), loc.span.line, loc.span.col);
                self.site
                    .lights
                    .push(crate::model::Lights { from, ..x.clone() });
                None
            }
            SiteStmt::Approach(x) => {
                self.approaches.push((loc, x.clone()));
                None
            }
            SiteStmt::Patch(x) => {
                self.site.patches.push(x.clone());
                self.patches_at.push(loc);
                None
            }
            SiteStmt::Neighbour(n) => {
                self.site.neighbours.push(n.clone());
                None
            }
        };
        if let Some(what) = twice {
            self.error(loc, "E0130", format!("second {what}"), None);
        }
        if !matches!(
            x,
            SiteStmt::Place(_)
                | SiteStmt::Climate(_)
                | SiteStmt::Cold(_)
                | SiteStmt::Hot(_)
                | SiteStmt::Months(_)
                | SiteStmt::Sun(_)
        ) {
            self.site_at.get_or_insert(loc);
        }
    }

    /// Streets and neighbours lie along the plot, and the plot around the grid.
    fn check_site(&mut self) {
        let Some(l) = self.site_at else { return };
        if self.site.ground.is_none() {
            let msg = "a street, neighbour, tree, hedge, fence, bed, light, pool, paving or pit without `site ground`";
            let hint = "say how far the plot reaches beyond the outer axes: site ground 8000";
            self.error(l, "E0130", msg, Some(hint.into()));
        } else if self.grid.x.is_empty() || self.grid.y.is_empty() {
            let msg = "the plot is measured from the outer axes, and there is no grid";
            self.error(l, "E0130", msg, None);
        } else if let (Some(f), Some((a, b))) = (
            self.site.ground.as_ref().and_then(|g| g.falls),
            self.site.plot(&self.grid),
        ) {
            let way = f.to.dir();
            let deep = way.x.abs() * (b.x - a.x) + way.y.abs() * (b.y - a.y);
            if f.by > deep {
                let msg = format!(
                    "ground that falls {} on {deep} mm is steeper than 45 degrees",
                    f.by
                );
                let hint = "`falls` is the height from edge to edge of the plot, in mm";
                self.error(l, "E0031", msg, Some(hint.into()));
            }
        }
        self.check_patches();
    }

    /// Pools and paving lie in the plot, and what is higher or lower than the ground is held there;
    /// a pool lies in one place with what is round it.
    fn check_patches(&mut self) {
        let (site, grid) = (&self.site, &self.grid);
        let Some((a, b)) = site.plot(grid) else {
            return;
        };
        let all: Vec<_> = site.patches.iter().map(|x| (x.place(grid), x)).collect();
        let mut wrong = Vec::new();
        for (i, (r, x)) in all.iter().enumerate() {
            let Some((c, d)) = r else { continue };
            let rim = x.rim.unwrap_or(0.0);
            let what = if x.rim.is_some() { "pool" } else { "paving" };
            let round = rim + x.wall.unwrap_or(0.0);
            let (c, d) = ((c.x - round, c.y - round), (d.x + round, d.y + round));
            if c.0 < a.x || c.1 < a.y || d.0 > b.x || d.1 > b.y {
                let hint =
                    "a larger `site ground` on this side, or a smaller `gap`, `size` or `at`";
                wrong.push((i, format!("the {what} reaches beyond the plot"), hint));
            }
            for (s, y) in &all {
                let Some((e, f)) = s.filter(|_| x.rim.is_some() && y.rim.is_none()) else {
                    continue;
                };
                let apart = d.0 <= e.x || f.x <= c.0 || d.1 <= e.y || f.y <= c.1;
                let within = c.0 >= e.x && c.1 >= e.y && d.0 <= f.x && d.1 <= f.y;
                if !apart && !within {
                    let hint = "the pool with its rim stands whole in the paving or beside it";
                    wrong.push((
                        i,
                        "the pool lies across the edge of the paving".into(),
                        hint,
                    ));
                }
            }
        }
        // earth beside paving that nothing holds, and where one could fall down it
        let p = Project {
            grid: grid.clone(),
            site: site.clone(),
            ..Project::default()
        };
        let mut loose = Vec::new();
        for (i, x) in site.patches.iter().enumerate() {
            if x.rim.is_some() {
                continue;
            }
            let steps: Vec<_> = p.beside(x).into_iter().filter(Beside::steps).collect();
            let Some(worst) = steps.iter().max_by(|a, b| a.drop().total_cmp(&b.drop())) else {
                continue;
            };
            let sides: Vec<&str> = steps.iter().map(|b| b.side.name()).collect();
            let (deep, on) = (worst.drop().round(), sides.join(", "));
            if x.wall.is_none() {
                let msg = format!(
                    "nothing holds the earth beside the paving: up to {deep} mm of it ({on})"
                );
                let hint =
                    "`wall 250` puts walls there, `level <mm>` lays the paving higher or lower";
                loose.push((i, "W0569", msg, hint));
            } else if x.guard.is_none() && deep >= FALL {
                let msg = format!("one can fall {deep} mm at the edge of the paving ({on})");
                loose.push((i, "W0570", msg, "`guard 1000` puts one on its walls"));
            }
        }
        for (i, msg, hint) in wrong {
            self.error(self.patches_at[i], "E0031", msg, Some(hint.into()));
        }
        for (i, code, msg, hint) in loose {
            self.warning(self.patches_at[i], code, msg, Some(hint.into()));
        }
    }

    /// Lays the paths that are named by their doors.
    fn approach(&mut self, p: &mut Project) {
        for (loc, x) in std::mem::take(&mut self.approaches) {
            match p.approach(&x) {
                Ok(all) => {
                    self.patches_at.extend(all.iter().map(|_| loc));
                    p.site.patches.extend(all);
                }
                Err((msg, hint)) => self.error(loc, "E0031", msg, Some(hint)),
            }
        }
        if let Some((i, door, without, (at, long))) = p.misses() {
            let x = &p.site.patches[i];
            let msg = format!(
                "the paving lies before a part of the door {door} only: {:.1} m of it are on the lawn",
                without / 1000.0
            );
            let hint = format!(
                "`size {:.0}x{} at {:.0}` goes past the whole door",
                long.ceil(),
                x.size.1,
                at.floor()
            );
            self.warning(self.patches_at[i], "W0640", msg, Some(hint));
        }
        if let Some((i, door, far)) = p.astray() {
            let side = p.site.patches[i].side.name();
            let msg = format!(
                "the paving from the {side} street ends at a wall: the door {door} is {:.1} m beside it",
                far / 1000.0
            );
            let hint =
                format!("`site path to {door}` in its place leads from the street to the door");
            self.warning(self.patches_at[i], "W0639", msg, Some(hint));
        }
    }

    /// A room on the roof of the house over a stair makes it a storey.
    fn check_head(&mut self, p: &Project) {
        let Some(l) = p.levels.iter().find(|l| l.stairhead) else {
            return;
        };
        if let Some(e) = p.elements_on(&l.name).find(|e| e.kind() == Kind::Space)
            && let Some(at) = self.levels.iter().find(|x| x.0.name == l.name)
        {
            let msg = format!("{} is a stairhead, and {} is a room on it", l.name, e.id());
            let hint =
                "the rooms in the house are on the roof, the level below; else leave the word out";
            self.error(at.2, "E0152", msg, Some(hint.into()));
        }
    }

    /// `site lights … lamp POST` names a `type lamp`.
    fn check_lit(&mut self) {
        for (loc, n) in std::mem::take(&mut self.alone) {
            let all = self.site.patches.iter().filter_map(|x| x.region.as_deref());
            let pool = self.site.patches.iter().any(|x| x.rim.is_some());
            let all = all.chain(pool.then_some("pool")).chain(["house"]);
            let all: Vec<&str> = all.collect();
            if !all.contains(&n.as_str()) {
                let msg = format!("no paving is called \"{n}\"");
                let hint = format!(
                    "there are {}; a name: site paving south size 6000x4000 as patio",
                    all.join(", ")
                );
                self.error(loc, "E0031", msg, Some(hint));
            }
        }
        for (loc, l) in std::mem::take(&mut self.lit) {
            if !self.types.lamps.contains_key(&l) {
                let msg = format!("unknown type lamp \"{l}\"");
                let hint = format!("type lamp {l} lumens 600 watts 7");
                self.error(loc, "E0031", msg, Some(hint));
            }
        }
    }

    /// Steps, drives and ramps from paving: whether they come down to the ground, and what lies in their way.
    fn check_ways(&mut self, p: &Project) {
        let mut wrong = Vec::new();
        for (i, x) in p.site.patches.iter().enumerate() {
            let mut own: Vec<(Point2, Point2)> = Vec::new();
            for w in &x.ways {
                let what = w.word();
                let path = match p.path(x, w) {
                    Ok(path) => path,
                    Err(why) => {
                        let hint = match w.kind {
                            Descent::Ramp => {
                                "another side, along the building for more length, `at` or `level`; `rule ramp slope max 10 for people` sets another limit"
                            }
                            Descent::Drive => {
                                "another side, `width`, `at` or `level`; `rule ramp slope max 20` sets another limit; or `steps`"
                            }
                            Descent::Steps => {
                                "another side, `width`, `at` or `level`; more ground on this side; or `to street`, from edge to edge"
                            }
                        };
                        let msg = format!("{what} {}: {why}", w.side.name());
                        wrong.push((i, msg, hint));
                        continue;
                    }
                };
                // what else lies there
                let ring = path.ring((0.0, path.width), (0.0, path.reach().max(1.0)));
                let lo = |f: fn(&Point2) -> Mm| ring.iter().map(f).fold(Mm::MAX, Mm::min);
                let hi = |f: fn(&Point2) -> Mm| ring.iter().map(f).fold(Mm::MIN, Mm::max);
                let (c, d) = (
                    Point2::new(lo(|q| q.x), lo(|q| q.y)),
                    Point2::new(hi(|q| q.x), hi(|q| q.y)),
                );
                let meet = |(e, f): (Point2, Point2)| {
                    c.x < f.x - 1.0 && e.x < d.x - 1.0 && c.y < f.y - 1.0 && e.y < d.y - 1.0
                };
                let other = p.site.patches.iter().enumerate().filter(|(k, _)| *k != i);
                let other = other.filter_map(|(_, y)| p.patch(y));
                if other.chain(own.iter().copied()).any(meet) {
                    let msg = format!("{what} {}: something else lies there", w.side.name());
                    wrong.push((i, msg, "another `at`, `width` or side"));
                }
                own.push((c, d));
            }
        }
        for (i, msg, hint) in wrong {
            self.error(self.patches_at[i], "E0031", msg, Some(hint.into()));
        }
    }

    /// The `style` line, or the style asked for on the command line.
    fn style(&mut self, stmts: &[FileStmt], asked: Option<&str>) {
        let mut own: Option<(&Name, &[(Name, Name)])> = None;
        let mut at = Loc {
            file: 0,
            span: Span { line: 1, col: 1 },
        };
        for s in stmts {
            let StmtKind::Style { name, sets } = &s.kind else {
                continue;
            };
            if own.is_some() {
                let l = Loc {
                    file: s.file,
                    span: s.span,
                };
                let hint =
                    "a model has one style; `finish` and `look` change single rooms and pieces";
                self.error(l, "E0102", "second `style` line", Some(hint.into()));
                continue;
            }
            own = Some((name, sets));
            at = Loc {
                file: s.file,
                span: name.span,
            };
            for (_, w) in sets {
                let l = Loc {
                    file: s.file,
                    span: w.span,
                };
                self.look_refs.push((Some(l), w.text.clone()));
            }
        }
        let Some(name) = asked.or(own.map(|o| o.0.text.as_str())) else {
            return;
        };
        let bare = Style::default();
        let base = match styles().iter().find(|s| s.name == name) {
            Some(s) => s,
            None if name == OWN => &bare,
            None => {
                let names: Vec<&str> = styles().iter().map(|s| s.name.as_str()).collect();
                let all = names.join(", ");
                let hint = format!("styles: {all}; or {OWN}, with looks of your own after `:`");
                self.error(at, "E0143", format!("no style \"{name}\""), Some(hint));
                return;
            }
        };
        let sets = own.map_or(&[][..], |o| o.1).iter();
        let sets: Vec<(String, String)> = sets
            .map(|(a, b)| (a.text.clone(), b.text.clone()))
            .collect();
        self.types.wear(base, &sets);
    }

    /// Looks a type asks for must exist; looks nothing asks for are pointed out.
    fn check_looks(&mut self) {
        let refs = std::mem::take(&mut self.look_refs);
        for (at, w) in &refs {
            let known = self.types.looks.contains_key(w) || Finish::built_in(w).is_some();
            if let (Some(l), false) = (at, known) {
                let msg = format!("unknown look \"{w}\"");
                let hint = match self.types.looks.is_empty() {
                    true => format!("declare it: look {w} colour \"9a4b3c\" rough 0.9"),
                    false => {
                        let names: Vec<&str> =
                            self.types.looks.keys().map(String::as_str).collect();
                        format!("looks: {}; or a material word", names.join(", "))
                    }
                };
                self.error(*l, "E0129", msg, Some(hint));
            }
        }
        for (l, name) in std::mem::take(&mut self.looks_at) {
            if !refs.iter().any(|r| r.1 == name) && Finish::built_in(&name).is_none() {
                let msg = format!("nothing uses look \"{name}\"");
                let hint = format!("e.g. type wall … look {name}, or outside {name}");
                self.warning(l, "W0004", msg, Some(hint));
            }
        }
    }

    /// A finish for rooms there are none of, once there are rooms. Returns the lines that mean less
    /// than a use on all levels.
    fn check_finishes(&mut self, elements: &[Element]) -> Vec<FinishOn> {
        let rooms: Vec<(&Element, &str)> = elements
            .iter()
            .filter_map(|e| match &e.data {
                ElementData::Space(s) if !s.massing => Some((e, s.usage.as_str())),
                _ => None,
            })
            .collect();
        let mut uses: Vec<&str> = rooms.iter().map(|r| r.1).collect();
        uses.sort_unstable();
        uses.dedup();
        let mut near = Vec::new();
        for (l, u) in std::mem::take(&mut self.finishes_at) {
            if uses.is_empty() || uses.contains(&u.as_str()) {
                continue;
            }
            if rooms.iter().any(|r| r.0.name == u) {
                let finish = self.types.finishes.remove(&u).unwrap_or_default();
                near.push(FinishOn {
                    loc: l,
                    word: u,
                    levels: None,
                    finish,
                });
                continue;
            }
            let msg = format!("no space is used as \"{u}\"");
            self.warning(l, "W0005", msg, Some(rooms_hint(&uses, &rooms, &u)));
        }
        for x in std::mem::take(&mut self.finishes_on) {
            let there =
                |r: &&(&Element, &str)| (r.1 == x.word || r.0.name == x.word) && x.on(&r.0.level);
            if !uses.is_empty() && !rooms.iter().any(|r| there(&r)) {
                let msg = format!("no space there is called or used as \"{}\"", x.word);
                let hint = rooms_hint(&uses, &rooms, &x.word);
                self.warning(x.loc, "W0005", msg, Some(hint));
                continue;
            }
            near.push(x);
        }
        near
    }

    /// What single rooms wear: of each part the nearest line counts, that of the room before that of its
    /// use on the level before that of its use.
    fn wear_rooms(&mut self, elements: &[Element], near: Vec<FinishOn>) {
        for e in elements {
            let ElementData::Space(s) = &e.data else {
                continue;
            };
            if s.massing {
                continue;
            }
            let own = |x: &&FinishOn| x.on(&e.level) && (x.word == e.name || x.word == s.usage);
            let mut of: Vec<&FinishOn> = near.iter().filter(own).collect();
            if of.is_empty() {
                continue;
            }
            // the last of two lines as near counts
            of.sort_by_key(|x| (x.word == e.name && x.word != s.usage, x.levels.is_some()));
            let mut f = self.types.finishes.get(&s.usage).cloned();
            let f = f.get_or_insert_default();
            for x in of {
                let x = &x.finish;
                if x.ceiling.is_some() {
                    (f.drop, f.border) = (x.drop, x.border);
                }
                if x.floor.is_some() {
                    (f.takes, f.warm) = (x.takes, x.warm);
                }
                for (to, from) in [
                    (&mut f.floor, &x.floor),
                    (&mut f.walls, &x.walls),
                    (&mut f.ceiling, &x.ceiling),
                    (&mut f.skirting, &x.skirting),
                ] {
                    if from.is_some() {
                        to.clone_from(from);
                    }
                }
            }
            self.types.rooms.insert(e.id().to_string(), f.clone());
        }
    }

    /// W0102, but not where a floor bows or steps out beyond the grid.
    fn check_outside(&mut self, elements: &[Element]) {
        let points = std::mem::take(&mut self.outside);
        if points.is_empty() {
            return;
        }
        let floors: Vec<Vec<Point2>> = elements
            .iter()
            .filter_map(|e| match &e.data {
                ElementData::Slab(s) => s.boundary.iter().map(|a| self.grid.resolve(a)).collect(),
                _ => None,
            })
            .collect();
        for (loc, q, msg) in points {
            if !floors.iter().any(|f| elements::contains(f, q)) {
                self.warning(
                    loc,
                    "W0102",
                    msg,
                    Some("check the sign of the offset".into()),
                );
            }
        }
    }

    /// Second pass: templates expanded per level, overrides applied, hosts resolved.
    fn build(&mut self, stmts: &'a [FileStmt]) -> Project {
        self.check_looks();
        self.check_site();
        self.walked = walked(stmts);
        let (elements, loads, shafts, homes, units) = elements::build(self, stmts);
        self.check_outside(&elements);
        let rooms = self.check_finishes(&elements);
        if !self.types.style.is_empty() {
            for e in &elements {
                if let ElementData::Space(s) = &e.data
                    && !s.massing
                {
                    self.types.wear_room(&s.usage);
                }
            }
        }
        self.wear_rooms(&elements, rooms);
        self.check_loads(stmts, &elements, &loads);
        let sections = self.sections(stmts);
        let (shots, tours) = self.shots(stmts, &elements);
        let (limits, by) = self.limits(stmts, &elements);
        let mut services = self.services(&limits, &elements);
        let rules = self.rules(&limits, &elements);
        self.unmet(stmts, &elements);
        let ratio = self.ratio(&limits, &by, &elements);
        let quotas = self.quotas(&limits, &by);
        let people = self.people(&limits, &elements);
        self.conducts(stmts);
        self.lamps(stmts);
        self.check_lit();
        let heat = self.heat(&limits);
        let (fires, sounds, calms) = self.parts(stmts, &limits, &elements);
        let demand = self.demand(&limits, &elements);
        self.check_homes(stmts, &elements);
        self.check_units(stmts, &elements, (&units, &homes));
        let shares = self.shares(stmts);
        for d in demand
            .iter()
            .filter(|d| crate::model::unit(&d.medium).is_some())
        {
            for u in &d.uses {
                services.take(u, &d.medium);
            }
        }
        let (language, labels) = self.words(stmts, &elements);
        let office = self.office(stmts);
        let title = self.title(stmts);
        let boards = self.boards(stmts, &elements, &sections, &shots);
        let mut project = Project {
            by_level: Default::default(),
            name: self.name.clone().unwrap_or_default(),
            language,
            labels,
            levels: self.levels.iter().map(|l| l.0.clone()).collect(),
            grid: self.grid.clone(),
            types: self.types.clone(),
            elements,
            sections,
            site: self.site.clone(),
            shots,
            tours,
            loads,
            rules,
            homes,
            units,
            shares,
            office,
            title,
            boards,
            sheets: Vec::new(),
            points: Vec::new(),
            people,
            demand,
            by,
            heat,
            fires,
            sounds,
            ratio,
            quotas,
            calms,
            compartments: compartments(&limits),
            exits: exits(&limits),
            shafts,
            services,
            works: None,
        };
        self.approach(&mut project);
        self.check_head(&project);
        project.sheets = self.sheets(stmts, &project);
        project.points = self.points(stmts, &project);
        self.check_ways(&project);
        project
    }

    /// `needs` and `rule` lines with those of the packs behind them, and where rules come from. A line
    /// of a pack goes where the model has one for the same measure and use, and says nothing about
    /// uses the model does not have.
    fn limits(
        &mut self,
        stmts: &[FileStmt],
        elements: &[Element],
    ) -> (Vec<FileStmt>, Vec<crate::model::Origin>) {
        /// The measure in words, and what it is for.
        fn says(k: &mut StmtKind) -> Option<(String, &mut Vec<Name>)> {
            Some(match k {
                StmtKind::Rule {
                    kind,
                    measure,
                    types,
                    ..
                } => match kind {
                    Kind::Space => (format!("room {measure}"), types),
                    k => (format!("{k} {measure}"), types),
                },
                StmtKind::RoomHeight { uses, .. } => ("room height".into(), uses),
                StmtKind::RoomPassage { uses, .. } => ("room passage".into(), uses),
                StmtKind::RoomShaft { media, .. } => ("room shaft".into(), media),
                StmtKind::Quiet { uses, .. } => ("quiet".into(), uses),
                StmtKind::WetOver { uses } => ("wet over".into(), uses),
                StmtKind::Ratio {
                    uses, below, apart, ..
                } => (crate::model::Uncounted::measure(*below, *apart), uses),
                StmtKind::Quota { of, uses, .. } => (of.measure(), uses),
                StmtKind::Circuit { of, uses, .. } => (format!("circuit {of}"), uses),
                StmtKind::Circuits { of, uses, .. } => (format!("circuits {of}"), uses),
                StmtKind::Heat { part, types, .. } => (format!("heat {part}"), types),
                StmtKind::Part {
                    kind,
                    least,
                    types,
                    between,
                    ..
                } => match between {
                    Some(b) => {
                        let side = |s: &[Name]| {
                            let all: Vec<&str> = s.iter().map(|n| n.text.as_str()).collect();
                            all.join(", ")
                        };
                        let what = format!(
                            "{kind} {} between {} and {}",
                            least.word(),
                            side(&b[0]),
                            side(&b[1])
                        );
                        (what, types)
                    }
                    None => (format!("{kind} {}", least.word()), types),
                },
                StmtKind::Exit { of, from, uses, .. } => match *from > 0.0 {
                    true => (format!("exit {of} from {from}"), uses),
                    false => (format!("exit {of}"), uses),
                },
                StmtKind::Compartment { of, uses, .. } => (format!("compartment {of}"), uses),
                _ => return None,
            })
        }
        let (mut out, mut by, mut own) = (Vec::new(), Vec::new(), Vec::new());
        let words = |v: &[Name]| -> Vec<String> { v.iter().map(|n| n.text.clone()).collect() };
        let mut packs: Vec<(&FileStmt, &Name)> = Vec::new();
        let storeys = crate::model::storeys(
            &self.levels.iter().map(|l| l.0.clone()).collect::<Vec<_>>(),
            elements,
        );
        let high = crate::model::height(
            &self.levels.iter().map(|l| l.0.clone()).collect::<Vec<_>>(),
            elements,
        );
        let lifts = elements.iter().any(|e| e.kind() == Kind::Lift);
        // which of the lines for one thing holds here: the one with the narrowest `from … storeys`
        fn when(k: &StmtKind) -> Option<When> {
            match k {
                StmtKind::By { rule, .. } => when(rule),
                StmtKind::Rule { when, .. }
                | StmtKind::Heat { when, .. }
                | StmtKind::Part { when, .. }
                | StmtKind::Exit { when, .. }
                | StmtKind::Compartment { when, .. } => Some(*when),
                _ => None,
            }
        }
        let rank = |w: When| {
            let tall = (w.storeys.unwrap_or(0), w.high.unwrap_or(0));
            (tall, w.no_lift, w.climate.is_some())
        };
        let climate = self.site.climate;
        let holds = |k: &StmtKind, all: &[&StmtKind]| {
            let applies = |w: When| {
                let here = |(a, b): (u8, u8)| climate.is_some_and(|c| a <= c && c <= b);
                w.storeys.is_none_or(|n| storeys >= n)
                    && w.high.is_none_or(|h| high >= f64::from(h) - 0.5)
                    && !(w.no_lift && lifts)
                    && w.climate.is_none_or(here)
            };
            let key = |k: &StmtKind| {
                let mut k = match k {
                    StmtKind::By { rule, .. } => (**rule).clone(),
                    k => k.clone(),
                };
                says(&mut k).map(|(m, uses)| (m, words(uses)))
            };
            when(k).is_none_or(|w| {
                let mut others = all.iter().filter_map(|o| Some((when(o)?, key(o))));
                applies(w) && !others.any(|(o, k2)| applies(o) && rank(o) > rank(w) && k2 == key(k))
            })
        };
        let mine: Vec<&StmtKind> = stmts.iter().map(|s| &s.kind).collect();
        for s in stmts.iter().filter(|s| holds(&s.kind, &mine)) {
            let (mut kind, from) = match &s.kind {
                StmtKind::By { rule, by } => ((**rule).clone(), Some(by)),
                StmtKind::Rules(n) => {
                    packs.push((s, n));
                    continue;
                }
                k => (k.clone(), None),
            };
            if let Some((measure, uses)) = says(&mut kind) {
                own.push((measure.clone(), words(uses)));
                if let Some(from) = from {
                    by.push((measure, words(uses), from.clone()));
                }
            } else if !matches!(
                kind,
                StmtKind::Needs { .. } | StmtKind::People { .. } | StmtKind::Demand { .. }
            ) {
                continue;
            }
            let (file, span) = (s.file, s.span);
            out.push(FileStmt { file, span, kind });
        }
        let used = |u: &str| {
            if matches!(u, "half" | "one" | "home") || crate::model::Uncounted::PARTS.contains(&u) {
                return true; // of the lifts; a stair in a home; what `rule ratio` takes
            }
            let is = |e: &Element| matches!(&e.data, ElementData::Space(s) if s.usage == u);
            elements.iter().any(is)
        };
        for (i, (s, name)) in packs.iter().enumerate() {
            let (file, span) = (s.file, name.span);
            let Some(pack) = crate::model::PACKS.iter().find(|p| p.name == name.text) else {
                let names: Vec<&str> = crate::model::PACKS.iter().map(|p| p.name).collect();
                let hint = format!(
                    "packs: {}; or write `rule` lines of your own",
                    names.join(", ")
                );
                let msg = format!("no rules \"{name}\"");
                self.error(Loc { file, span }, "E0144", msg, Some(hint));
                continue;
            };
            if i > 0 {
                let hint = "a model has one pack; `rule` lines of its own go before it";
                self.error(
                    Loc { file, span },
                    "E0102",
                    "second `rules` line",
                    Some(hint.into()),
                );
                continue;
            }
            let lines = pack.rules();
            let theirs: Vec<&StmtKind> = lines.iter().collect();
            for k in lines.iter().filter(|k| holds(k, &theirs)) {
                let StmtKind::By { rule, by: from } = k else {
                    continue;
                };
                let mut kind = (**rule).clone();
                let Some((measure, uses)) = says(&mut kind) else {
                    continue;
                };
                let same = || own.iter().filter(|o| o.0 == measure);
                if measure == "quiet" && same().next().is_some() {
                    continue; // what the model says of quiet is all of it
                }
                let all = uses.is_empty();
                // a line of the model for all stairs is for those inside a home too
                let theirs = |u: &str| {
                    let mut own = same();
                    own.any(|o| o.1.iter().any(|w| w == u) || (u == "home" && o.1.is_empty()))
                };
                uses.retain(|u| used(&u.text) && !theirs(&u.text));
                if uses.is_empty() && (!all || same().any(|o| o.1.is_empty())) {
                    continue;
                }
                by.push((measure, words(uses), format!("{from}, rules {name}")));
                if let StmtKind::Quiet { from, .. } = &mut kind {
                    let any = |w: &str| matches!(w, "lift" | "riser" | "wet") || used(w);
                    from.retain(|n| any(&n.text));
                }
                out.push(FileStmt { file, span, kind });
            }
        }
        (out, by)
    }

    /// `rule heat` lines: of types that exist, and one for each.
    fn heat(&mut self, stmts: &[FileStmt]) -> Vec<HeatRule> {
        let mut out: Vec<HeatRule> = Vec::new();
        for s in stmts {
            let StmtKind::Heat {
                part, max, types, ..
            } = &s.kind
            else {
                continue;
            };
            let at = |span: Span| Loc { file: s.file, span };
            let (_, kind) = HEAT_PARTS
                .into_iter()
                .find(|x| x.0 == *part)
                .expect("the parser knows the parts");
            let t = &self.types;
            let known: Vec<String> = match kind {
                Kind::Wall => t.wall.keys().cloned().collect(),
                Kind::Slab => t.slab.keys().cloned().collect(),
                Kind::Window => t.window.keys().cloned().collect(),
                _ => t.door.keys().cloned().collect(),
            };
            for n in types.iter().filter(|n| !known.contains(&n.text)) {
                let msg = format!("unknown {kind} type \"{}\"", n.text);
                let hint = format!("{kind} types: {}", known.join(", "));
                self.error(at(n.span), "E0104", msg, Some(hint));
            }
            let types: Vec<String> = types.iter().map(|n| n.text.clone()).collect();
            let same = |o: &HeatRule| {
                o.part == *part
                    && (o.types.is_empty() && types.is_empty()
                        || o.types.iter().any(|x| types.contains(x)))
            };
            if out.iter().any(same) {
                let msg = format!("a second rule for the heat of the same {part}");
                self.error(at(s.span), "E0102", msg, Some("write one line".into()));
            }
            out.push(HeatRule {
                part,
                max: *max,
                types,
            });
        }
        out
    }

    /// `rule … fire` and `rule … sound` lines; those of a pack may speak of rooms the model does not have.
    fn parts(&mut self, own: &[FileStmt], stmts: &[FileStmt], elements: &[Element]) -> Asks {
        let uses: BTreeSet<&str> = (elements.iter())
            .filter_map(|e| match &e.data {
                ElementData::Space(s) => Some(s.usage.as_str()),
                _ => None,
            })
            .collect();
        for s in own {
            let rule = match &s.kind {
                StmtKind::By { rule, .. } => rule,
                k => k,
            };
            let StmtKind::Part {
                kind,
                types,
                between,
                ..
            } = rule
            else {
                continue;
            };
            let at = |span: Span| Loc { file: s.file, span };
            let t = &self.types;
            let known: Vec<String> = match kind {
                Kind::Wall => t.wall.keys().cloned().collect(),
                Kind::Slab => t.slab.keys().cloned().collect(),
                Kind::Column => t.column.keys().cloned().collect(),
                Kind::Beam => t.beam.keys().cloned().collect(),
                Kind::Window => t.window.keys().cloned().collect(),
                _ => t.door.keys().cloned().collect(),
            };
            for n in types.iter().filter(|n| !known.contains(&n.text)) {
                let msg = format!("unknown {kind} type \"{}\"", n.text);
                let hint = format!("{kind} types: {}", known.join(", "));
                self.error(at(n.span), "E0104", msg, Some(hint));
            }
            for n in between.iter().flatten().flatten() {
                let word = n.text.as_str();
                if !["home", "others", "outside"].contains(&word) && !uses.contains(word) {
                    let all: Vec<&str> = uses.iter().copied().collect();
                    let msg = format!("no room is used as {word}");
                    let hint = format!("home, others, outside, or a use: {}", all.join(", "));
                    self.error(at(n.span), "E0111", msg, Some(hint));
                }
            }
        }
        let text = |n: &Name| n.text.clone();
        let (mut fires, mut sounds, mut calms) = (Vec::new(), Vec::new(), Vec::new());
        for s in stmts {
            let StmtKind::Part {
                kind,
                least,
                types,
                between,
                ..
            } = &s.kind
            else {
                continue;
            };
            let kind = *kind;
            let types = types.iter().map(text).collect();
            let sides = |b: &[Vec<Name>; 2]| b.each_ref().map(|s| s.iter().map(text).collect());
            let between = between.as_ref().map(sides);
            match least.clone() {
                Asked::Fire(least) => fires.push(PartRule {
                    kind,
                    least,
                    types,
                    between,
                }),
                Asked::Room(least) => calms.push(PartRule {
                    kind,
                    least,
                    types,
                    between,
                }),
                Asked::Sound(least) => sounds.push(PartRule {
                    kind,
                    least,
                    types,
                    between,
                }),
            }
        }
        (fires, sounds, calms)
    }

    /// What materials let through, of warmth and of vapour; of two lines for one the second is an error.
    fn conducts(&mut self, stmts: &[FileStmt]) {
        for s in stmts {
            let (material, twice) = match &s.kind {
                StmtKind::Conducts { material, value } => {
                    let m = material.text.clone();
                    let old = self.types.conducts.insert(m, *value).is_some();
                    (material, old.then_some("conducts"))
                }
                StmtKind::Vapour { material, value } => {
                    let m = material.text.clone();
                    let old = self.types.vapour.insert(m, *value).is_some();
                    (material, old.then_some("lets through of vapour"))
                }
                _ => continue,
            };
            let loc = Loc {
                file: s.file,
                span: material.span,
            };
            let m = material.text.as_str();
            let t = &self.types;
            let walls = t.wall.values().map(|x| (&x.material, &x.layers));
            let slabs = t.slab.values().map(|x| (&x.material, &x.layers));
            let is = |l: &Layer| {
                l.material == m || [&l.fill, &l.studs].iter().any(|w| w.as_deref() == Some(m))
            };
            if !walls
                .chain(slabs)
                .any(|(w, all)| w == m || all.iter().any(is))
            {
                let msg = format!("no wall or slab has a layer of {m}");
                self.warning(loc, "W0005", msg, None);
            }
            if let Some(what) = twice {
                let msg = format!("what {m} {what} is given twice");
                self.error(loc, "E0102", msg, Some("write one line".into()));
            }
        }
    }

    /// `people` lines: a use counts once.
    fn people(&mut self, stmts: &[FileStmt], elements: &[Element]) -> Vec<People> {
        let mut out: Vec<People> = Vec::new();
        for s in stmts {
            let StmtKind::People {
                each,
                by_area,
                uses,
            } = &s.kind
            else {
                continue;
            };
            for u in uses {
                let loc = Loc {
                    file: s.file,
                    span: u.span,
                };
                let is =
                    |e: &Element| matches!(&e.data, ElementData::Space(s) if s.usage == u.text);
                if !elements.iter().any(is) {
                    self.warning(loc, "W0005", format!("no space is a {u}"), None);
                }
                if out.iter().any(|o| o.uses.contains(&u.text)) {
                    let msg = format!("people for {u} given twice");
                    self.error(loc, "E0102", msg, Some("write one line".into()));
                }
            }
            out.push(People {
                uses: uses.iter().map(|n| n.text.clone()).collect(),
                each: *each,
                by_area: *by_area,
            });
        }
        out
    }

    /// `demand` lines: a use says once what it takes of a medium by one measure.
    fn demand(&mut self, stmts: &[FileStmt], elements: &[Element]) -> Vec<Demand> {
        let mut out: Vec<Demand> = Vec::new();
        for s in stmts {
            let StmtKind::Demand {
                uses,
                medium,
                each,
                per,
            } = &s.kind
            else {
                continue;
            };
            let at = |span: Span| Loc { file: s.file, span };
            if let Per::Piece(x) = per
                && !crate::model::PIECES.iter().any(|p| p.0 == x)
            {
                let msg = format!("a demand per \"{x}\"");
                let hint =
                    "per person, m2, room, or a shape of furniture such as toilet, basin, desk";
                self.error(at(s.span), "E0104", msg, Some(hint.into()));
            }
            for u in uses {
                let is =
                    |e: &Element| matches!(&e.data, ElementData::Space(s) if s.usage == u.text);
                if !elements.iter().any(is) {
                    self.warning(at(u.span), "W0005", format!("no space is a {u}"), None);
                }
                let counted = |o: &FileStmt| match &o.kind {
                    StmtKind::People { uses, .. } => uses.iter().any(|x| x.text == u.text),
                    _ => false,
                };
                if *per == Per::Person && !stmts.iter().any(counted) {
                    let msg = format!("{medium} per person, but no line says how many are in {u}");
                    let hint = format!("people 10 m2 for {u}, or people 30 for {u}");
                    self.error(at(u.span), "E0104", msg, Some(hint));
                }
                let same = |o: &Demand| {
                    o.uses.contains(&u.text) && o.medium == medium.text && o.per == *per
                };
                if out.iter().any(same) {
                    let msg = format!("{medium} for {u} per {per} given twice");
                    self.error(at(u.span), "E0102", msg, Some("write one line".into()));
                }
            }
            if let Per::Piece(x) = per
                && crate::model::PIECES.iter().any(|p| p.0 == x)
            {
                let rooms: BTreeSet<(&str, &str)> = elements
                    .iter()
                    .filter(|e| {
                        matches!(&e.data, ElementData::Space(s) if uses.iter().any(|u| u.text == s.usage))
                    })
                    .map(|e| (e.level.as_str(), e.name.as_str()))
                    .collect();
                let stands = |e: &Element| match &e.data {
                    ElementData::Piece(y) => {
                        let t = self.types.piece(&y.piece_type);
                        t.is_some_and(|t| t.shape == x)
                            && rooms.contains(&(e.level.as_str(), y.room.as_str()))
                    }
                    _ => false,
                };
                if !rooms.is_empty() && !elements.iter().any(stands) {
                    let msg = format!("no {x} stands in these rooms, so they take no {medium}");
                    let hint = format!(
                        "furnish them, or say it per room: demand {} {medium} {each} per room",
                        uses[0]
                    );
                    self.warning(at(s.span), "W0005", msg, Some(hint));
                }
            }
            out.push(Demand {
                uses: uses.iter().map(|n| n.text.clone()).collect(),
                medium: medium.text.clone(),
                each: *each,
                per: per.clone(),
            });
        }
        out
    }

    /// W0005: a `rule ramp` line of the model that speaks of no ramp there is, as it does not say for whom
    /// it is; a model without ramps is told nothing.
    fn unmet(&mut self, stmts: &[FileStmt], elements: &[Element]) {
        let inside = elements.iter().filter_map(|e| match &e.data {
            ElementData::Ramp(r) => Some(r.people.is_some()),
            _ => None,
        });
        let ways = self.site.patches.iter().flat_map(|x| &x.ways);
        let all: Vec<bool> = inside
            .chain(ways.filter_map(|w| match w.kind {
                Descent::Steps => None,
                kind => Some(kind == Descent::Ramp),
            }))
            .collect();
        for s in stmts {
            let kind = match &s.kind {
                StmtKind::By { rule, .. } => rule,
                k => k,
            };
            let StmtKind::Rule {
                kind: Kind::Ramp,
                measure,
                max,
                types,
                ..
            } = kind
            else {
                continue;
            };
            let people = !types.is_empty();
            if all.is_empty() || all.contains(&people) {
                continue;
            }
            let most = if max.is_some() { "max" } else { "min" };
            let (msg, hint) = match people {
                false => (
                    format!(
                        "this rule is for cars, and every ramp here is for people: `ramp {measure}` is not asked"
                    ),
                    format!("say whom it is for: rule ramp {measure} {most} … for people"),
                ),
                true => (
                    format!(
                        "this rule is for people, and every ramp here is for cars: `ramp {measure}` is not asked"
                    ),
                    format!(
                        "rule ramp {measure} {most} … without `for people`; or a ramp … for people"
                    ),
                ),
            };
            self.warning(
                Loc {
                    file: s.file,
                    span: s.span,
                },
                "W0005",
                msg,
                Some(hint),
            );
        }
    }

    /// `rule` lines: their types must exist, and no two may speak about the same type.
    fn rules(&mut self, stmts: &[FileStmt], elements: &[Element]) -> Vec<Rule> {
        let mut out: Vec<Rule> = Vec::new();
        for s in stmts {
            let StmtKind::Rule {
                kind,
                measure,
                max,
                min,
                types,
                one,
                on,
                ..
            } = &s.kind
            else {
                continue;
            };
            let at = |span: Span| Loc { file: s.file, span };
            let t = &self.types;
            let known: Vec<String> = match kind {
                Kind::Beam => t.beam.keys().cloned().collect(),
                Kind::Wall => t.wall.keys().cloned().collect(),
                Kind::Slab => t.slab.keys().cloned().collect(),
                Kind::Piece => {
                    let usual = crate::model::PIECES.iter().map(|x| x.0.to_string());
                    t.pieces.keys().cloned().chain(usual).collect()
                }
                Kind::Door => t.door.keys().cloned().collect(),
                Kind::Railing => t.railing.keys().cloned().collect(),
                Kind::Footing => t.footing.keys().cloned().collect(),
                Kind::Drain => t.drain.keys().cloned().collect(),
                Kind::Duct | Kind::Pipe => {
                    let of = t.run.keys().filter(|(k, _)| k == kind);
                    of.map(|(_, n)| n.clone()).collect()
                }
                Kind::Stair => t.stair.keys().cloned().collect(),
                Kind::Lift => {
                    let part = ["half", "one"].map(String::from);
                    t.lift.keys().cloned().chain(part).collect()
                }
                Kind::Space | Kind::Lamp => {
                    let usage = |e: &Element| match &e.data {
                        ElementData::Space(s) => Some(s.usage.clone()),
                        _ => None,
                    };
                    let all: BTreeSet<String> = elements.iter().filter_map(usage).collect();
                    all.into_iter().collect()
                }
                _ => t.column.keys().cloned().collect(),
            };
            if *kind == Kind::Space {
                for n in types.iter().filter(|n| !known.contains(&n.text)) {
                    let hint = format!("uses: {}", known.join(", "));
                    let msg = format!("no space is a {n}");
                    self.warning(at(n.span), "W0005", msg, Some(hint));
                }
            }
            let known = match kind {
                Kind::Space | Kind::Stair | Kind::Ramp | Kind::Parking => {
                    types.iter().map(|n| n.text.clone()).collect()
                }
                _ => known,
            };
            for n in types.iter().filter(|n| !known.contains(&n.text)) {
                let msg = format!("unknown {kind} type \"{}\"", n.text);
                let hint = match known.is_empty() {
                    true => format!("declare it: type {kind} {} …", n.text),
                    false => format!("{kind} types: {}", known.join(", ")),
                };
                self.error(at(n.span), "E0104", msg, Some(hint));
            }
            let rule = Rule {
                kind: *kind,
                measure,
                max: *max,
                min: *min,
                types: types.iter().map(|n| n.text.clone()).collect(),
                one: *one,
                on: *on,
            };
            let meets = |o: &&Rule| {
                o.kind == rule.kind
                    && o.measure == rule.measure
                    && (o.types.iter().any(|x| rule.types.contains(x))
                        || o.types.is_empty() && rule.types.is_empty())
            };
            if out.iter().any(|o| meets(&o)) {
                let msg = format!("a second rule for the same {kind} types");
                self.error(at(s.span), "E0102", msg, Some("write one line".into()));
            }
            out.push(rule);
        }
        out
    }

    /// `title`: said once.
    fn title(&mut self, stmts: &[FileStmt]) -> Vec<(&'static str, String)> {
        let mut out = Vec::new();
        for s in stmts {
            let StmtKind::Title(all) = &s.kind else {
                continue;
            };
            if !out.is_empty() {
                let loc = Loc {
                    file: s.file,
                    span: s.span,
                };
                let hint = "all words stand on one line".to_string();
                self.error(loc, "E0102", "second `title` line", Some(hint));
            }
            out.clone_from(all);
        }
        out.sort_by_key(|x| crate::model::TITLE_WORDS.iter().position(|w| *w == x.0));
        out
    }

    /// `office`: said once, its mark an SVG file.
    fn office(&mut self, stmts: &[FileStmt]) -> Option<crate::model::Office> {
        let mut out = None;
        for s in stmts {
            let StmtKind::Office { name, logo } = &s.kind else {
                continue;
            };
            let loc = Loc {
                file: s.file,
                span: s.span,
            };
            if out.is_some() {
                let hint = "a project has one office".to_string();
                self.error(loc, "E0102", "second `office` line", Some(hint));
            }
            if let Some(l) = logo.as_ref().filter(|l| !l.ends_with(".svg")) {
                let hint = "write the mark as an SVG file: logo \"mark.svg\"".to_string();
                self.error(loc, "E0147", format!("no SVG file: \"{l}\""), Some(hint));
            }
            out = Some(crate::model::Office {
                name: name.clone(),
                logo: logo.clone(),
            });
        }
        out
    }

    /// `sheets rooms` lines: each word is some room.
    fn sheets(&mut self, stmts: &[FileStmt], p: &Project) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for s in stmts {
            let StmtKind::Sheets { rooms } = &s.kind else {
                continue;
            };
            for r in rooms.iter() {
                let loc = Loc {
                    file: s.file,
                    span: r.span,
                };
                if out.contains(&r.text) {
                    self.error(
                        loc,
                        "E0102",
                        format!("{} is on a sheet twice", r.text),
                        None,
                    );
                } else if p.rooms_called(&r.text).is_empty() {
                    let msg = format!("no room is called {} or used as one", r.text);
                    let hint = format!("rooms: {}", p.room_words().join(", "));
                    self.error(loc, "E0111", msg, Some(hint));
                } else {
                    out.push(r.text.clone());
                }
            }
        }
        out
    }

    /// `points` lines: each word is some room, and what goes by a piece finds it in one of them.
    fn points(&mut self, stmts: &[FileStmt], p: &Project) -> Vec<crate::model::Points> {
        let mut out = Vec::new();
        for s in stmts {
            let StmtKind::Points { rooms, items } = &s.kind else {
                continue;
            };
            let loc = |span: Span| Loc { file: s.file, span };
            let mut of: Vec<usize> = Vec::new();
            for r in rooms {
                let found = p.rooms_called(&r.text);
                if found.is_empty() {
                    let msg = format!("no room is called {} or used as one", r.text);
                    let hint = format!("rooms: {}", p.room_words().join(", "));
                    self.error(loc(r.span), "E0111", msg, Some(hint));
                }
                of.extend(found);
            }
            of.sort_unstable();
            of.dedup();
            for (x, span) in items {
                if let Some(w) = x.lamp().filter(|w| !self.types.lamps.contains_key(*w)) {
                    let msg = format!("unknown point \"{w}\"");
                    let mut known = crate::model::POINTS.join(", ");
                    for l in self.types.lamps.keys() {
                        known += &format!(", {l}");
                    }
                    let hint =
                        format!("points: {known}; for a lamp: type lamp {w} lumens 600 watts 7");
                    self.error(loc(*span), "E0031", msg, Some(hint));
                }
                let Some(name) = x.of().filter(|_| !of.is_empty()) else {
                    continue;
                };
                let there = |i: &usize| !p.pieces_called(*i, name).is_empty();
                if !of.iter().any(there) {
                    let mut all: Vec<&str> = Vec::new();
                    for i in &of {
                        for k in p.pieces_in(*i) {
                            let n = &p.elements[k].name[p.elements[*i].name.len() + 1..];
                            if !all.contains(&n) {
                                all.push(n);
                            }
                        }
                    }
                    let room = &p.elements[of[0]].name;
                    let msg = format!("no piece \"{name}\" in {room}");
                    let hint = match all.is_empty() {
                        true => {
                            "it has no furniture yet: furnish <room>: basin on west".to_string()
                        }
                        false => format!("pieces there: {}", all.join(", ")),
                    };
                    self.error(loc(*span), "E0142", msg, Some(hint));
                }
            }
            let first = rooms.first().map_or(Span { line: 1, col: 1 }, |r| r.span);
            let at = (self.files[s.file].clone(), first.line, first.col);
            let items = items.iter().map(|x| x.0.clone()).collect();
            out.push(crate::model::Points {
                rooms: of,
                items,
                at,
            });
        }
        out
    }

    /// `board` lines: everything on them must be there.
    fn boards(
        &mut self,
        stmts: &[FileStmt],
        elements: &[Element],
        sections: &[crate::model::SectionCut],
        shots: &[crate::model::Shot],
    ) -> Vec<crate::model::Board> {
        use crate::model::{Look, OnBoard};
        let mut out: Vec<crate::model::Board> = Vec::new();
        for s in stmts {
            let StmtKind::Board {
                name,
                title,
                modern,
                paper,
                shows,
            } = &s.kind
            else {
                continue;
            };
            let at = |span| Loc { file: s.file, span };
            if out.iter().any(|b| b.name == name.text) {
                let msg = format!("second board \"{}\"", name.text);
                self.error(at(name.span), "E0102", msg, None);
                continue;
            }
            let mut all = Vec::new();
            for (what, which) in shows {
                let Some(w) = which else {
                    all.push(OnBoard::Figures);
                    continue;
                };
                let t = || w.text.clone();
                let homes = || {
                    let rooms = elements.iter().filter(|e| e.kind() == Kind::Space);
                    let mut v: Vec<String> = rooms
                        .map(|e| e.name.split('.').next().unwrap_or_default().to_string())
                        .collect();
                    v.sort();
                    v.dedup();
                    v
                };
                let there: Vec<String> = match what.text.as_str() {
                    "shot" => shots.iter().map(|x| x.name.clone()).collect(),
                    "plan" => self.levels.iter().map(|l| l.0.name.clone()).collect(),
                    "section" => sections.iter().map(|x| x.name.clone()).collect(),
                    "home" => homes(),
                    _ => Look::ALL.iter().map(|l| l.name().to_string()).collect(),
                };
                if !there.contains(&w.text) {
                    let msg = format!("no {what} \"{}\"", w.text);
                    let hint = match there.is_empty() {
                        true => format!("the model has no {what}"),
                        false => {
                            let few: Vec<&str> = there.iter().take(8).map(String::as_str).collect();
                            format!("there is: {}", few.join(", "))
                        }
                    };
                    self.error(at(w.span), "E0148", msg, Some(hint));
                    continue;
                }
                all.push(match what.text.as_str() {
                    "shot" => OnBoard::Shot(t()),
                    "plan" => OnBoard::Plan(t()),
                    "section" => OnBoard::Section(t()),
                    "home" => OnBoard::Home(t()),
                    _ => OnBoard::View(Look::parse(&w.text).unwrap_or(Look::South)),
                });
            }
            out.push(crate::model::Board {
                name: name.text.clone(),
                title: title.clone(),
                modern: *modern,
                paper: paper.clone(),
                shows: all,
            });
        }
        out
    }

    /// `language` and `label`: each said once, and only for uses that exist.
    fn words(
        &mut self,
        stmts: &[FileStmt],
        elements: &[Element],
    ) -> (String, Vec<(String, String)>) {
        let (mut language, mut labels) = (String::new(), Vec::<(String, String)>::new());
        let uses = elements.iter().filter_map(|e| match &e.data {
            ElementData::Space(s) => Some(s.usage.as_str()),
            _ => None,
        });
        let uses: BTreeSet<&str> = uses.collect();
        for s in stmts {
            let loc = Loc {
                file: s.file,
                span: s.span,
            };
            match &s.kind {
                StmtKind::Language(l) => {
                    if !language.is_empty() {
                        let hint = "a project has one language".to_string();
                        self.error(loc, "E0102", "second `language` line", Some(hint));
                    }
                    language.clone_from(l);
                }
                StmtKind::Label { usage, text } => {
                    if labels.iter().any(|x| x.0 == usage.text) {
                        let msg = format!("label {} given twice", usage.text);
                        self.error(loc, "E0102", msg, None);
                    }
                    let floor =
                        |f: &crate::model::RoomFinish| f.floor.as_deref() == Some(&usage.text);
                    let floor = self.types.finishes.values().any(floor);
                    if !uses.is_empty() && !uses.contains(usage.text.as_str()) && !floor {
                        let uses: Vec<&str> = uses.iter().copied().collect();
                        let hint = format!("uses: {}", uses.join(", "));
                        let msg = format!("no space is a {}", usage.text);
                        self.warning(loc, "W0005", msg, Some(hint));
                    }
                    labels.push((usage.text.clone(), text.clone()));
                }
                _ => {}
            }
        }
        (language, labels)
    }

    /// `rule cars` and `rule trees` lines: one for each thing.
    fn quotas(
        &mut self,
        stmts: &[FileStmt],
        by: &[crate::model::Origin],
    ) -> Vec<crate::model::Quota> {
        use crate::model::{Quota, QuotaOf};
        let mut out: Vec<Quota> = Vec::new();
        for s in stmts {
            let StmtKind::Quota {
                count,
                each,
                of,
                uses,
            } = &s.kind
            else {
                continue;
            };
            let uses: Vec<String> = uses.iter().map(|n| n.text.clone()).collect();
            let from = (by.iter()).find(|o| o.0 == of.measure() && o.1 == uses);
            let of = match of {
                QuotaOf::Uses(_) => QuotaOf::Uses(uses),
                o => o.clone(),
            };
            let same = |x: &Quota| match (&x.of, &of) {
                (QuotaOf::Uses(a), QuotaOf::Uses(b)) => a.iter().any(|u| b.contains(u)),
                (a, b) => a == b,
            };
            if out.iter().any(same) {
                let at = Loc {
                    file: s.file,
                    span: s.span,
                };
                let msg = format!("a second rule for {}", of.measure());
                self.error(at, "E0102", msg, Some("write one line".to_string()));
                continue;
            }
            out.push(Quota {
                count: *count,
                each: *each,
                of,
                by: from.map(|o| o.2.clone()),
            });
        }
        out
    }

    /// `rule ratio` lines: no part left out twice in one way, and only uses that exist.
    fn ratio(
        &mut self,
        stmts: &[FileStmt],
        by: &[crate::model::Origin],
        elements: &[Element],
    ) -> Vec<crate::model::Uncounted> {
        use crate::model::Uncounted;
        let mut out: Vec<Uncounted> = Vec::new();
        for s in stmts {
            let StmtKind::Ratio {
                uses,
                below,
                apart,
                most,
            } = &s.kind
            else {
                continue;
            };
            let at = |span: Span| Loc { file: s.file, span };
            let what: Vec<String> = uses.iter().map(|n| n.text.clone()).collect();
            let same = |x: &&Uncounted| {
                (x.below, x.apart) == (*below, *apart)
                    && (x.what.is_empty() && what.is_empty()
                        || x.what.iter().any(|w| what.contains(w)))
            };
            if out.iter().any(|x| same(&x)) {
                let msg = "a second `rule ratio not` for one thing";
                self.error(at(s.span), "E0102", msg, Some("write one line".to_string()));
                continue;
            }
            let there = |u: &str| {
                Uncounted::PARTS.contains(&u)
                    || elements
                        .iter()
                        .any(|e| matches!(&e.data, ElementData::Space(s) if s.usage == u))
            };
            for u in uses.iter().filter(|u| !there(&u.text)) {
                let msg = format!("no space is a {}", u.text);
                let hint = format!("{}, or a use", Uncounted::PARTS.join(", "));
                self.warning(at(u.span), "W0005", msg, Some(hint));
            }
            let measure = Uncounted::measure(*below, *apart);
            let by = by.iter().find(|o| o.0 == measure && o.1 == what);
            out.push(Uncounted {
                what,
                below: *below,
                apart: *apart,
                most: *most,
                by: by.map(|o| o.2.clone()),
            });
        }
        out
    }

    /// `needs`, `rule room shaft` and `rule wet`: nothing said twice, and only uses that exist.
    fn services(&mut self, stmts: &[FileStmt], elements: &[Element]) -> Services {
        let mut out = Services::default();
        let text = |v: &[Name]| -> Vec<String> { v.iter().map(|n| n.text.clone()).collect() };
        let mut known: Vec<&str> = elements
            .iter()
            .filter_map(|e| match &e.data {
                ElementData::Space(s) => Some(s.usage.as_str()),
                _ => None,
            })
            .collect();
        known.sort_unstable();
        known.dedup();
        for s in stmts {
            let at = |span: Span| Loc { file: s.file, span };
            let twice = Some("write one line".to_string());
            let uses = match &s.kind {
                StmtKind::Needs { uses, media } => {
                    for u in uses {
                        if out.needs.iter().any(|n| n.0 == u.text) {
                            let msg = format!("needs of {} given twice", u.text);
                            self.error(at(u.span), "E0102", msg, twice.clone());
                        }
                        out.needs.push((u.text.clone(), text(media)));
                    }
                    uses
                }
                StmtKind::RoomShaft { max, media } => {
                    let media = text(media);
                    let same = |r: &(Vec<String>, Mm)| {
                        r.0.is_empty() && media.is_empty() || r.0.iter().any(|m| media.contains(m))
                    };
                    if out.reach.iter().any(same) {
                        let msg = "a second rule for the same distance";
                        self.error(at(s.span), "E0102", msg, twice);
                    }
                    out.reach.push((media, *max));
                    continue;
                }
                StmtKind::RoomHeight { min, uses } => {
                    let of = text(uses);
                    let same = |r: &(Vec<String>, Mm)| {
                        r.0.is_empty() && of.is_empty() || r.0.iter().any(|m| of.contains(m))
                    };
                    if out.height.iter().any(same) {
                        let msg = "a second rule for the same height";
                        self.error(at(s.span), "E0102", msg, twice);
                    }
                    out.height.push((of, *min));
                    uses
                }
                StmtKind::RoomPassage { min, uses } => {
                    let of = text(uses);
                    let same = |r: &(Vec<String>, Mm)| {
                        r.0.is_empty() && of.is_empty() || r.0.iter().any(|m| of.contains(m))
                    };
                    if out.passage.iter().any(same) {
                        let msg = "a second rule for the same passage";
                        self.error(at(s.span), "E0102", msg, twice);
                    }
                    out.passage.push((of, *min));
                    uses
                }
                StmtKind::Circuit {
                    of: "cable", max, ..
                } => {
                    if out.cable.replace(*max).is_some() {
                        let msg = "a second rule for the way of a cable";
                        self.error(at(s.span), "E0102", msg, twice);
                    }
                    continue;
                }
                StmtKind::Circuit { of, max, uses } => {
                    let all = match *of {
                        "lights" => &mut out.lights,
                        _ => &mut out.sockets,
                    };
                    let these = text(uses);
                    let same = |r: &(Vec<String>, f64)| {
                        r.0.is_empty() && these.is_empty() || r.0.iter().any(|m| these.contains(m))
                    };
                    let twin = all.iter().any(same);
                    all.push((these, *max));
                    if twin {
                        let msg = format!("a second rule for the {of} of a circuit");
                        self.error(at(s.span), "E0102", msg, twice);
                    }
                    uses
                }
                StmtKind::Circuits { of, min, from, .. } => {
                    let same = |r: &(&str, f64, f64)| r.0 == *of && r.1 == *from;
                    if out.circuits.iter().any(same) {
                        let msg = "a second rule for the least number of circuits";
                        self.error(at(s.span), "E0102", msg, twice);
                    }
                    out.circuits.push((of, *from, *min));
                    continue;
                }
                StmtKind::Quiet { uses, from } => {
                    let any = ["lift", "riser", "wet"];
                    let none = |n: &&Name| {
                        !any.contains(&n.text.as_str()) && !known.contains(&n.text.as_str())
                    };
                    if let Some(n) = from.iter().find(none) {
                        let msg = format!("no space is a {}", n.text);
                        let hint = format!("`lift`, `riser`, `wet` or a use: {}", known.join(", "));
                        self.warning(at(n.span), "W0005", msg, Some(hint));
                    }
                    let lines = out.quiet.get_or_insert_default();
                    if !uses.is_empty() {
                        lines.push([text(uses), text(from)]);
                    }
                    uses
                }
                StmtKind::WetOver { uses } => {
                    if !out.dry.is_empty() {
                        let msg = "a second `rule wet over not`";
                        self.error(at(s.span), "E0102", msg, twice);
                    }
                    out.dry = text(uses);
                    uses
                }
                _ => continue,
            };
            for u in uses.iter().filter(|_| !known.is_empty()) {
                if !known.contains(&u.text.as_str()) {
                    let msg = format!("no space is a {}", u.text);
                    let hint = format!("uses: {}", known.join(", "));
                    self.warning(at(u.span), "W0005", msg, Some(hint));
                }
            }
        }
        out
    }

    /// Two lines for one use must not meet on a level; a use nobody has is a typing mistake.
    fn check_loads(&mut self, stmts: &[FileStmt], elements: &[Element], loads: &[Load]) {
        let at = stmts.iter().filter_map(|s| match &s.kind {
            StmtKind::Load { .. } => Some(Loc {
                file: s.file,
                span: s.span,
            }),
            _ => None,
        });
        for (i, (loc, l)) in at.zip(loads).enumerate() {
            let what = l.usage.as_deref().unwrap_or("*");
            let twice = loads[..i].iter().any(|o| {
                o.usage == l.usage
                    && match (&o.levels, &l.levels) {
                        (None, None) => true,
                        (Some(a), Some(b)) => a.iter().any(|x| b.contains(x)),
                        _ => false,
                    }
            });
            if twice {
                let msg = format!("load {what} given twice for a level");
                self.error(loc, "E0102", msg, None);
            }
            let mut uses: Vec<&str> = elements
                .iter()
                .filter_map(|e| match &e.data {
                    ElementData::Space(s) => Some(s.usage.as_str()),
                    _ => None,
                })
                .collect();
            uses.sort_unstable();
            uses.dedup();
            if l.usage.is_some() && !uses.is_empty() && !uses.contains(&what) {
                let hint = format!("uses: {}; `load *` is for the rest", uses.join(", "));
                let msg = format!("no space is a {what}");
                self.warning(loc, "W0005", msg, Some(hint));
            }
        }
    }

    /// `shot` and `path` statements: names must be new, places must exist, a sun needs a site.
    fn shots(&mut self, stmts: &[FileStmt], elements: &[Element]) -> (Vec<Shot>, Vec<Tour>) {
        let (mut shots, mut tours): (Vec<Shot>, Vec<Tour>) = (Vec::new(), Vec::new());
        for s in stmts {
            let at = |span: Span| Loc { file: s.file, span };
            let StmtKind::Shot { name, stand, lens } = &s.kind else {
                continue;
            };
            if shots.iter().any(|x| x.name == name.text) {
                let msg = format!("duplicate shot \"{}\"", name.text);
                self.error(at(name.span), "E0131", msg, None);
                continue;
            }
            if lens.sun.is_some() && self.site.place.is_none() {
                let msg = "the sun needs a place on earth";
                let hint = "e.g. site latitude 41.01 longitude 28.98 zone 3";
                self.error(at(s.span), "E0131", msg, Some(hint.into()));
            }
            let stand = match stand {
                StandPat::Around { from, distance } => Stand::Around {
                    from: *from,
                    distance: *distance,
                },
                StandPat::Room { space, .. } | StandPat::Door { space, .. } => {
                    let spaces = || elements.iter().filter(|e| e.kind() == Kind::Space);
                    if !spaces().any(|e| e.id().as_str() == space.text) {
                        let level = space.text.split('/').next().unwrap_or_default();
                        let on = spaces().filter(|e| e.level == level).take(4);
                        let ids: Vec<String> = on.map(|e| e.id().to_string()).collect();
                        let hint = match ids.is_empty() {
                            true => format!("no spaces on level {level}"),
                            false => format!("e.g. {}", ids.join(", ")),
                        };
                        let msg = format!("unknown space \"{}\"", space.text);
                        self.error(at(space.span), "E0131", msg, Some(hint));
                    }
                    let level = space.text.split('/').next().unwrap_or_default();
                    let space = space.text.clone();
                    match stand {
                        StandPat::Room { look, .. } => Stand::Room { space, look: *look },
                        StandPat::Door { door, .. } => {
                            let on = |e: &&Element| e.kind() == Kind::Door && e.level == level;
                            let doors = || elements.iter().filter(on);
                            if !doors().any(|e| e.name == door.text) {
                                let msg = format!("no door \"{door}\" on level {level}");
                                let names: Vec<&str> = doors().map(|e| e.name.as_str()).collect();
                                let hint = match names.is_empty() {
                                    true => "the level has no doors; use `look n`".to_string(),
                                    false => {
                                        format!("doors: {}", names[..names.len().min(8)].join(", "))
                                    }
                                };
                                self.error(at(door.span), "E0131", msg, Some(hint));
                            }
                            let door = format!("{level}/door/{door}");
                            Stand::Door { space, door }
                        }
                        _ => unreachable!("one of the two above"),
                    }
                }
                StandPat::Grid { at: a, level, look } => {
                    if !self.levels.iter().any(|l| l.0.name == level.text) {
                        let msg = format!("unknown level \"{}\"", level.text);
                        self.error(at(level.span), "E0131", msg, None);
                    }
                    let Some(a) = elements::point(self, stmts, s.file, a) else {
                        continue;
                    };
                    Stand::Grid {
                        at: a,
                        level: level.text.clone(),
                        look: *look,
                    }
                }
            };
            self.origins.push(at(name.span));
            shots.push(Shot {
                name: name.text.clone(),
                stand,
                lens: *lens,
            });
        }
        for s in stmts {
            let StmtKind::Path {
                name,
                shots: through,
                seconds,
            } = &s.kind
            else {
                continue;
            };
            let at = |span: Span| Loc { file: s.file, span };
            if tours.iter().any(|t| t.name == name.text) {
                let msg = format!("duplicate path \"{}\"", name.text);
                self.error(at(name.span), "E0131", msg, None);
            }
            for n in through {
                if !shots.iter().any(|x| x.name == n.text) {
                    let names: Vec<&str> = shots.iter().map(|x| x.name.as_str()).collect();
                    let msg = format!("unknown shot \"{}\"", n.text);
                    let hint = format!("shots: {}", names.join(", "));
                    self.error(at(n.span), "E0131", msg, Some(hint));
                }
            }
            tours.push(Tour {
                name: name.text.clone(),
                shots: through.iter().map(|n| n.text.clone()).collect(),
                seconds: *seconds,
            });
        }
        (shots, tours)
    }

    /// `section` statements checked against the grid: the cut axis, two end axes of the other
    /// set, and a look direction across the cut (default: east for an x axis, north for y).
    fn sections(&mut self, stmts: &[FileStmt]) -> Vec<SectionCut> {
        let mut out: Vec<SectionCut> = Vec::new();
        for s in stmts {
            let StmtKind::Section {
                name,
                axis,
                offset,
                from,
                to,
                look,
            } = &s.kind
            else {
                continue;
            };
            let at = |n: &Name| Loc {
                file: s.file,
                span: n.span,
            };
            if out.iter().any(|c| c.name == name.text) {
                self.error(
                    at(name),
                    "E0120",
                    format!("duplicate section \"{}\"", name.text),
                    None,
                );
                continue;
            }
            let Some((dir, ax)) = self.grid.axis(&axis.text).map(|(d, a)| (d, a.position)) else {
                self.error(
                    at(axis),
                    "E0117",
                    format!("unknown axis \"{}\"", axis.text),
                    Some("a section runs along one grid axis, e.g. `along B`".into()),
                );
                continue;
            };
            let across = match dir {
                AxisDir::X => AxisDir::Y,
                AxisDir::Y => AxisDir::X,
            };
            let other = self.grid.beside(&axis.text, across);
            let pos = |n: &Name| other.iter().find(|a| a.name == n.text).map(|a| a.position);
            let (Some(a), Some(b)) = (pos(from), pos(to)) else {
                let bad = if pos(from).is_none() { from } else { to };
                let names: Vec<&str> = other.iter().map(|a| a.name.as_str()).collect();
                self.error(
                    at(bad),
                    "E0118",
                    format!(
                        "section ends must be axes across \"{}\", not \"{}\"",
                        axis.text, bad.text
                    ),
                    Some(format!("axes across it: {}", names.join(", "))),
                );
                continue;
            };
            let (default, across) = match dir {
                AxisDir::X => (Look::East, [Look::East, Look::West]),
                AxisDir::Y => (Look::North, [Look::North, Look::South]),
            };
            let look = match look {
                None => default,
                Some(n) => match Look::parse(&n.text).filter(|l| across.contains(l)) {
                    Some(l) => l,
                    None => {
                        self.error(
                            at(n),
                            "E0119",
                            format!("cannot look \"{}\" across axis \"{}\"", n.text, axis.text),
                            Some(format!("look {} or {}", across[0].name(), across[1].name())),
                        );
                        continue;
                    }
                },
            };
            let c = ax + offset;
            let part = self.grid.part(&axis.text);
            let pt = |t: f64| {
                let q = match dir {
                    AxisDir::X => Point2::new(c, t),
                    AxisDir::Y => Point2::new(t, c),
                };
                part.map_or(q, |p| p.place(q))
            };
            out.push(SectionCut {
                name: name.text.clone(),
                axis: axis.text.clone(),
                from: from.text.clone(),
                to: to.text.clone(),
                look,
                offset: *offset,
                line: (pt(a), pt(b)),
            });
        }
        out
    }
}

/// Expands a name range: letters `A..F`, integers `1..4`, prefix plus number `L01..L28`
/// (zero padding of the first end kept). `None` if the ends do not count up in one scheme.
pub fn expand_range(a: &str, b: &str) -> Option<Vec<String>> {
    let (ab, bb) = (a.as_bytes(), b.as_bytes());
    if ab.len() == 1 && bb.len() == 1 && ab[0].is_ascii_alphabetic() && bb[0].is_ascii_alphabetic()
    {
        let same_case = ab[0].is_ascii_uppercase() == bb[0].is_ascii_uppercase();
        return (same_case && ab[0] <= bb[0])
            .then(|| (ab[0]..=bb[0]).map(|c| (c as char).to_string()).collect());
    }
    let split = |s: &str| {
        let i = s.len() - s.bytes().rev().take_while(u8::is_ascii_digit).count();
        (s[..i].to_string(), s[i..].to_string())
    };
    let (pa, da) = split(a);
    let (pb, db) = split(b);
    if pa != pb || da.is_empty() || db.is_empty() {
        return None;
    }
    let (na, nb): (u32, u32) = (da.parse().ok()?, db.parse().ok()?);
    if na > nb || nb - na > 10_000 {
        return None;
    }
    let width = da.len();
    Some((na..=nb).map(|n| format!("{pa}{n:0width$}")).collect())
}

/// Builds the canonical dump of a resolved project used by golden tests: levels, axes and one
/// line per element with its resolved placement.
pub fn dump(p: &Project) -> String {
    elements::dump(p)
}

/// A `finish` for one room, or for a use on some levels.
struct FinishOn {
    loc: Loc,
    /// The use, or the name of the room.
    word: String,
    levels: Option<Vec<String>>,
    finish: crate::model::RoomFinish,
}

impl FinishOn {
    fn on(&self, level: &str) -> bool {
        (self.levels.as_ref()).is_none_or(|l| l.iter().any(|x| x == level))
    }
}

/// Uses one may mean, or rooms whose name ends like the word.
fn rooms_hint(uses: &[&str], rooms: &[(&Element, &str)], word: &str) -> String {
    let ends = |r: &&(&Element, &str)| r.0.name.rsplit('.').next() == Some(word);
    let mut like: Vec<&str> = rooms
        .iter()
        .filter(ends)
        .map(|r| r.0.name.as_str())
        .collect();
    like.dedup();
    match like.is_empty() {
        true => format!("uses: {}", uses.join(", ")),
        false => {
            like.truncate(4);
            format!("rooms: {}; uses: {}", like.join(", "), uses.join(", "))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_count_letters_numbers_and_prefixes() {
        assert_eq!(expand_range("A", "D").unwrap(), ["A", "B", "C", "D"]);
        assert_eq!(expand_range("1", "3").unwrap(), ["1", "2", "3"]);
        assert_eq!(
            expand_range("L08", "L11").unwrap(),
            ["L08", "L09", "L10", "L11"]
        );
        assert_eq!(expand_range("L8", "L10").unwrap(), ["L8", "L9", "L10"]);
        for (a, b) in [
            ("D", "A"),
            ("A", "b"),
            ("L01", "B05"),
            ("L05", "L01"),
            ("A", "3"),
        ] {
            assert_eq!(expand_range(a, b), None, "{a}..{b}");
        }
    }

    #[test]
    fn counts_have_thousands_separators() {
        assert_eq!(count(1488, "column"), "1,488 columns");
        assert_eq!(count(1, "stair"), "1 stair");
        assert_eq!(count(1_234_567, "x"), "1,234,567 xs");
    }
}
