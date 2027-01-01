// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Reading a project's files: the entry file and its imports, depth first, each file once.

use super::{FileStmt, Variant};
use crate::diag::{Diagnostic, Severity};
use crate::lang::{
    Params,
    ast::{Span, Stmt, StmtKind},
    imports, parse_with,
};
use bimowl_photo::Photo;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Source of file contents, so tests can resolve projects without touching the disk.
pub trait Loader {
    fn read(&self, path: &str) -> Result<String, String>;

    /// A file that need not be UTF-8, and no larger than one of a lamp is.
    fn bytes(&self, path: &str) -> Result<Vec<u8>, String> {
        self.read(path).map(String::into_bytes)
    }
}

/// Reads from the file system.
pub struct FsLoader;

impl Loader for FsLoader {
    fn read(&self, path: &str) -> Result<String, String> {
        std::fs::read_to_string(path).map_err(|e| e.to_string())
    }

    fn bytes(&self, path: &str) -> Result<Vec<u8>, String> {
        let meta = std::fs::metadata(path).map_err(|e| e.to_string())?;
        if !meta.is_file() {
            return Err("this is no file".into());
        }
        if meta.len() > bimowl_photo::LARGEST as u64 {
            return Err(format!("larger than {} MB", bimowl_photo::LARGEST >> 20));
        }
        std::fs::read(path).map_err(|e| e.to_string())
    }
}

/// In-memory files by path.
#[derive(Default)]
pub struct MemLoader(pub BTreeMap<String, String>);

impl Loader for MemLoader {
    fn read(&self, path: &str) -> Result<String, String> {
        self.0
            .get(path)
            .cloned()
            .ok_or_else(|| "no such file".to_string())
    }
}

/// `dir-of(from)/rel`, with `.` and `..` folded so one file always has one name.
pub fn join(from: &str, rel: &str) -> String {
    // `C:\models\brief.req`, as Windows writes it
    let named = from.replace('\\', "/");
    let from = if cfg!(windows) { &named } else { from };
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    if rel.starts_with('/') {
        parts.clear();
        parts.push("");
    }
    // `C:/lamps/spot.ies`
    if matches!(rel.as_bytes(), [d, b':', b'/', ..] if d.is_ascii_alphabetic()) {
        parts.clear();
    }
    for p in rel.split('/') {
        match p {
            "" | "." => {}
            ".." if parts.last().is_some_and(|l| !l.is_empty() && *l != "..") => {
                parts.pop();
            }
            _ => parts.push(p),
        }
    }
    parts.join("/")
}

/// Returns file names with their line counts (index = `FileStmt::file`), statements in
/// include order, diagnostics. `v` changes the values of
/// `let` lines and the levels.
pub(super) fn collect(entry: &str, loader: &dyn Loader, v: &Variant) -> Collected {
    // parameters first: they may be defined in any file and used in every other
    let mut sources = Vec::new();
    read_all(entry, loader, &mut sources);
    let (params, diags) = if sources.is_empty() {
        Default::default() // the entry cannot be read: that is the only error
    } else {
        Params::read(&sources, &v.sets, v.option.as_deref(), entry)
    };
    let mut st = State {
        params,
        diags,
        ..State::default()
    };
    match loader.read(entry) {
        Ok(src) => st.file(entry, &src, loader),
        Err(e) => st.diags.push(
            Diagnostic::error(entry, 1, 1, "E0115", format!("cannot read file: {e}"))
                .with_hint("give a .bimowl file, or a directory with main.bimowl"),
        ),
    }
    if let Some(o) = &v.option
        && !st.files.is_empty()
    {
        let plain = Params::read(&sources, &v.sets, None, entry).0;
        let same = st.params.same(&plain);
        st.apply(o, entry, same);
    }
    st.diags.append(&mut st.params.unused());
    let works = st.works;
    if v.before && works.is_none() && !st.files.is_empty() {
        let msg = "nothing says what stood before";
        let d = Diagnostic::error(entry, 1, 1, "E0149", msg.to_string());
        st.diags.push(d.with_hint(WORKS));
    }
    let line = |s: &FileStmt| (st.files[s.file].clone(), s.span.line);
    let lines = |n: usize| st.stmts[..n].iter().map(line).collect();
    let stands = works.map(lines);
    match v.before {
        true => st.stmts.truncate(works.unwrap_or(st.stmts.len())),
        false => st.replace_named(),
    }
    if st.files.is_empty() {
        st.files.push(entry.to_string());
        st.lines.push(0);
    }
    let files = st.files.into_iter().zip(st.lines).collect();
    Collected {
        files,
        stmts: st.stmts,
        diags: st.diags,
        stands,
        photos: st.photos,
    }
}

const WORKS: &str =
    "a line `works` in the main file: what is above it stands, what follows is done to it";

/// What [`collect`] found.
pub(super) struct Collected {
    pub files: Vec<(String, usize)>,
    pub stmts: Vec<FileStmt>,
    pub diags: Vec<Diagnostic>,
    /// If there is a `works` line: file and line of the statements before it.
    pub stands: Option<BTreeSet<(String, u32)>>,
    pub photos: Photos,
}

/// What the files of lamps hold, by their path; or what is wrong with one.
pub(super) type Photos = BTreeMap<String, Result<Arc<Photo>, String>>;

/// The level a line starts with.
fn first_level(k: &StmtKind) -> Option<&str> {
    match k {
        StmtKind::Level { name, .. } => Some(&name.text),
        StmtKind::Levels { first, .. } => Some(&first.text),
        _ => None,
    }
}

/// `path` and everything it imports, each once, as `(path, source)`.
fn read_all(path: &str, loader: &dyn Loader, out: &mut Vec<(String, String)>) {
    if out.iter().any(|f| f.0 == path) {
        return;
    }
    if let Ok(src) = loader.read(path) {
        let next = imports(&src);
        out.push((path.to_string(), src));
        for rel in next {
            read_all(&join(path, &rel), loader, out);
        }
    }
}

#[derive(Default)]
struct State {
    params: Params,
    files: Vec<String>,
    lines: Vec<usize>,
    stmts: Vec<FileStmt>,
    diags: Vec<Diagnostic>,
    stack: Vec<String>,
    /// Statements before the `works` line.
    works: Option<usize>,
    photos: Photos,
}

impl State {
    /// Puts the levels of option `name` in place of the model's: a line replaces the one that
    /// starts with the same level. `same`: its parameters change no value.
    fn apply(&mut self, name: &str, entry: &str, same: bool) {
        let mut found: Vec<(usize, Span, Vec<Stmt>)> = Vec::new();
        let mut names: Vec<&str> = Vec::new();
        for s in &self.stmts {
            if let StmtKind::Option { name: n, body } = &s.kind {
                names.push(&n.text);
                if n.text == name {
                    found.push((s.file, n.span, body.clone()));
                }
            }
        }
        if found.is_empty() {
            let d = Diagnostic::error(entry, 1, 1, "E0029", format!("unknown option \"{name}\""));
            let hint = if names.is_empty() {
                format!("declare it: option {name}, with indented let and level lines")
            } else {
                format!("options: {}", names.join(", "))
            };
            self.diags.push(d.with_hint(hint));
            return;
        }
        for (file, span, body) in found {
            let mut same = same;
            for s in body {
                let Some(l) = first_level(&s.kind).map(str::to_string) else {
                    continue;
                };
                let new = FileStmt {
                    file,
                    span: s.span,
                    kind: s.kind,
                };
                match self
                    .stmts
                    .iter_mut()
                    .find(|x| first_level(&x.kind) == Some(&l))
                {
                    Some(old) => {
                        same &= old.kind.to_string() == new.kind.to_string();
                        *old = new;
                    }
                    None => {
                        same = false;
                        // it stands, if there is a `works` line
                        let at = self.works.unwrap_or(self.stmts.len());
                        self.stmts.insert(at, new);
                        self.works.iter_mut().for_each(|w| *w += 1);
                    }
                }
            }
            // an error in the option says more
            if same && !self.diags.iter().any(|d| d.severity == Severity::Error) {
                let msg = format!("option \"{name}\" changes nothing");
                let d = Diagnostic::warning(&self.files[file], span.line, span.col, "W0003", msg);
                self.diags
                    .push(d.with_hint("give a parameter or a level another value"));
            }
        }
    }

    /// A level line of the works takes the place of the one that starts with the same level, a shaft
    /// that of the shaft with its name.
    fn replace_named(&mut self) {
        let Some(n) = self.works else { return };
        let mut i = n;
        while i < self.stmts.len() {
            let shaft = |k: &StmtKind| match k {
                StmtKind::Shaft { name, .. } => Some(name.text.clone()),
                _ => None,
            };
            let own = &self.stmts[i].kind;
            let same = |x: &FileStmt| match (first_level(own), shaft(own)) {
                (Some(l), _) => first_level(&x.kind) == Some(l),
                (None, Some(s)) => shaft(&x.kind) == Some(s),
                _ => false,
            };
            let old = self.stmts[..n].iter().position(same);
            match old {
                Some(o) => {
                    let new = self.stmts.remove(i);
                    self.stmts[o] = new;
                }
                None => i += 1,
            }
        }
    }

    fn file(&mut self, path: &str, src: &str, loader: &dyn Loader) {
        let idx = self.files.len();
        self.files.push(path.to_string());
        self.lines.push(src.lines().count());
        self.stack.push(path.to_string());
        let (ast, mut d) = parse_with(path, src, &self.params);
        self.diags.append(&mut d);
        for s in ast.stmts {
            if let StmtKind::Import(rel) = &s.kind {
                let target = join(path, rel);
                let at =
                    |code, msg: String| Diagnostic::error(path, s.span.line, s.span.col, code, msg);
                if self.stack.contains(&target) {
                    let chain = format!("{} -> {target}", self.stack.join(" -> "));
                    self.diags.push(
                        at("E0114", format!("import cycle: {chain}"))
                            .with_hint("remove one of the imports"),
                    );
                } else if !self.files.contains(&target) {
                    match loader.read(&target) {
                        Ok(src) => self.file(&target, &src, loader),
                        Err(e) => self.diags.push(
                            at("E0115", format!("cannot read \"{target}\": {e}"))
                                .with_hint("import paths are relative to the importing file"),
                        ),
                    }
                }
                continue;
            }
            if matches!(s.kind, StmtKind::Works) {
                let (l, c) = (s.span.line, s.span.col);
                if self.stack.len() > 1 {
                    let msg = "`works` in an imported file".to_string();
                    let d = Diagnostic::error(path, l, c, "E0149", msg);
                    self.diags.push(d.with_hint(WORKS));
                } else if self.works.is_some() {
                    let msg = "second `works` line".to_string();
                    self.diags.push(Diagnostic::error(path, l, c, "E0102", msg));
                } else {
                    self.works = Some(self.stmts.len());
                }
                continue;
            }
            if let StmtKind::Lamp { lamp, .. } = &s.kind
                && let Some(rel) = &lamp.file
            {
                let target = join(path, rel);
                self.photos.entry(target).or_insert_with_key(|target| {
                    let bytes = loader.bytes(target);
                    let bytes = bytes.map_err(|e| format!("cannot read \"{target}\": {e}"))?;
                    let photo = bimowl_photo::read(&bytes);
                    photo.map(Arc::new).map_err(|e| format!("{target}, {e}"))
                });
            }
            if let StmtKind::Let { .. } = &s.kind {
                continue; // its value is already in the numbers
            }
            self.stmts.push(FileStmt {
                file: idx,
                span: s.span,
                kind: s.kind,
            });
        }
        self.stack.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::join;

    #[test]
    fn joins_relative_paths() {
        assert_eq!(join("p/main.bimowl", "types.bimowl"), "p/types.bimowl");
        assert_eq!(join("p/main.bimowl", "./lib/../t.bimowl"), "p/t.bimowl");
        assert_eq!(join("main.bimowl", "a/b.bimowl"), "a/b.bimowl");
        assert_eq!(join("p/q/main.bimowl", "../../x.bimowl"), "x.bimowl");
        assert_eq!(join("main.bimowl", "../x.bimowl"), "../x.bimowl");
        assert_eq!(join("p/main.bimowl", "/a/x.ies"), "/a/x.ies");
        assert_eq!(join("p/main.bimowl", "C:/a/x.ies"), "C:/a/x.ies");
    }
}
