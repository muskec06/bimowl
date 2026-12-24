// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! DWG by a converter that the user has installed (D-091). bimowl ships, downloads and links
//! none: it writes its DXF into a folder of its own, runs the converter on it as a separate
//! program and looks at what came out.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

/// How a converter wants to be called.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `dxf2dwg` of GNU LibreDWG: one file.
    LibreDwg,
    /// ODA File Converter: a folder.
    Oda,
}

/// A converter on this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Converter {
    pub program: PathBuf,
    pub kind: Kind,
}

/// The programs looked for, the one of the DWG makers' alliance first.
const KNOWN: [&str; 2] = ["ODAFileConverter", "dxf2dwg"];

/// What to do without a converter.
pub const HINT: &str = "install ODA File Converter or LibreDWG (dxf2dwg), or name one with --converter <program>; AutoCAD also opens the file of --dxf";

impl Converter {
    /// The program `named` by the user, else the first known one in `path` (as in `PATH`).
    pub fn find(named: Option<&str>, path: &OsStr) -> Result<Converter, String> {
        if let Some(n) = named {
            let program = if Path::new(n).components().count() > 1 {
                PathBuf::from(n)
            } else {
                on_path(n, path).unwrap_or_else(|| n.into())
            };
            if !program.is_file() {
                return Err(format!("no converter {n}"));
            }
            return Ok(Self::of(program));
        }
        let found = KNOWN.iter().find_map(|n| on_path(n, path));
        found
            .map(Self::of)
            .ok_or_else(|| "no DWG converter on this computer".into())
    }

    fn of(program: PathBuf) -> Converter {
        let name = program.file_stem().unwrap_or_default().to_string_lossy();
        let kind = if name.to_ascii_lowercase().starts_with("oda") {
            Kind::Oda
        } else {
            Kind::LibreDwg
        };
        Converter { program, kind }
    }

    pub fn name(&self) -> &'static str {
        match self.kind {
            Kind::LibreDwg => "LibreDWG",
            Kind::Oda => "ODA File Converter",
        }
    }

    /// The drawing `dxf` as the bytes of a DWG file; the error is one line for the user.
    pub fn convert(&self, dxf: &str) -> Result<Vec<u8>, String> {
        let tmp = Scratch::new()?;
        let (from, to) = (tmp.0.join("in"), tmp.0.join("out"));
        let write = |e: std::io::Error| format!("cannot write {}: {e}", tmp.0.display());
        std::fs::create_dir_all(&from).map_err(write)?;
        std::fs::create_dir_all(&to).map_err(write)?;
        let (source, target) = (from.join("drawing.dxf"), to.join("drawing.dwg"));
        std::fs::write(&source, dxf).map_err(write)?;
        let mut run = Command::new(&self.program);
        match self.kind {
            Kind::LibreDwg => run.args(["-y", "-o"]).arg(&target).arg(&source),
            // folders, version, type, no subfolders, repair, files
            Kind::Oda => run
                .args([&from, &to])
                .args(["ACAD2018", "DWG", "0", "1", "*.dxf"]),
        };
        let ran = run
            .output()
            .map_err(|e| format!("cannot run {}: {e}", self.program.display()))?;
        // both may end with an error code after small complaints, or without one after failing:
        // what counts is the file
        let bytes = std::fs::read(&target).unwrap_or_default();
        if version(&bytes).is_some() {
            return Ok(bytes);
        }
        let all = [ran.stdout, ran.stderr].concat();
        let all = String::from_utf8_lossy(&all);
        let mut lines = all.lines().map(str::trim).filter(|l| !l.is_empty());
        let why = lines.next_back().unwrap_or("no output");
        Err(format!("{} wrote no DWG: {why}", self.name()))
    }
}

/// The release a DWG file is of, from its first six bytes; `None` if it is no DWG.
pub fn version(dwg: &[u8]) -> Option<&'static str> {
    match dwg.get(..6)? {
        b"AC1012" => Some("R13"),
        b"AC1014" => Some("R14"),
        b"AC1015" => Some("R2000"),
        b"AC1018" => Some("R2004"),
        b"AC1021" => Some("R2007"),
        b"AC1024" => Some("R2010"),
        b"AC1027" => Some("R2013"),
        b"AC1032" => Some("R2018"),
        _ => None,
    }
}

fn on_path(name: &str, path: &OsStr) -> Option<PathBuf> {
    // a web page starts no other program, and taking its PATH apart panics
    if cfg!(target_os = "wasi") {
        return None;
    }
    let file = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    std::env::split_paths(path)
        .map(|d| d.join(&file))
        .find(|f| f.is_file())
}

/// A folder of our own, gone afterwards.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Scratch, String> {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let n = COUNT.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("bimowl-dwg-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir)
            .map_err(|e| format!("cannot write {}: {e}", dir.display()))?;
        Ok(Scratch(dir))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
