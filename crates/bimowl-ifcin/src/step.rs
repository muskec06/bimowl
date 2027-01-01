// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! ISO 10303-21 ("STEP physical file") reader.
//!
//! Reads the HEADER records and every simple entity instance of the DATA section
//! (`#12=IFCWALL('id',$,...);`) into [`Entity`] values with typed arguments. Strings are
//! decoded (`''`, `\X2\…\X0\`, `\X\hh`, `\S\c`, `\\`), comments are skipped, and every
//! reference is checked to exist. Errors carry the file, line and column (D-006):
//!
//! - E0601 syntax error
//! - E0602 duplicate entity id
//! - E0603 reference to an entity that does not exist
//! - E0604 not an ISO-10303-21 file, or a section is missing

use bimowl_core::diag::Diagnostic;
use std::collections::{BTreeMap, HashMap};

/// One argument value.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// `$`: no value.
    Null,
    /// `*`: value derived by the schema.
    Derived,
    Int(i64),
    Real(f64),
    Str(String),
    /// `.ELEMENT.` without the dots.
    Enum(String),
    /// `#42`.
    Ref(u64),
    /// `"0FF"`: binary, kept as written.
    Binary(String),
    List(Vec<Value>),
    /// `IFCLABEL('x')`: a value with an explicit type.
    Typed(String, Box<Value>),
}

impl Value {
    pub fn as_id(&self) -> Option<u64> {
        match self {
            Value::Ref(r) => Some(*r),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            Value::Typed(_, v) => v.as_str(),
            _ => None,
        }
    }
    /// Integers and reals as `f64`.
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Real(x) => Some(*x),
            Value::Int(i) => Some(*i as f64),
            Value::Typed(_, v) => v.as_f64(),
            _ => None,
        }
    }
    pub fn as_list(&self) -> Option<&[Value]> {
        match self {
            Value::List(v) => Some(v),
            _ => None,
        }
    }
    pub fn as_enum(&self) -> Option<&str> {
        match self {
            Value::Enum(e) => Some(e),
            Value::Typed(_, v) => v.as_enum(),
            _ => None,
        }
    }
    pub(crate) fn refs(&self, out: &mut Vec<u64>) {
        match self {
            Value::Ref(r) => out.push(*r),
            Value::List(v) => v.iter().for_each(|x| x.refs(out)),
            Value::Typed(_, v) => v.refs(out),
            _ => {}
        }
    }
}

/// One entity instance of the DATA section.
#[derive(Debug, Clone, PartialEq)]
pub struct Entity {
    pub id: u64,
    /// Upper-case type name, e.g. `IFCWALL`.
    pub name: String,
    pub args: Vec<Value>,
    /// Source line of the `#id`.
    pub line: u32,
}

impl Entity {
    pub fn arg(&self, i: usize) -> &Value {
        self.args.get(i).unwrap_or(&Value::Null)
    }
}

/// A parsed file: header records and entities in file order, indexed by id and type.
#[derive(Debug, Default)]
pub struct StepFile {
    /// Header records (`FILE_DESCRIPTION`, `FILE_NAME`, `FILE_SCHEMA`) in file order.
    pub header: Vec<(String, Vec<Value>)>,
    pub entities: Vec<Entity>,
    by_id: HashMap<u64, usize>,
    by_type: BTreeMap<String, Vec<usize>>,
}

impl StepFile {
    pub fn get(&self, id: u64) -> Option<&Entity> {
        self.by_id.get(&id).map(|&i| &self.entities[i])
    }

    /// The entity a reference value points to.
    pub fn follow(&self, v: &Value) -> Option<&Entity> {
        self.get(v.as_id()?)
    }

    /// Entities of one type (upper case), in file order.
    pub fn of_type<'a>(&'a self, name: &str) -> impl Iterator<Item = &'a Entity> + 'a {
        self.by_type
            .get(name)
            .map(Vec::as_slice)
            .unwrap_or_default()
            .iter()
            .map(|&i| &self.entities[i])
    }

    /// Number of entities of each type, sorted by type name.
    pub fn counts(&self) -> Vec<(&str, usize)> {
        self.by_type
            .iter()
            .map(|(k, v)| (k.as_str(), v.len()))
            .collect()
    }

    /// Schema names of the FILE_SCHEMA header record, e.g. `["IFC4"]`.
    pub fn schema(&self) -> Vec<&str> {
        self.header
            .iter()
            .find(|(n, _)| n == "FILE_SCHEMA")
            .and_then(|(_, a)| a.first())
            .and_then(Value::as_list)
            .map(|v| v.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default()
    }
}

struct Lexer<'a> {
    file: &'a str,
    b: &'a [u8],
    i: usize,
    line: u32,
    col: u32,
}

impl<'a> Lexer<'a> {
    fn err(&self, code: &'static str, msg: impl Into<String>) -> Diagnostic {
        Diagnostic::error(self.file, self.line, self.col, code, msg)
    }

    fn bump(&mut self) -> Option<u8> {
        let c = *self.b.get(self.i)?;
        self.i += 1;
        if c == b'\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(c)
    }

    fn peek(&self) -> Option<u8> {
        self.b.get(self.i).copied()
    }

    /// Skips white space and `/* comments */`.
    fn ws(&mut self) -> Result<(), Diagnostic> {
        loop {
            match self.peek() {
                Some(c) if c.is_ascii_whitespace() => {
                    self.bump();
                }
                Some(b'/') if self.b.get(self.i + 1) == Some(&b'*') => {
                    let (l, c) = (self.line, self.col);
                    self.bump();
                    self.bump();
                    loop {
                        match self.bump() {
                            Some(b'*') if self.peek() == Some(b'/') => {
                                self.bump();
                                break;
                            }
                            Some(_) => {}
                            None => {
                                return Err(Diagnostic::error(
                                    self.file,
                                    l,
                                    c,
                                    "E0601",
                                    "comment is not closed",
                                ));
                            }
                        }
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    fn expect(&mut self, c: u8) -> Result<(), Diagnostic> {
        self.ws()?;
        if self.peek() == Some(c) {
            self.bump();
            Ok(())
        } else {
            Err(self.err(
                "E0601",
                format!("expected `{}`, found {}", c as char, self.found()),
            ))
        }
    }

    fn found(&self) -> String {
        match self.peek() {
            None => "end of file".into(),
            Some(c) if c.is_ascii_graphic() => format!("`{}`", c as char),
            Some(c) => format!("byte 0x{c:02X}"),
        }
    }

    /// A keyword: letters, digits, `_`, `-` (upper-cased).
    fn keyword(&mut self) -> Result<String, Diagnostic> {
        self.ws()?;
        let s = self.i;
        while matches!(self.peek(), Some(c) if c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
        {
            self.bump();
        }
        if s == self.i {
            return Err(self.err(
                "E0601",
                format!("expected a keyword, found {}", self.found()),
            ));
        }
        Ok(String::from_utf8_lossy(&self.b[s..self.i]).to_ascii_uppercase())
    }

    fn uint(&mut self) -> Result<u64, Diagnostic> {
        let s = self.i;
        while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
            self.bump();
        }
        std::str::from_utf8(&self.b[s..self.i])
            .ok()
            .and_then(|t| t.parse().ok())
            .ok_or_else(|| self.err("E0601", "expected an entity number after `#`"))
    }

    fn string(&mut self) -> Result<String, Diagnostic> {
        let (l, c) = (self.line, self.col);
        self.bump(); // opening quote
        let mut out = String::new();
        let unclosed = |f: &str| Diagnostic::error(f, l, c, "E0601", "string is not closed");
        loop {
            match self.bump() {
                None => return Err(unclosed(self.file)),
                Some(b'\'') => {
                    if self.peek() == Some(b'\'') {
                        self.bump();
                        out.push('\'');
                    } else {
                        return Ok(out);
                    }
                }
                Some(b'\\') => self.escape(&mut out)?,
                Some(b) if b < 0x80 => out.push(b as char),
                Some(_) => {
                    // raw UTF-8 (not standard STEP, but written by some tools): copy the sequence
                    let s = self.i - 1;
                    while matches!(self.peek(), Some(n) if n & 0xC0 == 0x80) {
                        self.bump();
                    }
                    out.push_str(&String::from_utf8_lossy(&self.b[s..self.i]));
                }
            }
        }
    }

    /// After a backslash inside a string.
    fn escape(&mut self, out: &mut String) -> Result<(), Diagnostic> {
        let hex = |lx: &mut Lexer, n: usize| -> Result<u32, Diagnostic> {
            let s = lx.i;
            for _ in 0..n {
                lx.bump();
            }
            std::str::from_utf8(lx.b.get(s..lx.i).unwrap_or_default())
                .ok()
                .and_then(|t| u32::from_str_radix(t, 16).ok())
                .ok_or_else(|| lx.err("E0601", "bad hex digits in a string escape"))
        };
        match self.bump() {
            Some(b'\\') => out.push('\\'),
            Some(b'S') => {
                self.expect_raw(b'\\')?;
                let c = self.bump().unwrap_or(b' ');
                out.push(char::from_u32(u32::from(c) + 128).unwrap_or('?'));
            }
            Some(b'X') => match self.bump() {
                Some(b'\\') => {
                    let v = hex(self, 2)?;
                    out.push(char::from_u32(v).unwrap_or('?'));
                }
                Some(b'2') => {
                    self.expect_raw(b'\\')?;
                    let mut units = Vec::new();
                    while self.peek() != Some(b'\\') {
                        if self.peek().is_none() {
                            return Err(self.err("E0601", "string is not closed"));
                        }
                        units.push(hex(self, 4)? as u16);
                    }
                    self.expect_raw(b'\\')?;
                    self.expect_raw(b'X')?;
                    self.expect_raw(b'0')?;
                    self.expect_raw(b'\\')?;
                    out.push_str(&String::from_utf16_lossy(&units));
                }
                Some(b'4') => {
                    self.expect_raw(b'\\')?;
                    while self.peek() != Some(b'\\') {
                        if self.peek().is_none() {
                            return Err(self.err("E0601", "string is not closed"));
                        }
                        out.push(char::from_u32(hex(self, 8)?).unwrap_or('?'));
                    }
                    for c in *b"\\X0\\" {
                        self.expect_raw(c)?;
                    }
                }
                _ => return Err(self.err("E0601", "unknown \\X escape in a string")),
            },
            // \P..\ code page switches: ignored, the text stays as written
            Some(b'P') => {
                self.bump();
                self.expect_raw(b'\\')?;
            }
            _ => out.push('\\'),
        }
        Ok(())
    }

    fn expect_raw(&mut self, c: u8) -> Result<(), Diagnostic> {
        if self.peek() == Some(c) {
            self.bump();
            Ok(())
        } else {
            Err(self.err(
                "E0601",
                format!("bad string escape, expected `{}`", c as char),
            ))
        }
    }

    fn number(&mut self) -> Result<Value, Diagnostic> {
        let s = self.i;
        let mut real = false;
        if matches!(self.peek(), Some(b'-' | b'+')) {
            self.bump();
        }
        while let Some(c) = self.peek() {
            match c {
                b'0'..=b'9' => {}
                b'.' | b'E' | b'e' => real = true,
                b'-' | b'+' if matches!(self.b[self.i - 1], b'E' | b'e') => {}
                _ => break,
            }
            self.bump();
        }
        let t = std::str::from_utf8(&self.b[s..self.i]).unwrap_or_default();
        let bad = || self.err("E0601", format!("bad number `{t}`"));
        if real {
            // "1." and "1.E3" are valid STEP reals; Rust accepts both
            t.parse::<f64>().map(Value::Real).map_err(|_| bad())
        } else {
            t.parse::<i64>().map(Value::Int).map_err(|_| bad())
        }
    }

    fn value(&mut self) -> Result<Value, Diagnostic> {
        self.ws()?;
        match self.peek() {
            Some(b'$') => {
                self.bump();
                Ok(Value::Null)
            }
            Some(b'*') => {
                self.bump();
                Ok(Value::Derived)
            }
            Some(b'#') => {
                self.bump();
                Ok(Value::Ref(self.uint()?))
            }
            Some(b'\'') => Ok(Value::Str(self.string()?)),
            Some(b'"') => {
                self.bump();
                let s = self.i;
                while matches!(self.peek(), Some(c) if c != b'"') {
                    self.bump();
                }
                let v = String::from_utf8_lossy(&self.b[s..self.i]).into_owned();
                self.expect(b'"')?;
                Ok(Value::Binary(v))
            }
            Some(b'.') => {
                self.bump();
                let s = self.i;
                while matches!(self.peek(), Some(c) if c.is_ascii_alphanumeric() || c == b'_') {
                    self.bump();
                }
                let v = String::from_utf8_lossy(&self.b[s..self.i]).into_owned();
                self.expect(b'.')?;
                Ok(Value::Enum(v))
            }
            Some(b'(') => Ok(Value::List(self.list()?)),
            Some(c) if c.is_ascii_digit() || c == b'-' || c == b'+' => self.number(),
            Some(c) if c.is_ascii_alphabetic() => {
                let name = self.keyword()?;
                let mut args = self.list()?;
                let inner = if args.len() == 1 {
                    args.pop().unwrap_or(Value::Null)
                } else {
                    Value::List(args)
                };
                Ok(Value::Typed(name, Box::new(inner)))
            }
            _ => Err(self.err("E0601", format!("expected a value, found {}", self.found()))),
        }
    }

    /// `( value, value, … )`.
    fn list(&mut self) -> Result<Vec<Value>, Diagnostic> {
        self.expect(b'(')?;
        let mut v = Vec::new();
        self.ws()?;
        if self.peek() == Some(b')') {
            self.bump();
            return Ok(v);
        }
        loop {
            v.push(self.value()?);
            self.ws()?;
            match self.bump() {
                Some(b',') => {}
                Some(b')') => return Ok(v),
                _ => {
                    self.i -= 1;
                    self.col -= 1;
                    return Err(self.err(
                        "E0601",
                        format!("expected `,` or `)`, found {}", self.found()),
                    ));
                }
            }
        }
    }

    /// `KEYWORD;` at the current position, checked.
    fn word(&mut self, w: &str) -> Result<(), Diagnostic> {
        let (l, c) = (self.line, self.col);
        match self.keyword() {
            Ok(k) if k == w => self.expect(b';'),
            _ => Err(Diagnostic::error(
                self.file,
                l,
                c,
                "E0604",
                format!("expected `{w};`"),
            )),
        }
    }
}

/// Parses a STEP file. `file` names it in diagnostics.
pub fn parse(file: &str, text: &str) -> Result<StepFile, Diagnostic> {
    let mut lx = Lexer {
        file,
        b: text.as_bytes(),
        i: 0,
        line: 1,
        col: 1,
    };
    lx.ws()?;
    let (l, c) = (lx.line, lx.col);
    let magic = lx.keyword().ok();
    if magic.as_deref() != Some("ISO-10303-21") || lx.expect(b';').is_err() {
        return Err(
            Diagnostic::error(file, l, c, "E0604", "not an ISO-10303-21 (STEP) file")
                .with_hint("an IFC file starts with ISO-10303-21;"),
        );
    }
    let mut out = StepFile::default();
    lx.word("HEADER")?;
    loop {
        let k = lx.keyword()?;
        if k == "ENDSEC" {
            lx.expect(b';')?;
            break;
        }
        let args = lx.list()?;
        lx.expect(b';')?;
        out.header.push((k, args));
    }
    lx.word("DATA")?;
    let mut refs: Vec<(u64, u32, u32, usize)> = Vec::new();
    loop {
        lx.ws()?;
        let (l, c) = (lx.line, lx.col);
        if lx.peek() != Some(b'#') {
            lx.word("ENDSEC")?;
            break;
        }
        lx.bump();
        let id = lx.uint()?;
        lx.expect(b'=')?;
        lx.ws()?;
        if lx.peek() == Some(b'(') {
            return Err(lx
                .err("E0601", "complex entity instances are not supported")
                .with_hint("only simple instances #n=NAME(...); are read"));
        }
        let name = lx.keyword()?;
        let args = lx.list()?;
        lx.expect(b';')?;
        if out.by_id.contains_key(&id) {
            return Err(Diagnostic::error(
                file,
                l,
                c,
                "E0602",
                format!("entity #{id} is defined twice"),
            ));
        }
        let k = out.entities.len();
        let mut rs = Vec::new();
        for a in &args {
            a.refs(&mut rs);
        }
        refs.extend(rs.into_iter().map(|r| (r, l, c, k)));
        out.by_id.insert(id, k);
        out.by_type.entry(name.clone()).or_default().push(k);
        out.entities.push(Entity {
            id,
            name,
            args,
            line: l,
        });
    }
    // the file may end here or carry more sections; only END-ISO-10303-21 is required
    lx.ws()?;
    let (l, c) = (lx.line, lx.col);
    if !text[lx.i..].trim_start().starts_with("END-ISO-10303-21") {
        return Err(Diagnostic::error(
            file,
            l,
            c,
            "E0604",
            "missing END-ISO-10303-21;",
        ));
    }
    for (r, l, c, k) in refs {
        if !out.by_id.contains_key(&r) {
            return Err(Diagnostic::error(
                file,
                l,
                c,
                "E0603",
                format!(
                    "#{} refers to #{r}, which does not exist",
                    out.entities[k].id
                ),
            ));
        }
    }
    Ok(out)
}
