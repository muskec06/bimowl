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
use std::collections::BTreeMap;

/// Source of file contents, so tests can resolve projects without touching the disk.
pub trait Loader {
    fn read(&self, path: &str) -> Result<String, String>;
}

/// Reads from the file system.
pub struct FsLoader;

impl Loader for FsLoader {
    fn read(&self, path: &str) -> Result<String, String> {
        std::fs::read_to_string(path).map_err(|e| e.to_string())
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
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    if rel.starts_with('/') {
        parts.clear();
        parts.push("");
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
pub fn collect(
    entry: &str,
    loader: &dyn Loader,
    v: &Variant,
) -> (Vec<(String, usize)>, Vec<FileStmt>, Vec<Diagnostic>) {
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
    if st.files.is_empty() {
        st.files.push(entry.to_string());
        st.lines.push(0);
    }
    let files = st.files.into_iter().zip(st.lines).collect();
    (files, st.stmts, st.diags)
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
        let first = |k: &StmtKind| match k {
            StmtKind::Level { name, .. } => Some(name.text.clone()),
            StmtKind::Levels { first, .. } => Some(first.text.clone()),
            _ => None,
        };
        for (file, span, body) in found {
            let mut same = same;
            for s in body {
                let Some(l) = first(&s.kind) else { continue };
                let new = FileStmt {
                    file,
                    span: s.span,
                    kind: s.kind,
                };
                match self
                    .stmts
                    .iter_mut()
                    .find(|x| first(&x.kind).as_ref() == Some(&l))
                {
                    Some(old) => {
                        same &= old.kind.to_string() == new.kind.to_string();
                        *old = new;
                    }
                    None => {
                        same = false;
                        self.stmts.push(new);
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
    }
}
