// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! One way in for every command: a `.bimowl` model, or an IFC4 file of another tool.

use bimowl_core::diag::Diagnostic;
use bimowl_core::model::Project;
use bimowl_core::resolve;
use bimowl_geom::Geometry;
use std::process::ExitCode;

/// What a command works on. `origins` and `labels` are parallel to the elements.
pub struct Model {
    pub project: Option<Project>,
    pub diags: Vec<Diagnostic>,
    /// Every file read, with its line count.
    pub files: Vec<(String, usize)>,
    pub origins: Vec<(String, u32, u32)>,
    /// `#id GlobalId` of each element of an IFC file; empty for our own models.
    pub labels: Vec<String>,
    /// Schema and entity count of an IFC file.
    pub ifc: Option<(String, usize)>,
    geometry: Option<Geometry>,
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
    let l = resolve::load_sources(&entry(path), &resolve::FsLoader);
    Model {
        project: l.project,
        diags: l.diags,
        files: l.files,
        origins: l.origins,
        labels: Vec::new(),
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
    let mut m = model(path);
    let Some(p) = m.project.take() else {
        let _ = m.fail();
        return None;
    };
    for d in &m.diags {
        if json {
            eprintln!("{d}");
        } else {
            println!("{d}");
        }
    }
    let g = m.geometry(&p);
    Some((p, g))
}
