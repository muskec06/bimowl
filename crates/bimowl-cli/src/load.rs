// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! One way in for every command: a `.bimowl` model, or an IFC4 file of another tool.

use bimowl_core::diag::Diagnostic;
use bimowl_core::lang::number;
use bimowl_core::model::Project;
use bimowl_core::resolve::{self, Variant};
use bimowl_geom::Geometry;
use std::process::ExitCode;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

/// What a command works on. `origins` and `labels` are parallel to the elements.
pub struct Model {
    pub project: Option<Project>,
    pub diags: Vec<Diagnostic>,
    /// Every file read, with its line count.
    pub files: Vec<(String, usize)>,
    pub origins: Vec<(String, u32, u32)>,
    /// `#id GlobalId` of each element of an IFC file; empty for our own models.
    pub labels: Vec<String>,
    /// Names of the model's `option` blocks.
    pub options: Vec<String>,
    /// Where an `at` counts from another axis than before 0.1.0.
    pub recount: Vec<((String, u32, u32), String)>,
    /// Pieces that go because their room was removed.
    pub along: Vec<String>,
    /// Schema and entity count of an IFC file.
    pub ifc: Option<(String, usize)>,
    geometry: Option<Geometry>,
}

/// Values given with `--set` and `--option`, for every model this process loads.
static VARIANT: OnceLock<Variant> = OnceLock::new();

/// Whether the warnings of reading the model have been told.
static QUIET: AtomicBool = AtomicBool::new(false);

/// From now on they are not told again.
pub fn quiet() {
    QUIET.store(true, Ordering::Relaxed);
}

/// Reads `--set bay=8100[,core=9m]` (repeatable; the last value of a name counts). `Err`: what
/// is wrong with it.
pub fn read_sets(args: &[String]) -> Result<(), String> {
    let mut sets: Vec<(String, f64)> = Vec::new();
    for (i, _) in args.iter().enumerate().filter(|(_, a)| *a == "--set") {
        for one in args.get(i + 1).map_or("", String::as_str).split(',') {
            let pair = one.split_once('=');
            let Some((name, value)) = pair.and_then(|(n, v)| Some((n.trim(), number(v)?))) else {
                return Err(format!("--set needs <name>=<number>, found \"{one}\""));
            };
            sets.retain(|(n, _)| n != name);
            sets.push((name.to_string(), value));
        }
    }
    let option = match args.iter().position(|a| a == "--option") {
        Some(i) => match args.get(i + 1) {
            Some(o) if !o.starts_with('-') => Some(o.clone()),
            _ => return Err("--option needs the name of an `option` block".into()),
        },
        None => None,
    };
    let style = match args.iter().position(|a| a == "--style") {
        Some(i) => match args.get(i + 1) {
            Some(s) if !s.starts_with('-') => Some(s.clone()),
            _ => return Err("--style needs the name of a style such as japandi".into()),
        },
        None => None,
    };
    let v = Variant {
        sets,
        option,
        style,
        before: args.iter().any(|a| a == "--before"),
    };
    if v != Variant::default()
        && args.first().is_some_and(|c| c != "build" && c != "compare")
        && let Some(path) = args.iter().find(|a| is_ifc(a))
    {
        return Err(format!(
            "--set, --option, --style and --before change a model's own lines; {path} is an IFC file"
        ));
    }
    let _ = VARIANT.set(v);
    Ok(())
}

/// The file to load for `path`: the path itself, or `<dir>/main.bimowl` for a directory.
pub fn entry(path: &str) -> String {
    if std::path::Path::new(path).is_dir() {
        format!("{}/main.bimowl", path.trim_end_matches('/'))
    } else {
        path.to_string()
    }
}

pub fn is_ifc(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("ifc"))
}

/// Refuses `path` for a command that needs model text. `true`: it was refused.
pub fn refuse_ifc(command: &str, path: &str) -> bool {
    let no = is_ifc(path);
    if no {
        println!(
            "bimowl {command}: {path} is an IFC file, which bimowl only reads\n  hint: check, qto, cost, clash, test, stats, show, where, draw and preview accept it"
        );
    }
    no
}

fn failed(diags: Vec<Diagnostic>) -> Model {
    Model {
        project: None,
        diags,
        files: Vec::new(),
        origins: Vec::new(),
        labels: Vec::new(),
        options: Vec::new(),
        recount: Vec::new(),
        along: Vec::new(),
        ifc: None,
        geometry: None,
    }
}

pub fn ifc(path: &str) -> Model {
    let text = match std::fs::read(path) {
        // names in old encodings must not stop the reader
        Ok(b) => String::from_utf8_lossy(&b).into_owned(),
        Err(e) => {
            let why = format!("cannot read file: {e}");
            return failed(vec![Diagnostic::error(path, 1, 1, "E0115", why)]);
        }
    };
    match bimowl_ifcin::import(path, &text) {
        Err(d) => failed(vec![d]),
        Ok(m) => Model {
            diags: m.diags,
            files: vec![(path.to_string(), text.lines().count())],
            origins: m
                .source
                .iter()
                .map(|s| (path.to_string(), s.line, 1))
                .collect(),
            labels: m
                .source
                .iter()
                .map(|s| format!("#{} {}", s.id, s.guid))
                .collect(),
            options: Vec::new(),
            recount: Vec::new(),
            along: Vec::new(),
            ifc: Some((m.schema, m.entities)),
            geometry: Some(m.geometry),
            project: Some(m.project),
        },
    }
}

/// Loads a model file, a model directory or an `.ifc` file.
pub fn model(path: &str) -> Model {
    if is_ifc(path) {
        return ifc(path);
    }
    variant(path, &given())
}

/// What `--set` and `--option` ask for.
pub fn given() -> Variant {
    VARIANT.get().cloned().unwrap_or_default()
}

/// Loads a model file or directory with an option and parameter values.
pub fn variant(path: &str, v: &Variant) -> Model {
    swapped(path, v, &[])
}

/// The same with types read as others.
pub fn swapped(path: &str, v: &Variant, words: &[(String, String)]) -> Model {
    let files = resolve::Swapped {
        inner: &resolve::FsLoader,
        words,
    };
    read_by(path, v, &files)
}

/// Texts in memory in place of the files of the same path.
struct Over<'a>(&'a std::collections::BTreeMap<String, String>);

impl resolve::Loader for Over<'_> {
    fn read(&self, path: &str) -> Result<String, String> {
        match self.0.get(path) {
            Some(t) => Ok(t.clone()),
            None => resolve::FsLoader.read(path),
        }
    }

    fn bytes(&self, path: &str) -> Result<Vec<u8>, String> {
        resolve::FsLoader.bytes(path)
    }
}

/// The model as it would be with these texts in its files.
pub fn overlaid(path: &str, texts: &std::collections::BTreeMap<String, String>) -> Model {
    read_by(path, &given(), &Over(texts))
}

fn read_by(path: &str, v: &Variant, files: &dyn resolve::Loader) -> Model {
    let l = resolve::load_with(&entry(path), files, v);
    Model {
        project: l.project,
        diags: l.diags,
        files: l.files,
        origins: l.origins,
        labels: Vec::new(),
        options: l.options,
        recount: l.recount,
        along: l.along,
        ifc: None,
        geometry: None,
    }
}

impl Model {
    /// Geometry of `p`, the project of this model: imported, or built now.
    pub fn geometry(&mut self, p: &Project) -> Geometry {
        self.geometry
            .take()
            .unwrap_or_else(|| bimowl_geom::build(p))
    }

    /// Prints the diagnostics and the summary of a model that did not load.
    pub fn fail(&self) -> ExitCode {
        for d in &self.diags {
            println!("{d}");
        }
        println!("{}", resolve::summary(None, &self.diags));
        ExitCode::from(1)
    }
}

/// Loads a model for an output command; prints diagnostics; `None` on errors. With `json`
/// the warnings go to stderr, so that stdout is one JSON document.
pub fn load_ok(path: &str, json: bool) -> Option<(Project, Geometry)> {
    load_all(path, json).map(|(p, g, _)| (p, g))
}

/// Like [`load_ok`], with the rest of the model: where its elements come from.
pub fn load_all(path: &str, json: bool) -> Option<(Project, Geometry, Model)> {
    let mut m = model(path);
    let Some(p) = m.project.take() else {
        let _ = m.fail();
        return None;
    };
    let said = QUIET.load(Ordering::Relaxed);
    for d in m.diags.iter().filter(|_| !said) {
        if json {
            eprintln!("{d}");
        } else {
            println!("{d}");
        }
    }
    let g = m.geometry(&p);
    Some((p, g, m))
}
