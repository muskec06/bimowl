// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Recursive-descent parser: one statement per line, `template`/`override` bodies indented.
//! A line with an error is skipped, so one run reports the errors of every line.

use super::ast::*;
use super::lexer::{Line, Tok, Token, lex};
use super::params::{Params, allowed};
use crate::diag::Diagnostic;
use crate::model::Way;
use crate::model::{
    Along, AxisDir, Border, Compass, Curve, Edging, EdgingKind, Fall, Finish, Ground, Hang, Infill,
    Joints, Kind, LANGUAGES, Layer, Lens, Look, Mood, Neighbour, PIECES, Patch, Per, PieceType,
    Place, RoomFinish, STYLED, Street, SunTime, TEXTURES, Trees, rule_measures, styled,
};

/// A parse error before the file name is attached.
pub(super) struct Err {
    span: Span,
    code: &'static str,
    msg: String,
    hint: Option<String>,
}

pub(super) type R<T> = Result<T, Err>;

fn err(span: Span, code: &'static str, msg: impl Into<String>) -> Err {
    Err {
        span,
        code,
        msg: msg.into(),
        hint: None,
    }
}

impl Err {
    fn hint(mut self, h: impl Into<String>) -> Self {
        self.hint = Some(h.into());
        self
    }
}

const STATEMENTS: &str = "building, import, let, grid, level, levels, type, look, style, finish, load, conducts, vapour, rule, rules, site, shot, path, template, override, section, region, shaft, needs, home, unit, shares, people, demand, massing, works, option, language, label, office, title, board, sheets, points";
const BODY: &str = "column, wall, slab, beam, door, window, opening, void, space, stair, ramp, parking, railing, balcony, drain, rooms, furnish, remove, replace";

/// Parses one file that stands alone: its names are its own `let` lines.
pub fn parse(file: &str, src: &str) -> (File, Vec<Diagnostic>) {
    let (params, mut diags) = Params::read(&[(file.to_string(), src.to_string())], &[], None, file);
    let (out, mut more) = parse_with(file, src, &params);
    diags.append(&mut more);
    diags.append(&mut params.unused());
    diags.sort_by_key(|d| (d.line, d.col));
    (out, diags)
}

/// Parses one file of a project whose parameters are known. Returns the syntax tree of every
/// line that parsed and the diagnostics.
pub fn parse_with(file: &str, src: &str, params: &Params) -> (File, Vec<Diagnostic>) {
    let mut errors: Vec<Err> = Vec::new();
    let mut warnings: Vec<Err> = Vec::new();
    let mut out = File::default();
    // index into out.stmts of the open block; Some(None) = a block whose header failed
    let mut block: Option<Option<usize>> = None;
    // the open block has at least one indented line, even one with an error
    let mut has_body = false;
    // the open block is an `option`
    let mut in_option = false;
    for line in lex(src) {
        let line = match line {
            Ok(l) => l,
            Err((span, code, msg, hint, indent)) => {
                if indent == 0 {
                    close_block(&out, block, has_body, &mut warnings);
                    block = None;
                } else {
                    has_body = true;
                }
                errors.push(Err {
                    span,
                    code,
                    msg,
                    hint: hint.map(str::to_string),
                });
                continue;
            }
        };
        let line = &line;
        if line.indent > 0 {
            has_body = true;
            match block {
                None => errors.push(
                    err(line.span, "E0013", "indented line outside a block")
                        .hint("only lines under `template`, `override` or `option` are indented"),
                ),
                Some(target) => {
                    let mut c = Cursor::new(line, params);
                    let word = |w: &str| line.tokens[0].tok == Tok::Ident(w.into());
                    if in_option {
                        if !["let", "level", "levels"].iter().any(|w| word(w)) {
                            errors.push(
                                err(line.span, "E0022", "an option holds only parameters and levels")
                                    .hint("let bay = 9000 / levels L01..L12 from 4000 step 3200 use typical"),
                            );
                            continue;
                        }
                        match stmt(&mut c) {
                            Ok(kind) => {
                                if let Some(i) = target
                                    && let StmtKind::Option { body, .. } = &mut out.stmts[i].kind
                                {
                                    let span = line.span;
                                    body.push(Stmt { span, kind });
                                }
                            }
                            Err(e) => errors.push(e),
                        }
                        continue;
                    }
                    match body_stmt(&mut c, target.map(|i| &out.stmts[i].kind)) {
                        Ok(b) => {
                            if let Some(i) = target
                                && let StmtKind::Template { body, .. }
                                | StmtKind::Override { body, .. } = &mut out.stmts[i].kind
                            {
                                body.push(b);
                            }
                        }
                        Err(e) => errors.push(e),
                    }
                }
            }
            continue;
        }
        close_block(&out, block, has_body, &mut warnings);
        has_body = false;
        let mut c = Cursor::new(line, params);
        in_option = line.tokens[0].tok == Tok::Ident("option".into());
        match stmt(&mut c) {
            Ok(kind) => {
                let is_block = matches!(
                    kind,
                    StmtKind::Template { .. } | StmtKind::Override { .. } | StmtKind::Option { .. }
                );
                out.stmts.push(Stmt {
                    span: line.span,
                    kind,
                });
                block = is_block.then_some(Some(out.stmts.len() - 1));
            }
            Err(e) => {
                let header = matches!(&line.tokens[0].tok, Tok::Ident(w) if ["template", "override", "option"].contains(&w.as_str()));
                block = header.then_some(None);
                errors.push(e);
            }
        }
    }
    close_block(&out, block, has_body, &mut warnings);
    let mut diags: Vec<Diagnostic> = errors
        .into_iter()
        .map(|e| to_diag(file, e, true))
        .chain(warnings.into_iter().map(|e| to_diag(file, e, false)))
        .collect();
    diags.sort_by_key(|d| (d.line, d.col));
    (out, diags)
}

/// The name closest to `name`, if it is close enough to be a typing mistake.
pub fn near<'a>(name: &str, all: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let distance = |a: &str, b: &str| {
        let b: Vec<char> = b.chars().collect();
        let mut row: Vec<usize> = (0..=b.len()).collect();
        for (i, c) in a.chars().enumerate() {
            let mut diagonal = row[0];
            row[0] = i + 1;
            for (j, d) in b.iter().enumerate() {
                let change = diagonal + usize::from(c != *d);
                diagonal = row[j + 1];
                row[j + 1] = change.min(diagonal + 1).min(row[j] + 1);
            }
        }
        row[b.len()]
    };
    all.map(|n| (distance(name, n), n))
        .filter(|(d, n)| *d <= 2 && *d < n.len())
        .min()
        .map(|(_, n)| n)
}

fn to_diag(file: &str, e: Err, error: bool) -> Diagnostic {
    let d = if error {
        Diagnostic::error(file, e.span.line, e.span.col, e.code, e.msg)
    } else {
        Diagnostic::warning(file, e.span.line, e.span.col, e.code, e.msg)
    };
    match e.hint {
        Some(h) => d.with_hint(h),
        None => d,
    }
}

fn close_block(out: &File, block: Option<Option<usize>>, has_body: bool, warnings: &mut Vec<Err>) {
    if let Some(Some(i)) = block
        && !has_body
    {
        let s = &out.stmts[i];
        {
            warnings.push(
                err(s.span, "W0001", format!("empty block `{}`", s.kind))
                    .hint("indent the statements that belong to it"),
            );
        }
    }
}

pub(super) struct Cursor<'a> {
    toks: &'a [Token],
    pos: usize,
    eol: Span,
    params: &'a Params,
}

impl<'a> Cursor<'a> {
    fn new(line: &'a Line, params: &'a Params) -> Self {
        Self::on(&line.tokens, line.span, params)
    }

    pub(super) fn on(toks: &'a [Token], start: Span, params: &'a Params) -> Self {
        let last = toks.last().map_or(start, |t| Span {
            line: t.span.line,
            col: t.end,
        });
        Self {
            toks,
            pos: 0,
            eol: last,
            params,
        }
    }

    fn peek(&self) -> Option<&'a Token> {
        self.toks.get(self.pos)
    }

    fn peek_at(&self, k: usize) -> Option<&'a Tok> {
        self.toks.get(self.pos + k).map(|t| &t.tok)
    }

    fn span(&self) -> Span {
        self.peek().map_or(self.eol, |t| t.span)
    }

    fn found(&self) -> String {
        self.peek()
            .map_or_else(|| "end of line".to_string(), |t| t.tok.to_string())
    }

    fn expected(&self, what: &str) -> Err {
        err(
            self.span(),
            "E0011",
            format!("expected {what}, found {}", self.found()),
        )
    }

    fn is_word(&self, w: &str) -> bool {
        matches!(self.peek_at(0), Some(Tok::Ident(s)) if s == w)
    }

    fn eat_word(&mut self, w: &str) -> bool {
        let yes = self.is_word(w);
        if yes {
            self.pos += 1;
        }
        yes
    }

    fn word(&mut self, w: &str) -> R<()> {
        if self.eat_word(w) {
            Ok(())
        } else {
            Err(self.expected(&format!("`{w}`")))
        }
    }

    fn eat(&mut self, t: &Tok) -> bool {
        let yes = self.peek_at(0) == Some(t);
        if yes {
            self.pos += 1;
        }
        yes
    }

    fn tok(&mut self, t: &Tok) -> R<()> {
        if self.eat(t) {
            Ok(())
        } else {
            Err(self.expected(&t.to_string()))
        }
    }

    fn ident(&mut self, what: &str) -> R<(String, Span)> {
        match self.peek() {
            Some(Token {
                tok: Tok::Ident(s),
                span,
                ..
            }) => {
                self.pos += 1;
                Ok((s.clone(), *span))
            }
            _ => Err(self.expected(what)),
        }
    }

    /// A name: a word or a number written as a name (axes `1`, `2.5`).
    fn name(&mut self, what: &str) -> R<Name> {
        match self.peek() {
            Some(Token {
                tok: Tok::Ident(s) | Tok::Num(_, s),
                span,
                ..
            }) => {
                self.pos += 1;
                Ok(Name {
                    text: s.clone(),
                    span: *span,
                })
            }
            _ => Err(self.expected(what)),
        }
    }

    /// A number, a parameter, or an expression in parentheses.
    /// Names with commas between them.
    /// The use of rooms, by the word bimowl has for it.
    fn usage(&mut self, what: &str) -> R<Name> {
        let mut n = self.name(what)?;
        n.text = crate::model::usual("room", &n.text).to_string();
        Ok(n)
    }

    fn uses(&mut self, what: &str) -> R<Vec<Name>> {
        let mut v = self.names(what)?;
        for n in &mut v {
            n.text = crate::model::usual("room", &n.text).to_string();
        }
        Ok(v)
    }

    /// `north, east`
    fn sides(&mut self) -> R<Vec<Look>> {
        let what = "north, south, east or west";
        let mut all = Vec::new();
        loop {
            let (w, span) = self.ident(what)?;
            match Look::parse(&w) {
                Some(l) if !all.contains(&l) => all.push(l),
                Some(_) => return Err(err(span, "E0011", format!("\"{w}\" is there twice"))),
                None => {
                    let msg = format!("expected {what}, found \"{w}\"");
                    return Err(err(span, "E0011", msg).hint(example(ElemKind::Drain)));
                }
            }
            if !self.eat(&Tok::Comma) {
                return Ok(all);
            }
        }
    }

    fn names(&mut self, what: &str) -> R<Vec<Name>> {
        let mut v = vec![self.name(what)?];
        while self.eat(&Tok::Comma) {
            v.push(self.name(what)?);
        }
        Ok(v)
    }

    fn number(&mut self, what: &str) -> R<f64> {
        match self.peek_at(0) {
            Some(Tok::Num(v, _)) => {
                self.pos += 1;
                Ok(*v)
            }
            Some(Tok::LParen) => {
                self.pos += 1;
                let v = self.expr()?;
                self.tok(&Tok::RParen)?;
                Ok(v)
            }
            Some(Tok::Ident(n)) => match self.params.get(n) {
                Some(v) => {
                    self.pos += 1;
                    Ok(v)
                }
                None => {
                    let e = self.expected(what);
                    Err(match self.unknown(n) {
                        Some(h) => e.hint(h),
                        None => e,
                    })
                }
            },
            _ => Err(self.expected(what)),
        }
    }

    /// Help for a name that is no parameter; `None` if the model has none at all.
    fn unknown(&self, name: &str) -> Option<String> {
        let first = name.split('-').next().unwrap_or_default();
        if first != name && self.params.names().any(|n| n == first) {
            let rest = &name[first.len() + 1..];
            return Some(format!(
                "put spaces around `-`, and the sum in parentheses: ({first} - {rest})"
            ));
        }
        self.params.names().next()?;
        Some(match near(name, self.params.names()) {
            Some(n) => format!("did you mean {n}?"),
            None => {
                let all: Vec<&str> = self.params.names().take(8).collect();
                format!("parameters include: {}", all.join(", "))
            }
        })
    }

    /// Whether the expression in parentheses at the cursor ends the line.
    fn closes_line(&self) -> bool {
        let mut depth = 0;
        for (i, t) in self.toks[self.pos..].iter().enumerate() {
            match t.tok {
                Tok::LParen => depth += 1,
                Tok::RParen => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                return self.pos + i + 1 == self.toks.len();
            }
        }
        true
    }

    /// The rest of the line as one expression.
    pub(super) fn whole_expr(&mut self) -> R<f64> {
        let v = self.expr()?;
        self.end()?;
        Ok(v)
    }

    /// `term (+ term | - term)*`, rounded like a number in the source.
    fn expr(&mut self) -> R<f64> {
        let mut v = self.term()?;
        loop {
            if self.eat(&Tok::Plus) {
                v += self.term()?;
            } else if self.eat(&Tok::Minus) {
                v -= self.term()?;
            } else if matches!(self.peek_at(0), Some(Tok::Num(_, raw)) if raw.starts_with('-')) {
                v += self.term()?; // `a -200`
            } else {
                return Ok((v * 1e6).round() / 1e6);
            }
        }
    }

    fn term(&mut self) -> R<f64> {
        let mut v = self.factor()?;
        loop {
            if self.eat(&Tok::Star) {
                v *= self.factor()?;
            } else if self.peek_at(0) == Some(&Tok::Slash) {
                let span = self.span();
                self.pos += 1;
                let d = self.factor()?;
                if d == 0.0 {
                    return Err(err(span, "E0026", "division by zero"));
                }
                v /= d;
            } else {
                return Ok(v);
            }
        }
    }

    fn factor(&mut self) -> R<f64> {
        if self.eat(&Tok::Minus) {
            return Ok(-self.factor()?);
        }
        if let Some(Tok::Ident(n)) = self.peek_at(0)
            && self.params.get(n).is_none()
        {
            let e = err(self.span(), "E0024", format!("unknown parameter \"{n}\""));
            return Err(e.hint(
                self.unknown(n)
                    .unwrap_or_else(|| format!("define it: let {n} = 1000")),
            ));
        }
        self.number("a number or a parameter")
    }

    fn size(&mut self) -> R<(f64, f64)> {
        let w = self.number("a size such as 600x600")?;
        // `(bay / 20)x500`: the lexer reads `x500` as a word
        if let Some(Tok::Ident(t)) = self.peek_at(0)
            && let Some(Ok(h)) = t.strip_prefix('x').map(str::parse::<f64>)
        {
            self.pos += 1;
            return Ok((w, h));
        }
        // `600x600`, or `w x h` with parameters
        if !self.eat(&Tok::Times) && !self.eat_word("x") {
            return Err(self
                .expected(&Tok::Times.to_string())
                .hint("write sizes as <width>x<height>, e.g. 900x2100"));
        }
        Ok((w, self.number("the second number of the size")?))
    }

    fn end(&self) -> R<()> {
        match self.peek() {
            None => Ok(()),
            Some(t) => {
                let msg = format!("unexpected {} after the statement", t.tok);
                let e = err(t.span, "E0012", msg);
                Err(match t.tok {
                    Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash => {
                        e.hint("an expression goes in parentheses: (bay + 100)")
                    }
                    _ => e,
                })
            }
        }
    }

    fn name_item(&mut self, what: &str) -> R<NameItem> {
        if let Some(t) = self.peek()
            && t.tok == Tok::Star
        {
            self.pos += 1;
            return Ok(NameItem::All(t.span));
        }
        let a = self.name(what)?;
        if self.eat(&Tok::DotDot) {
            return Ok(NameItem::Range(a, self.name("the end of the range")?));
        }
        Ok(NameItem::One(a))
    }

    /// `item (, item)*`
    fn name_items(&mut self, what: &str) -> R<Vec<NameItem>> {
        let mut v = vec![self.name_item(what)?];
        while self.eat(&Tok::Comma) {
            v.push(self.name_item(what)?);
        }
        Ok(v)
    }

    /// Does an anchor start here? A name or `*` followed by `/` or `..`.
    /// `core.sw` at the cursor: a region's name and one of its points.
    fn region_point(&self) -> Option<(Name, Corner)> {
        let Some(Tok::Ident(t)) = self.peek_at(0) else {
            return None;
        };
        if self.peek_at(1) == Some(&Tok::Slash) {
            return None; // an axis
        }
        let (text, c) = t.rsplit_once('.')?;
        let corner = Corner::ALL.iter().find(|a| a.1 == c)?.0;
        let name = Name {
            text: text.to_string(),
            span: self.span(),
        };
        Some((name, corner))
    }

    /// A whole region by name (`within core`), as the anchors at `corners`.
    fn whole_region(&mut self, corners: &[Corner]) -> Option<Vec<AnchorPat>> {
        let Some(Tok::Ident(text)) = self.peek_at(0) else {
            return None;
        };
        if matches!(self.peek_at(1), Some(Tok::Slash | Tok::DotDot))
            || self.region_point().is_some()
        {
            return None;
        }
        let name = Name {
            text: text.clone(),
            span: self.span(),
        };
        self.pos += 1;
        let at = |c: &Corner| AnchorPat {
            at: PointPat::Region(name.clone(), *c),
            offset: None,
            span: name.span,
        };
        Some(corners.iter().map(at).collect())
    }

    /// `A/1 .. B/2` or a region name.
    fn rectangle(&mut self) -> R<(AnchorPat, AnchorPat)> {
        if let Some(mut v) = self.whole_region(&[Corner::SW, Corner::NE])
            && let (Some(b), Some(a)) = (v.pop(), v.pop())
        {
            return Ok((a, b));
        }
        let a = self.anchor(false)?;
        self.tok(&Tok::DotDot)
            .map_err(|e| e.hint("write a rectangle as A/1 .. F/4"))?;
        Ok((a, self.anchor(false)?))
    }

    /// Corners of an outline or a loop: a region name or a list of points.
    fn corners(&mut self) -> R<Vec<AnchorPat>> {
        match self.whole_region(&[Corner::SW, Corner::SE, Corner::NE, Corner::NW]) {
            Some(v) => Ok(v),
            None => self.anchors(false),
        }
    }

    /// Corners as [`Self::corners`]; `arc 2000` after one arches the edge to the next.
    #[allow(clippy::type_complexity)]
    fn outline(&mut self) -> R<(Vec<AnchorPat>, Vec<(usize, f64)>)> {
        let mut v = self.corners()?;
        let mut arcs = Vec::new();
        while matches!(self.peek_at(0), Some(Tok::Ident(w)) if w == "arc") {
            self.pos += 1;
            let hint = "how far the middle of the arc is outside the straight edge, e.g. outline A/1 C/1 arc 2000 C/3 A/3";
            let rise = self.number("a rise").map_err(|e| e.hint(hint))?;
            arcs.push((v.len() - 1, rise));
            if self.eat(&Tok::Comma) || self.anchor_starts() {
                v.extend(self.anchors(false)?);
            }
        }
        Ok((v, arcs))
    }

    fn anchor_starts(&self) -> bool {
        if self.region_point().is_some() {
            return true;
        }
        matches!(
            self.peek_at(0),
            Some(Tok::Ident(_) | Tok::Num(..) | Tok::Star)
        ) && matches!(self.peek_at(1), Some(Tok::Slash | Tok::DotDot))
    }

    fn offset(&mut self) -> R<Option<(f64, f64)>> {
        if !self.eat(&Tok::Plus) {
            return Ok(None);
        }
        let hint = "offsets are written +(dx,dy) in millimetres";
        self.tok(&Tok::LParen).map_err(|e| e.hint(hint))?;
        let dx = self.expr().map_err(|e| e.hint(hint))?;
        self.tok(&Tok::Comma).map_err(|e| e.hint(hint))?;
        let dy = self.expr().map_err(|e| e.hint(hint))?;
        self.tok(&Tok::RParen).map_err(|e| e.hint(hint))?;
        Ok(Some((dx, dy)))
    }

    /// `x/y[+(dx,dy)]`; with `ranges`, x and y may be `*` or `A..F`.
    fn anchor(&mut self, ranges: bool) -> R<AnchorPat> {
        let span = self.span();
        if let Some((name, corner)) = self.region_point() {
            self.pos += 1;
            return Ok(AnchorPat {
                at: PointPat::Region(name, corner),
                offset: self.offset()?,
                span,
            });
        }
        let hint = "grid references are written <x-axis>/<y-axis>, e.g. A/1, or as a point of a region, e.g. core.sw";
        let part = |c: &mut Self| -> R<NameItem> {
            if ranges {
                c.name_item("a grid axis")
            } else {
                c.name("a grid axis").map(NameItem::One)
            }
        };
        let x = part(self).map_err(|e| e.hint(hint))?;
        let some = matches!(self.peek_at(0), Some(Tok::Comma));
        self.tok(&Tok::Slash).map_err(|e| {
            e.hint(match some {
                true => "write every crossing out: A/1, E/1; or a range or all: A..E/1, */1",
                false => hint,
            })
        })?;
        let y = part(self).map_err(|e| e.hint(hint))?;
        Ok(AnchorPat {
            at: PointPat::Grid(x, y),
            offset: self.offset()?,
            span,
        })
    }

    /// One or more anchors, separated by spaces or commas.
    fn anchors(&mut self, ranges: bool) -> R<Vec<AnchorPat>> {
        let mut v = vec![self.anchor(ranges)?];
        loop {
            let comma = self.eat(&Tok::Comma);
            if !comma && !self.anchor_starts() {
                break;
            }
            v.push(self.anchor(ranges)?);
        }
        Ok(v)
    }

    /// Whether a point comes next, not an axis or a number.
    fn point_starts(&self) -> bool {
        matches!(self.peek_at(1), Some(Tok::Slash)) || self.region_point().is_some()
    }

    fn endpoint(&mut self) -> R<Endpoint> {
        if self.point_starts() {
            Ok(Endpoint::Anchor(self.anchor(false)?))
        } else {
            Ok(Endpoint::Axis(self.name("an axis or a grid reference")?))
        }
    }
}

fn stmt(c: &mut Cursor) -> R<StmtKind> {
    let (kw, span) = c.ident("a statement")?;
    let kind = match kw.as_str() {
        "building" => StmtKind::Building(string(c, "the building name")?),
        "import" => StmtKind::Import(string(c, "a file path")?),
        "language" => {
            let known = LANGUAGES.join(", ");
            let (w, span) = c.ident(&known)?;
            if !LANGUAGES.contains(&w.as_str()) {
                let hint = format!("languages: {known}; `label <use> \"…\"` gives a name in any");
                return Err(err(span, "E0033", format!("no names in \"{w}\"")).hint(hint));
            }
            StmtKind::Language(w)
        }
        "office" => StmtKind::Office {
            name: string(c, "the name of the office")?,
            logo: match c.eat_word("logo") {
                true => Some(string(c, "an SVG file")?),
                false => None,
            },
        },
        "title" => title(c)?,
        "board" => board(c)?,
        "sheets" => sheets(c)?,
        "points" => points(c)?,
        "label" => StmtKind::Label {
            usage: c.usage("a use such as living")?,
            text: string(c, "what plans call it")?,
        },
        "let" => {
            let name = c.name("a parameter name")?;
            if !allowed(&name.text) {
                let msg = format!("\"{}\" cannot be a parameter name", name.text);
                return Err(err(name.span, "E0028", msg)
                    .hint("start with a letter; letters, digits and `_`; not `x`"));
            }
            c.tok(&Tok::Equals)
                .map_err(|e| e.hint("write a parameter as: let bay = 7500"))?;
            StmtKind::Let {
                name,
                value: c.whole_expr()?,
            }
        }
        "grid" => grid(c)?,
        "level" => {
            let name = c.name("a level name")?;
            c.word("at")?;
            StmtKind::Level {
                name,
                elevation: c.number("an elevation")?,
                template: use_template(c)?,
                part: part(c)?,
                stairhead: c.eat_word("stairhead"),
            }
        }
        "levels" => {
            let first = c.name("the first level name")?;
            c.tok(&Tok::DotDot)
                .map_err(|e| e.hint("write a level range as L01..L28"))?;
            let last = c.name("the last level name")?;
            c.word("from")?;
            let from = c.number("the first elevation")?;
            c.word("step")?;
            StmtKind::Levels {
                first,
                last,
                from,
                step: c.number("the storey height")?,
                template: use_template(c)?,
                part: part(c)?,
            }
        }
        "type" => type_stmt(c)?,
        "look" => look(c)?,
        "style" => style(c)?,
        "finish" => finish(c)?,
        "load" => load(c)?,
        "rule" => {
            let rule = rule(c)?;
            match c.eat_word("by") {
                true => StmtKind::By {
                    rule: Box::new(rule),
                    by: string(c, "where the rule comes from, in quotes")?,
                },
                false => rule,
            }
        }
        "rules" => StmtKind::Rules(
            c.name("the name of a pack")
                .map_err(|e| e.hint("rules tr"))?,
        ),
        "site" => StmtKind::Site(site(c)?),
        "shot" => shot(c)?,
        "path" => path(c)?,
        "template" => StmtKind::Template {
            name: c.name("a template name")?,
            body: Vec::new(),
        },
        "override" => StmtKind::Override {
            levels: c.name_items("a level or level range")?,
            body: Vec::new(),
        },
        "region" => region(c)?,
        "works" => StmtKind::Works,
        "option" => StmtKind::Option {
            name: c.name("an option name")?,
            body: Vec::new(),
        },
        "shaft" => {
            let form = "shaft air within A/1 .. B/2 levels L00..RF for air, water";
            let name = c.name("a name for the shaft")?;
            c.word("within").map_err(|e| e.hint(form))?;
            let within = Box::new(c.rectangle()?);
            if !c.eat_word("levels") {
                return Err(c.expected("`levels`").hint(form));
            }
            let levels = c.name_items("a level range")?;
            let cars = match c.eat_word("cars") {
                true => Some(cars(c)?),
                false => None,
            };
            let media = match cars.is_none() && c.eat_word("for") {
                true => c.names("what it is for, such as air")?,
                false => Vec::new(),
            };
            let walls = match c.eat_word("walls") {
                true => Some(c.name("a wall type")?),
                false => None,
            };
            let cased = match walls.is_none() && c.eat_word("cased") {
                true => Some(cased(c)?),
                false => None,
            };
            StmtKind::Shaft {
                name,
                within,
                levels,
                media,
                cars,
                walls,
                cased,
            }
        }
        "home" => {
            let form = "home flat-1, flat-3 type A, or home flat-9 type D joins L04..L05";
            let all = c.eat(&Tok::Star);
            let names = match all {
                true => Vec::new(),
                false => c.names("a home such as flat-1").map_err(|e| e.hint(form))?,
            };
            let kind = match c.eat_word("type") {
                true => Some(c.name("a word for the type").map_err(|e| e.hint(form))?),
                false => None,
            };
            if let (Some(_), Some(Tok::Plus)) = (&kind, c.peek_at(0)) {
                let e = c.expected("the end of the line, or `joins`");
                return Err(e.hint(
                    "3+1 is counted from the rooms, leave it out: home villa joins L00..L01; a type is a word: type A",
                ));
            }
            let joins = match c.eat_word("joins") {
                true => c.name_items("a level range").map_err(|e| e.hint(form))?,
                false => Vec::new(),
            };
            StmtKind::Home {
                names,
                all,
                kind,
                joins,
            }
        }
        "unit" => {
            let form = "unit shop-1, shop-2, or unit flat-1 on L01 with store-1, garage-1";
            StmtKind::Unit {
                names: c.names("a room or a home").map_err(|e| e.hint(form))?,
                levels: match c.eat_word("on") {
                    true => c.name_items("a level").map_err(|e| e.hint(form))?,
                    false => Vec::new(),
                },
                with: match c.eat_word("with") {
                    true => c
                        .names("a room such as store-1")
                        .map_err(|e| e.hint(form))?,
                    false => Vec::new(),
                },
            }
        }
        "shares" => {
            use crate::model::ShareBy;
            let form = "shares 1000 by gross; also by net, by equal";
            let of = whole(c, "shares", 1, 1_000_000).map_err(|e| e.hint(form))?;
            c.word("by").map_err(|e| e.hint(form))?;
            let (w, span) = c.ident("gross, net or equal").map_err(|e| e.hint(form))?;
            let by = ShareBy::ALL.into_iter().find(|b| b.word() == w);
            let msg = || {
                err(
                    span,
                    "E0011",
                    format!("expected gross, net or equal, found \"{w}\""),
                )
            };
            StmtKind::Shares {
                of,
                by: by.ok_or_else(|| msg().hint(form))?,
            }
        }
        "conducts" => {
            let form = "conducts masonry 0.33, in W/mK";
            let material = c.name("a material such as masonry");
            StmtKind::Conducts {
                material: material.map_err(|e| e.hint(form))?,
                value: between(c, "conducts", 0.001, 500.0).map_err(|e| e.hint(form))?,
            }
        }
        "vapour" => {
            let form = "vapour wool 1 (mu: how many times harder than air it is to get through), vapour foil sd 100 (metres of air, whatever its thickness)";
            let material = c.name("a material such as wool");
            let material = material.map_err(|e| e.hint(form))?;
            let sd = c.eat_word("sd");
            let v = match sd {
                true => between(c, "sd", 0.0, 1_000_000.0),
                false => between(c, "vapour", 1.0, 10_000_000.0),
            };
            let v = v.map_err(|e| e.hint(form))?;
            StmtKind::Vapour {
                material,
                value: match sd {
                    true => crate::model::Vapour::Sd(v),
                    false => crate::model::Vapour::Mu(v),
                },
            }
        }
        "people" => {
            let form = "people 10 m2 for office, or people 30 for classroom";
            let each = between(c, "people", 0.1, 100_000.0).map_err(|e| e.hint(form))?;
            let by_area = c.eat_word("m2");
            c.word("for").map_err(|e| e.hint(form))?;
            StmtKind::People {
                each,
                by_area,
                uses: c.uses("a use such as office").map_err(|e| e.hint(form))?,
            }
        }
        "demand" => {
            let form = "demand office air 36 per person; or per m2, per room, per toilet";
            let uses = c.uses("a use such as office").map_err(|e| e.hint(form))?;
            let medium = c.name("a medium such as air").map_err(|e| e.hint(form))?;
            let each = between(c, "demand", 0.0001, 1_000_000.0).map_err(|e| e.hint(form))?;
            c.word("per").map_err(|e| e.hint(form))?;
            let per = c.name("person, m2, room or a kind of furniture");
            let per = match per.map_err(|e| e.hint(form))?.text.as_str() {
                "person" => Per::Person,
                "m2" => Per::Area,
                "room" => Per::Room,
                piece => Per::Piece(piece.to_string()),
            };
            StmtKind::Demand {
                uses,
                medium,
                each,
                per,
            }
        }
        "needs" => {
            let form = "needs wc, bath water, drain";
            StmtKind::Needs {
                uses: c.uses("a use such as bath").map_err(|e| e.hint(form))?,
                media: c
                    .names("what it needs, such as water")
                    .map_err(|e| e.hint(form))?,
            }
        }
        "massing" => {
            let form = "massing office within A/1 .. D/3 levels L00..L05";
            let usage = c.usage("a use such as office")?;
            c.word("within").map_err(|e| e.hint(form))?;
            let within = Box::new(c.rectangle()?);
            if !c.eat_word("levels") && !c.eat_word("level") {
                return Err(c.expected("`levels`").hint(form));
            }
            StmtKind::Massing {
                usage,
                within,
                levels: c.name_items("a level, level range or `*`")?,
                name: match c.eat_word("as") {
                    true => Some(c.name("a name")?),
                    false => None,
                },
            }
        }
        "section" => {
            let name = c.name("a section name")?;
            c.word("along")
                .map_err(|e| e.hint("write a section as: section S1 along B from 1 to 6"))?;
            let axis = c.name("a grid axis")?;
            let offset = if c.eat_word("offset") {
                c.number("an offset in mm")?
            } else {
                0.0
            };
            c.word("from")?;
            let from = c.name("the axis where the section starts")?;
            c.word("to")?;
            let to = c.name("the axis where the section ends")?;
            let look = if c.eat_word("look") {
                Some(c.name("a direction: north, south, east or west")?)
            } else {
                None
            };
            StmtKind::Section {
                name,
                axis,
                offset,
                from,
                to,
                look,
            }
        }
        w if ElemKind::parse(w).is_some() || ["remove", "replace", "rooms"].contains(&w) => {
            return Err(err(span, "E0014", format!("`{w}` outside a block"))
                .hint("put elements under `template <name>` or `override <levels>`, indented"));
        }
        w => {
            return Err(err(span, "E0010", format!("unknown statement \"{w}\""))
                .hint(format!("statements: {STATEMENTS}")));
        }
    };
    c.end()?;
    Ok(kind)
}

/// `board sales modern A1 title "…": shot street, plan L00, home flat-1, figures`
fn board(c: &mut Cursor) -> R<StmtKind> {
    let form = "board sales modern A1: shot street, plan L00, home flat-1, section long, view south, figures";
    let name = c.name("a name for the board").map_err(|e| e.hint(form))?;
    let (mut title, mut modern, mut paper) = (None, None, None);
    while !c.eat(&Tok::Colon) {
        let (w, span) = c
            .ident("`calm`, `modern`, `A3`, `A1`, `title` or `:`")
            .map_err(|e| e.hint(form))?;
        match w.as_str() {
            "calm" | "modern" if modern.is_none() => modern = Some(w == "modern"),
            "A3" | "A1" if paper.is_none() => paper = Some(w),
            "title" if title.is_none() => title = Some(string(c, "the title")?),
            _ => {
                let msg = format!("`{w}` says nothing about a board");
                return Err(err(span, "E0148", msg).hint(form));
            }
        }
    }
    let mut shows = Vec::new();
    loop {
        let what = c.name("what the board shows").map_err(|e| e.hint(form))?;
        let which = match what.text.as_str() {
            "shot" | "plan" | "home" | "section" | "view" => {
                Some(c.name(&format!("which {what}")).map_err(|e| e.hint(form))?)
            }
            "figures" => None,
            w => {
                let msg = format!("a board shows no `{w}`");
                return Err(err(what.span, "E0148", msg).hint(form));
            }
        };
        shows.push((what, which));
        if !c.eat(&Tok::Comma) {
            break;
        }
    }
    Ok(StmtKind::Board {
        name,
        title,
        modern: modern.unwrap_or(false),
        paper: paper.unwrap_or_else(|| "A3".into()),
        shows,
    })
}

/// `sheets rooms kitchen, L00/bath`
fn sheets(c: &mut Cursor) -> R<StmtKind> {
    let form = "sheets rooms kitchen, bath   # a use, a name or L00/kitchen";
    c.word("rooms").map_err(|e| e.hint(form))?;
    Ok(StmtKind::Sheets {
        rooms: rooms_of(c, form)?,
    })
}

const POINTS_OF: &str = "e.g. points bath: socket on east from south 300 height 1100, water of basin height 600, no light, light x6 (rows), light for 300 lux";

/// `points bath: socket x2 on east from south 300 height 1100, light over table, no socket of basin`
fn points(c: &mut Cursor) -> R<StmtKind> {
    let rooms = rooms_of(c, POINTS_OF)?;
    let mut items = Vec::new();
    if c.eat(&Tok::Colon) {
        loop {
            let span = c.span();
            items.push((point(c)?, span));
            if !c.eat(&Tok::Comma) {
                break;
            }
        }
    }
    if c.peek().is_some() {
        let e = c.expected("`:`, `,`, `height`, `as` or the end of the line");
        return Err(e.hint(POINTS_OF));
    }
    Ok(StmtKind::Points { rooms, items })
}

fn point(c: &mut Cursor) -> R<crate::model::PointItem> {
    use crate::model::{POINTS, PointItem, Rows};
    /// Lamps in the rows of one room.
    const MOST: u32 = 200;
    let no = c.eat_word("no");
    let (w, span) = c
        .ident("a point such as socket")
        .map_err(|e| e.hint(POINTS_OF))?;
    let word = crate::model::usual("point", &w);
    let twice = ["double", "twin", "two"].contains(&w.as_str());
    let known = POINTS.into_iter().find(|x| *x == word);
    // any other word is a type of lamp; whether there is one is seen later
    let lamp = (known.is_none() && !no && !twice).then(|| w.clone());
    let Some(sort) = known.or(lamp.as_ref().map(|_| "light")) else {
        let msg = format!("unknown point \"{w}\"");
        let hint = match w.as_str() {
            "double" | "twin" | "two" => "two side by side: `socket x2 on north`".to_string(),
            _ => format!("points: {}", POINTS.join(", ")),
        };
        return Err(err(span, "E0031", msg).hint(hint));
    };
    if no {
        let of = match c.eat_word("of") {
            true => Some(c.name("a piece of the room")?.text),
            false => None,
        };
        return Ok(PointItem::No { sort, of });
    }
    let at = c.span();
    let count = match c.peek_at(0) {
        Some(Tok::Ident(w)) => w.strip_prefix('x').and_then(|n| n.parse::<u32>().ok()),
        _ => None,
    };
    c.pos += usize::from(count.is_some());
    let on = c.eat_word("on");
    let next = c.peek_at(0).cloned();
    let lux = matches!(&next, Some(Tok::Ident(w)) if w == "for");
    let ends = match next {
        None | Some(Tok::Comma) => true,
        Some(Tok::Ident(w)) => w == "as",
        _ => false,
    };
    if sort == "light" && !on && (lux && count.is_none() || ends) {
        // one alone is in the middle
        let count = if lux { None } else { count.or(Some(1)) };
        let many = match count {
            Some(n) if (1..=MOST).contains(&n) => Rows::Count(n),
            Some(n) => {
                let msg = format!("x{n} are no rows");
                let hint = format!("one to {MOST} lamps: light x6, or light for 300 lux");
                return Err(err(at, "E0011", msg).hint(hint));
            }
            None => {
                c.word("for")?;
                let v = between(c, "light for", 1.0, 20_000.0)?;
                if !c.eat_word("lx") {
                    c.word("lux").map_err(|e| e.hint("light for 300 lux"))?;
                }
                Rows::Lux(v)
            }
        };
        let name = named(c)?;
        return Ok(PointItem::Rows { lamp, many, name });
    }
    let count = count.unwrap_or(1);
    if !(1..=6).contains(&count) || (count > 1 && !on) {
        let msg = format!("x{count} does not go with this point");
        return Err(err(at, "E0011", msg).hint("up to six side by side: socket x2 on south"));
    }
    let height = |c: &mut Cursor| c.number("the height over the floor");
    if on {
        let side_ = side(c)?;
        let from = match c.eat_word("from") {
            true => Some((side(c)?, c.number("the distance from that end")?)),
            false => None,
        };
        let height = match c.eat_word("height") {
            true => Some(height(c)?),
            false => None,
        };
        let name = named(c)?;
        return Ok(PointItem::On {
            sort,
            count,
            side: side_,
            from,
            height,
            name,
            lamp,
        });
    }
    if c.eat_word("of") {
        let of = c.name("a piece of the room")?.text;
        // a lamp may stay where it is
        let stays = lamp.is_some() && !matches!(c.peek_at(0), Some(Tok::Ident(w)) if w == "height");
        let height = match stays {
            true => None,
            false => {
                c.word("height").map_err(|e| e.hint(POINTS_OF))?;
                Some(height(c)?)
            }
        };
        return Ok(PointItem::Change {
            sort,
            of,
            height,
            lamp,
        });
    }
    let over = if c.eat_word("over") {
        Some(c.name("a piece of the room")?.text)
    } else if c.eat_word("centre") {
        None
    } else {
        let e = c.expected("`on`, `of`, `over` or `centre`");
        return Err(e.hint(POINTS_OF));
    };
    if !["light", "socket", "data", "power"].contains(&sort) {
        let msg = format!("no {sort} comes from the ceiling");
        return Err(err(span, "E0011", msg).hint("on a wall: water on north height 550"));
    }
    let name = named(c)?;
    Ok(PointItem::Ceiling {
        sort,
        lamp,
        over,
        name,
    })
}

/// `as table-light`
fn named(c: &mut Cursor) -> R<Option<String>> {
    Ok(match c.eat_word("as") {
        true => Some(c.name("a name")?.text),
        false => None,
    })
}

/// `kitchen, L00/bath`
fn rooms_of(c: &mut Cursor, form: &str) -> R<Vec<Name>> {
    let mut rooms = Vec::new();
    loop {
        let mut room = c
            .name("a use or the name of a room")
            .map_err(|e| e.hint(form))?;
        if c.eat(&Tok::Slash) {
            let mut on = c.name("the room on that level").map_err(|e| e.hint(form))?;
            // its id: L00/space/bath
            if on.text == "space" && c.eat(&Tok::Slash) {
                on = c.name("the room on that level").map_err(|e| e.hint(form))?;
            }
            room.text = format!("{}/{}", room.text, on.text);
        }
        rooms.push(room);
        if !c.eat(&Tok::Comma) {
            break;
        }
    }
    Ok(rooms)
}

fn string(c: &mut Cursor, what: &str) -> R<String> {
    match c.peek_at(0) {
        Some(Tok::Str(s)) => {
            c.pos += 1;
            Ok(s.clone())
        }
        _ => Err(c.expected(&format!("{what} in quotes"))),
    }
}

/// `title project "…" client "…" by "…" date "…"`, any of them once.
fn title(c: &mut Cursor) -> R<StmtKind> {
    let form = "e.g. title client \"A. Builder\" by \"M. Drawer\" date \"2026-05-12\"";
    let mut all: Vec<(&'static str, String)> = Vec::new();
    while c.peek().is_some() || all.is_empty() {
        let words = crate::model::TITLE_WORDS;
        let word = words.into_iter().find(|w| c.eat_word(w));
        let Some(word) = word.filter(|w| all.iter().all(|a| a.0 != *w)) else {
            return Err(c
                .expected("one of project, client, by, date, issue, each once")
                .hint(form));
        };
        all.push((word, string(c, "its text").map_err(|e| e.hint(form))?));
    }
    Ok(StmtKind::Title(all))
}

/// `style <name>[: <word> <look>[, …]]`
fn style(c: &mut Cursor) -> R<StmtKind> {
    let form = "e.g. style japandi: sofa sage, wood walnut";
    let name = c.name("the name of a style").map_err(|e| e.hint(form))?;
    let mut sets: Vec<(Name, Name)> = Vec::new();
    if c.eat(&Tok::Colon) {
        loop {
            let word = c.name("what the look is for").map_err(|e| e.hint(form))?;
            if !styled(&word.text) {
                let msg = format!("a style has no \"{word}\"");
                let all = STYLED.join(", ");
                let hint = format!("words: {all}, or a kind of piece such as sofa");
                return Err(err(word.span, "E0016", msg).hint(hint));
            }
            if sets.iter().any(|s| s.0.text == word.text) {
                return Err(err(word.span, "E0018", format!("`{word}` given twice")));
            }
            sets.push((
                word,
                c.name("a look or material").map_err(|e| e.hint(form))?,
            ));
            if !c.eat(&Tok::Comma) {
                break;
            }
        }
    }
    Ok(StmtKind::Style { name, sets })
}

/// `finish <use or room>[, …] [levels <range>] [floor <material> [dLw <dB>] [warm [<mm>]]] [walls <material>] [skirting <material>]
/// [ceiling <material> [drop <mm>] [border [<side>] <width> drop <mm> [cove]]]`
fn finish(c: &mut Cursor) -> R<StmtKind> {
    let shape = "e.g. finish bath, kitchen floor tile walls tile ceiling board drop 400";
    let mut uses = vec![c.usage("the use of a space")?];
    while c.eat(&Tok::Comma) {
        uses.push(c.usage("the use of a space")?);
    }
    let nearer = "for one level: finish hall levels L00 ceiling board drop 300; for one room its name: finish house.hall ceiling board";
    if c.eat(&Tok::Slash) || c.eat_word("on") || c.eat_word("within") {
        return Err(err(c.span(), "E0011", "expected `levels`").hint(nearer));
    }
    let levels = match c.eat_word("levels") || c.eat_word("level") {
        true => c.name_items("a level range")?,
        false => Vec::new(),
    };
    let mut finish = RoomFinish::default();
    if c.peek().is_none() {
        let msg = "expected floor, walls, skirting or ceiling";
        return Err(err(c.eol, "E0011", msg).hint(shape));
    }
    while c.peek().is_some() {
        let (key, at) = c.ident("floor, walls, skirting or ceiling")?;
        if key == "drop" && finish.ceiling.is_some() {
            finish.drop = between(c, "drop", 0.0, 3000.0)?;
            continue;
        }
        if key == "border" && finish.ceiling.is_some() {
            if finish.border.is_some() {
                return Err(err(at, "E0018", "`border` given twice"));
            }
            let shape = "e.g. finish living ceiling board drop 100 border 600 drop 300";
            let side = Along::ALL.into_iter().find(|s| c.eat_word(s.word()));
            let width = between(c, "border", 100.0, 3000.0)?;
            if !c.eat_word("drop") {
                let msg = "expected `drop` and how far the border hangs below the slab";
                return Err(err(c.span(), "E0011", msg).hint(shape));
            }
            let on = c.span();
            let drop = between(c, "drop", 0.0, 3000.0)?;
            if drop < finish.drop + 50.0 {
                let msg = "a border hangs 50 or more lower than the rest of the ceiling";
                return Err(err(on, "E0011", msg).hint(shape));
            }
            let lit = c.span();
            let cove = c.eat_word("cove");
            if cove && (width < 200.0 || drop < finish.drop + 120.0) {
                let msg = "light needs a border 200 or more wide that hangs 120 or more lower than the rest";
                return Err(err(lit, "E0011", msg).hint(shape));
            }
            finish.border = Some(Border {
                side,
                width,
                drop,
                cove,
            });
            continue;
        }
        let on = match key.as_str() {
            "floor" => &mut finish.floor,
            "walls" => &mut finish.walls,
            "skirting" => &mut finish.skirting,
            "ceiling" => &mut finish.ceiling,
            "levels" | "level" | "on" => {
                let msg = "`levels` comes before what the rooms wear";
                return Err(err(at, "E0011", msg).hint(nearer));
            }
            _ => {
                let msg = format!("unknown property \"{key}\" for a finish");
                return Err(err(at, "E0016", msg).hint(shape));
            }
        };
        if on.is_some() {
            return Err(err(at, "E0018", format!("`{key}` given twice")));
        }
        *on = Some(c.ident("a material")?.0);
        if key == "floor" && c.eat_word("dLw") {
            let shape = "what a floor takes away of steps, as its test says: finish bedroom floor carpet dLw 24";
            finish.takes = Some(whole(c, "dLw", 0, 60).map_err(|e| e.hint(shape))? as i32);
        }
        if key == "floor" && c.eat_word("warm") {
            let shape = "pipes that warm the floor, mm apart: finish living floor oak warm 150";
            finish.warm = Some(match c.peek_at(0) {
                Some(Tok::Num(..)) => between(c, "warm", 50.0, 300.0).map_err(|e| e.hint(shape))?,
                _ => 150.0,
            });
        }
    }
    Ok(StmtKind::Finish {
        uses,
        levels,
        finish,
    })
}

/// `render 20, wool 80, masonry 200, board 12.5 x2, stud 75 wool`: what follows `layers`.
fn layers(c: &mut Cursor, kind: Kind) -> R<Vec<Layer>> {
    let shape = match kind {
        Kind::Slab => "from the top down: layers tile 15, screed 50, concrete 200, plaster 10",
        _ => "from outside to inside: layers render 20, wool 80, masonry 200, plaster 15",
    };
    let mut all: Vec<Layer> = Vec::new();
    loop {
        let (material, at) = c.ident("a material").map_err(|e| e.hint(shape))?;
        if type_props(kind).iter().any(|p| p.0 == material) {
            let msg = format!("expected a material, found `{material}`");
            return Err(err(at, "E0011", msg).hint(shape));
        }
        let what = format!("the thickness of the {material}");
        let from = c.span();
        let thickness = c.number(&what).map_err(|e| e.hint(shape))?;
        if thickness <= 0.0 {
            return Err(err(from, "E0011", "a layer is thicker than 0").hint(shape));
        }
        let word = |c: &Cursor| match c.peek_at(0) {
            Some(Tok::Ident(w)) => Some(w.clone()),
            _ => None,
        };
        let sheets = |w: String| w.strip_prefix('x')?.parse::<u32>().ok();
        let mut count = 1;
        if let Some(n) = word(c).and_then(sheets) {
            if !(1..=20).contains(&n) {
                return Err(err(c.span(), "E0011", "1 to 20 sheets of a layer").hint(shape));
            }
            count = n;
            c.pos += 1;
        }
        let other = |w: &String| type_props(kind).iter().all(|p| p.0 != w);
        // `stud 160 timber wool`: what they are of, then what is between them
        let of = |w: &String| material == "stud" && Layer::part(w).is_some();
        let studs = word(c).filter(of);
        c.pos += usize::from(studs.is_some());
        let fill = word(c).filter(|w| material == "stud" && other(w));
        c.pos += usize::from(fill.is_some());
        // how well it keeps warmth is not said here
        let more = |t: Option<&Tok>| matches!(t, Some(Tok::Num(..)));
        let odd = match c.peek_at(0) {
            Some(Tok::Num(..) | Tok::LParen | Tok::Equals | Tok::Slash) => true,
            Some(Tok::Ident(w)) => other(w) && more(c.peek_at(1)),
            _ => false,
        };
        if odd {
            let msg = format!("a layer is a material and its thickness, `{material} 190`");
            let hint =
                format!("what it conducts is a line of its own: conducts {material} 0.33 (W/mK)");
            return Err(err(c.span(), "E0011", msg).hint(hint));
        }
        all.push(Layer {
            material,
            thickness,
            count,
            fill,
            studs,
        });
        if !c.eat(&Tok::Comma) {
            return Ok(all);
        }
    }
}

/// `panels clear x3, dark shift 1`
fn panels(c: &mut Cursor) -> R<PropValue> {
    let shape = "looks or materials in a row, e.g. panels clear x3, dark";
    let mut all = Vec::new();
    let number = |c: &mut Cursor, least: u32, what: &str| -> R<u32> {
        let at = c.span();
        let v = c.number(what)?;
        match v.fract() == 0.0 && (f64::from(least)..=100.0).contains(&v) {
            true => Ok(v as u32),
            false => Err(err(at, "E0011", format!("{what} is {least} to 100"))),
        }
    };
    loop {
        let word = c
            .name("a look or material name")
            .map_err(|e| e.hint(shape))?;
        let times = match c.peek_at(0) {
            Some(Tok::Ident(w)) => w.strip_prefix('x').and_then(|n| n.parse::<u32>().ok()),
            _ => None,
        };
        if let Some(n) = times {
            if !(1..=100).contains(&n) {
                return Err(err(c.span(), "E0011", "1 to 100 panels in a row").hint(shape));
            }
            c.pos += 1;
        }
        all.push((word.text, times.unwrap_or(1)));
        if !c.eat(&Tok::Comma) {
            break;
        }
    }
    let shift = match c.eat_word("shift") {
        true => number(c, 1, "the shift per storey")?,
        false => 0,
    };
    Ok(PropValue::Panels(all, shift))
}

/// Boards and panels are no narrower (mm).
const NARROW: f64 = 20.0;

/// `look <name> colour "<rrggbb>" [rough 0..1] [metal 0..1] [opacity 0..1] [texture brick]
/// [joints upright 120 | lying 200 | 1200x600]`
fn look(c: &mut Cursor) -> R<StmtKind> {
    let name = c.name("a look name")?;
    let shape = "e.g. look brick colour \"9a4b3c\" rough 0.9";
    c.word("colour").map_err(|e| e.hint(shape))?;
    let span = c.peek().map_or(c.eol, |t| t.span);
    let text = string(c, "a colour").map_err(|e| e.hint(shape))?;
    let hex = text.strip_prefix('#').unwrap_or(&text);
    let byte = |i: usize| {
        let two = hex.get(i..i + 2).filter(|_| hex.len() == 6)?;
        let digits = two.bytes().all(|b| b.is_ascii_hexdigit());
        digits.then(|| u8::from_str_radix(two, 16).ok()).flatten()
    };
    let (Some(r), Some(g), Some(b)) = (byte(0), byte(2), byte(4)) else {
        let msg = format!("\"{text}\" is not a colour");
        return Err(err(span, "E0030", msg).hint("six hex digits: red, green, blue"));
    };
    let mut finish = Finish {
        colour: [r, g, b],
        rough: 0.9,
        metal: 0.0,
        opacity: 1.0,
        texture: None,
        joints: None,
    };
    while c.peek().is_some() {
        let (key, at) = c.ident("rough, metal, opacity, texture or joints")?;
        if key == "texture" {
            let (w, at) = c.ident("a texture")?;
            finish.texture = TEXTURES.into_iter().find(|t| *t == w);
            if finish.texture.is_none() {
                return Err(err(at, "E0016", format!("unknown texture \"{w}\""))
                    .hint(format!("textures: {}", TEXTURES.join(", "))));
            }
            continue;
        }
        if key == "joints" {
            let shape = "joints upright 120 (boards), lying 200, or 1200x600 (panels)";
            let (wide, high) = if c.eat_word("upright") {
                let of = c.number("the width of a board");
                (of.map_err(|e| e.hint(shape))?, 0.0)
            } else if c.eat_word("lying") {
                let of = c.number("the height of a board");
                (0.0, of.map_err(|e| e.hint(shape))?)
            } else {
                c.size().map_err(|e| e.hint(shape))?
            };
            if [wide, high].iter().any(|v| *v != 0.0 && *v < NARROW) {
                let msg = format!("joints are {NARROW} or more apart");
                return Err(err(at, "E0011", msg).hint(shape));
            }
            finish.joints = Some(Joints { wide, high });
            continue;
        }
        let v = c.number("a number from 0 to 1")?;
        if !(0.0..=1.0).contains(&v) {
            return Err(err(at, "E0030", format!("{key} {v}: it goes from 0 to 1")));
        }
        match key.as_str() {
            "rough" => finish.rough = v,
            "metal" => finish.metal = v,
            "opacity" => finish.opacity = v,
            _ => {
                let msg = format!("unknown property \"{key}\" for a look");
                return Err(err(at, "E0016", msg)
                    .hint("look properties: rough, metal, opacity, texture, joints"));
            }
        }
    }
    Ok(StmtKind::Look { name, finish })
}

/// What comes after `cased`: a wall type, and the size of a panel with the side it is on.
fn cased(c: &mut Cursor) -> R<Cased> {
    let form = "shaft soil within … levels L00..L01 for drain cased IW access 600x600 on east";
    let wall = c.name("a wall type").map_err(|e| e.hint(form))?;
    let access = match c.eat_word("access") {
        true => {
            let size = c.size().map_err(|e| e.hint(form))?;
            let on = match c.eat_word("on") {
                true => Some(side(c)?),
                false => None,
            };
            Some((size, on))
        }
        false => None,
    };
    Ok(Cased { wall, access })
}

/// What comes after `cars`: how many, a lift type and the side of the doors.
fn cars(c: &mut Cursor) -> R<Cars> {
    let form = "shaft lift within lift levels B1..L12 cars 2 P13 doors south";
    let count = match c.peek_at(0) {
        Some(Tok::Num(..)) => {
            let span = c.peek().map_or(c.eol, |t| t.span);
            let n = between(c, "cars", 1.0, 8.0)?;
            if n.fract() != 0.0 {
                return Err(err(span, "E0011", format!("{n} cars")).hint(form));
            }
            n as u32
        }
        _ => 1,
    };
    let lift = c.name("a lift type").map_err(|e| e.hint(form))?;
    c.word("doors").map_err(|e| e.hint(form))?;
    let doors = side(c)?;
    let stops = match c.eat_word("stops") {
        true => c.name_items("a level or level range")?,
        false => Vec::new(),
    };
    Ok(Cars {
        count,
        lift,
        doors,
        stops,
    })
}

/// A side of the plot or of a shaft: north, south, east or west.
fn side(c: &mut Cursor) -> R<Look> {
    let (w, span) = c.ident("north, south, east or west")?;
    Look::parse(&w).ok_or_else(|| {
        err(span, "E0031", format!("\"{w}\" is not a side")).hint("sides: north, south, east, west")
    })
}

/// A number between `lo` and `hi`.
fn between(c: &mut Cursor, what: &str, lo: f64, hi: f64) -> R<f64> {
    let span = c.peek().map_or(c.eol, |t| t.span);
    let v = c.number(&format!("a number for `{what}`"))?;
    if (lo..=hi).contains(&v) {
        Ok(v)
    } else if hi == f64::MAX {
        Err(err(
            span,
            "E0031",
            format!("{what} {v}: it cannot be less than {lo}"),
        ))
    } else {
        Err(err(
            span,
            "E0031",
            format!("{what} {v}: it goes from {lo} to {hi}"),
        ))
    }
}

/// A number for each month, from January.
fn twelve(c: &mut Cursor, what: &str, lo: f64, hi: f64) -> R<[f64; 12]> {
    let mut v = [0.0; 12];
    for (i, x) in v.iter_mut().enumerate() {
        if c.peek().is_none() {
            let msg = format!("`site {what}` has {i} numbers and needs twelve, from January");
            return Err(err(c.eol, "E0031", msg));
        }
        *x = between(c, what, lo, hi)?;
    }
    Ok(v)
}

/// ```text
/// site latitude 41.01 longitude 28.98 [north 15] [zone 3]
/// site climate 3
/// site cold -12
/// site hot 36
/// site months -1 1 6 11 16 20 23 23 18 13 7 2
/// site sun 45 65 110 …
/// site ground 8000 [south 12000 …] [at -150] [look grass]
/// site street south width 12000 [look asphalt]
/// site neighbour west gap 3000 size 15000x20000 height 18000 [at 2000] [look massing]
/// site trees south [every 8000] [height 7000] [gap 2000]
/// site hedge west [height 1800] [thick 600] [gap 300 [from house]] [at 0] [length 8000] [gate 1200 [at 3000]] [look hedge]
/// site lights paving|trees|pool|doors [north] [every 3000] [lamp POST]
/// site pool south gap 5000 size 9000x4000 [at 1000] [rim 500] [depth 1400] [look pool]
/// site paving south [gap 0] size 15000x4000 [at 0] [look paving]
/// ```
fn site(c: &mut Cursor) -> R<SiteStmt> {
    const MM: f64 = f64::MAX;
    let (w, span) = c.ident(
        "latitude, climate, cold, hot, months, sun, ground, street, neighbour, trees, hedge, fence, bed, lights, pool or paving",
    )?;
    let look = |c: &mut Cursor| Ok(c.name("a look or material name")?.text);
    let unknown = |c: &Cursor, clauses: &str| {
        let e = c.expected("a clause of `site`");
        e.hint(format!("{w} takes {clauses}"))
    };
    match w.as_str() {
        "climate" => {
            let n = between(c, "climate", 1.0, 9.0)?;
            Ok(SiteStmt::Climate(n as u8))
        }
        "cold" => Ok(SiteStmt::Cold(between(c, "cold", -60.0, 18.0)?)),
        "hot" => Ok(SiteStmt::Hot(between(c, "hot", 10.0, 60.0)?)),
        "months" => Ok(SiteStmt::Months(twelve(c, "months", -60.0, 50.0)?)),
        "sun" => Ok(SiteStmt::Sun(twelve(c, "sun", 0.0, 400.0)?)),
        "latitude" => {
            let latitude = between(c, "latitude", -90.0, 90.0)?;
            c.word("longitude")?;
            let longitude = between(c, "longitude", -180.0, 180.0)?;
            let (mut north, mut ahead) = (0.0, None);
            while c.peek().is_some() {
                if c.eat_word("north") {
                    north = between(c, "north", -360.0, 360.0)?;
                } else if c.eat_word("zone") {
                    ahead = Some(between(c, "zone", -12.0, 14.0)?);
                } else {
                    return Err(unknown(c, "longitude, north, zone"));
                }
            }
            Ok(SiteStmt::Place(Place {
                latitude,
                longitude,
                north,
                ahead,
            }))
        }
        "ground" => {
            let mut g = Ground {
                margins: [between(c, "ground", 0.0, MM)?; 4],
                elevation: 0.0,
                falls: None,
                look: "grass".into(),
            };
            while c.peek().is_some() {
                if c.eat_word("at") {
                    g.elevation = c.number("the height of the ground")?;
                } else if c.eat_word("falls") {
                    let by = between(c, "falls", 1.0, MM)?;
                    g.falls = Some(Fall { by, to: side(c)? });
                } else if c.eat_word("look") {
                    g.look = look(c)?;
                } else if Look::ALL.iter().any(|l| c.is_word(l.name())) {
                    let s = side(c)?;
                    g.margins[s as usize] = between(c, s.name(), 0.0, MM)?;
                } else {
                    return Err(unknown(c, "north, south, east, west, at, falls, look"));
                }
            }
            Ok(SiteStmt::Ground(g))
        }
        "street" => {
            let side = side(c)?;
            c.word("width")?;
            let width = between(c, "width", 1.0, MM)?;
            let look = match c.eat_word("look") {
                true => look(c)?,
                false => "asphalt".into(),
            };
            Ok(SiteStmt::Street(Street { side, width, look }))
        }
        "pit" => {
            let form = "site pit room 800, site pit room 800 slope 60 degrees";
            c.word("room").map_err(|e| e.hint(form))?;
            let room = between(c, "room", 0.0, 10_000.0)?;
            let mut slope = 90.0;
            if c.eat_word("slope") {
                slope = between(c, "slope", 20.0, 90.0)?;
                c.word("degrees").map_err(|e| e.hint(form))?;
            }
            Ok(SiteStmt::Pit(crate::model::Pit { room, slope }))
        }
        "trees" => {
            let mut t = Trees {
                side: side(c)?,
                every: 8000.0,
                height: 7000.0,
                gap: 2000.0,
                plant: None,
                by: None,
            };
            while c.peek().is_some() {
                if c.eat_word("every") {
                    t.every = between(c, "every", 1000.0, MM)?;
                } else if c.eat_word("height") {
                    t.height = between(c, "height", 1000.0, 40_000.0)?;
                } else if c.eat_word("gap") {
                    t.gap = between(c, "gap", 0.0, MM)?;
                } else if c.eat_word("plant") {
                    t.plant = Some(string(c, "what they are")?);
                } else {
                    return Err(unknown(c, "every, height, gap, plant"));
                }
            }
            Ok(SiteStmt::Trees(t))
        }
        "tree" => {
            const TREE: &str =
                "site tree at patio.se height 6000 gap 1500   # patio: a paving `as patio`; also pool.nw, house.ne";
            c.word("at").map_err(|e| e.hint(TREE))?;
            let n = c.name("a corner such as patio.se").map_err(|e| e.hint(TREE))?;
            let corners = [("sw", (-1, -1)), ("se", (1, -1)), ("ne", (1, 1)), ("nw", (-1, 1))];
            let (of, corner) = n.text.rsplit_once('.').unwrap_or((&n.text, ""));
            let Some((_, out)) = corners.into_iter().find(|x| x.0 == corner) else {
                let msg = format!("`{}` is no corner: .sw .se .ne .nw", n.text);
                return Err(err(n.span, "E0011", msg).hint(TREE));
            };
            let mut t = Trees {
                side: if out.1 > 0 { Look::North } else { Look::South },
                every: 1000.0,
                height: 6000.0,
                gap: 1500.0,
                plant: None,
                by: Some(crate::model::Beacon {
                    name: of.to_string(),
                    out,
                }),
            };
            while c.peek().is_some() {
                if c.eat_word("height") {
                    t.height = between(c, "height", 1000.0, 40_000.0)?;
                } else if c.eat_word("gap") {
                    t.gap = between(c, "gap", 500.0, MM)?;
                } else if c.eat_word("plant") {
                    t.plant = Some(string(c, "what it is")?);
                } else {
                    return Err(unknown(c, "height, gap, plant"));
                }
            }
            Ok(SiteStmt::Trees(t))
        }
        "hedge" | "fence" | "bed" => {
            let (kind, height, thick, gap, own) = match w.as_str() {
                "hedge" => (EdgingKind::Hedge, 1800.0, 600.0, 300.0, "hedge"),
                "fence" => (EdgingKind::Fence, 1200.0, 80.0, 50.0, "timber"),
                _ => (EdgingKind::Bed, 500.0, 800.0, 300.0, "shrubs"),
            };
            let mut x = Edging {
                kind,
                side: side(c)?,
                height,
                thick,
                gap,
                by_house: false,
                at: None,
                length: None,
                gates: Vec::new(),
                plants: Vec::new(),
                look: own.into(),
                from: Default::default(),
            };
            while c.peek().is_some() {
                if c.eat_word("height") {
                    x.height = between(c, "height", 100.0, 5000.0)?;
                } else if c.eat_word("thick") {
                    x.thick = between(c, "thick", 20.0, 10_000.0)?;
                } else if c.eat_word("gap") {
                    x.gap = between(c, "gap", 0.0, MM)?;
                } else if c.eat_word("from") {
                    c.word("house")?;
                    x.by_house = true;
                } else if c.eat_word("length") {
                    x.length = Some(between(c, "length", 100.0, MM)?);
                } else if c.eat_word("gate") {
                    x.gates.push((between(c, "gate", 500.0, 20_000.0)?, None));
                } else if c.eat_word("at") {
                    let at = c.number("a distance from the west or south end of that side")?;
                    // after `gate` it is where that begins
                    match x.gates.last_mut() {
                        Some(g) if g.1.is_none() => g.1 = Some(at),
                        _ => x.at = Some(at),
                    }
                } else if kind != EdgingKind::Fence && c.eat_word("plant") {
                    let name = string(c, "what it is")?;
                    // `3 per m` of a hedge, `7 per m2` of a bed
                    let unit = if kind == EdgingKind::Bed { "m2" } else { "m" };
                    let mut per = None;
                    if matches!(c.peek_at(0), Some(Tok::Num(..))) {
                        per = Some(between(c, "plant", 0.01, 1000.0)?);
                        let form = format!("plant \"{name}\" 3 per {unit}");
                        c.word("per").map_err(|e| e.hint(&form))?;
                        c.word(unit).map_err(|e| e.hint(&form))?;
                    }
                    x.plants.push(crate::model::Plant { name, per });
                } else if c.eat_word("look") {
                    x.look = look(c)?;
                } else {
                    let all = match kind {
                        EdgingKind::Fence => "height, thick, gap … [from house], at, length, gate … [at …], look",
                        _ => "height, thick, gap … [from house], at, length, gate … [at …], plant, look",
                    };
                    return Err(unknown(c, all));
                }
            }
            Ok(SiteStmt::Edging(x))
        }
        "lights" => {
            use crate::model::{Lights, Outdoors};
            let all = "paving, trees, pool or doors";
            let (what, span) = c.ident(all)?;
            let Some(kind) = Outdoors::ALL.into_iter().find(|k| k.name() == what) else {
                let msg = format!("unknown thing to light \"{what}\"");
                return Err(err(span, "E0031", msg).hint(format!("site lights {all}")));
            };
            let mut x = Lights {
                kind,
                side: None,
                every: None,
                lamp: None,
                from: Default::default(),
            };
            let long = matches!(kind, Outdoors::Paving | Outdoors::Pool);
            while c.peek().is_some() {
                if long && c.eat_word("every") {
                    x.every = Some(between(c, "every", 500.0, 50_000.0)?);
                } else if c.eat_word("lamp") {
                    x.lamp = Some(c.name("a `type lamp`")?.text);
                } else if x.side.is_none() && Look::ALL.iter().any(|l| c.is_word(l.name())) {
                    x.side = Some(side(c)?);
                } else {
                    let every = if long { "every, " } else { "" };
                    return Err(unknown(c, &format!("north, south, east, west, {every}lamp")));
                }
            }
            Ok(SiteStmt::Lights(x))
        }
        "path" => {
            const PATH: &str = "site path to entrance width 1400   # a door of the ground floor; [ramp] [look paving]";
            c.word("to").map_err(|e| e.hint(PATH))?;
            let mut x = crate::model::Approach {
                door: c.name("a door").map_err(|e| e.hint(PATH))?.text,
                width: 1400.0,
                look: "paving".into(),
                ramp: false,
            };
            while c.peek().is_some() {
                if c.eat_word("width") {
                    x.width = between(c, "width", 600.0, 20_000.0)?;
                } else if c.eat_word("ramp") {
                    x.ramp = true;
                } else if c.eat_word("look") {
                    x.look = look(c)?;
                } else {
                    return Err(unknown(c, "width, ramp, look"));
                }
            }
            Ok(SiteStmt::Approach(x))
        }
        "pool" | "paving" => {
            let pool = w == "pool";
            let mut x = Patch {
                side: side(c)?,
                gap: 0.0,
                size: (0.0, 0.0),
                at: None,
                look: if pool { "pool" } else { "paving" }.into(),
                rim: pool.then_some(500.0),
                depth: None,
                level: None,
                wall: None,
                guard: None,
                ways: Vec::new(),
                region: None,
                path: false,
            };
            while c.peek().is_some() {
                if c.eat_word("gap") {
                    x.gap = between(c, "gap", 0.0, MM)?;
                } else if c.eat_word("size") {
                    x.size = c.size()?;
                } else if let Some(kind) = (crate::model::Descent::ALL.into_iter())
                    .find(|k| !pool && c.eat_word(k.name()))
                {
                    x.ways.push(Way {
                        side: side(c)?,
                        kind,
                        width: None,
                        at: None,
                        to_street: false,
                    });
                } else if let Some(way) = x.ways.last_mut().filter(|_| {
                    let own = ["to", "width", "at"];
                    matches!(c.peek_at(0), Some(Tok::Ident(w)) if own.contains(&w.as_str()))
                }) {
                    // after `steps`, `drive` or `ramp` these are its own
                    if c.eat_word("to") {
                        c.word("street")?;
                        way.to_street = true;
                    } else if c.eat_word("width") {
                        way.width = Some(between(c, "width", 600.0, 20_000.0)?);
                    } else {
                        c.eat_word("at");
                        way.at = Some(c.number("a distance from the end of that side")?);
                    }
                } else if c.eat_word("at") {
                    x.at = Some(c.number("a distance from the end of the building")?);
                } else if pool && c.eat_word("rim") {
                    x.rim = Some(between(c, "rim", 0.0, 5000.0)?);
                } else if pool && c.eat_word("depth") {
                    x.depth = Some(between(c, "depth", 100.0, 5000.0)?);
                } else if !pool && c.eat_word("level") {
                    x.level = Some(c.number("a height above project zero")?);
                } else if !pool && c.eat_word("wall") {
                    x.wall = Some(between(c, "wall", 100.0, 1500.0)?);
                } else if !pool && c.eat_word("guard") {
                    x.guard = Some(between(c, "guard", 500.0, 2500.0)?);
                } else if c.eat_word("look") {
                    x.look = look(c)?;
                } else if !pool && c.eat_word("as") {
                    x.region = Some(c.name("the region it is")?.text);
                } else {
                    let rim = if pool {
                        "rim, depth, "
                    } else {
                        "as, level, wall, guard, steps, drive, ramp, "
                    };
                    let steep = ["slope", "length"].iter().any(|w| c.is_word(w));
                    if steep && x.ways.last().is_some_and(|w| w.kind != crate::model::Descent::Steps) {
                        let hint = "it runs as far as its slope asks; one line sets that: `rule ramp slope max 6 for people` (a `drive`: without `for people`)";
                        return Err(c.expected("a clause of `site`").hint(hint));
                    }
                    return Err(unknown(c, &format!("gap, size, at, {rim}look")));
                }
            }
            if x.size.0 <= 0.0 || x.size.1 <= 0.0 {
                let msg = format!("a {w} needs a `size`: along the building by away from it");
                let hint = "site pool south gap 5000 size 9000x4000, site paving south size 15000x4000";
                return Err(err(c.eol, "E0031", msg).hint(hint));
            }
            if x.guard.is_some() && x.wall.is_none() {
                let msg = "a `guard` stands on the `wall` of the paving";
                let hint = "site paving south size 9000x4000 level -3000 wall 250 guard 1000";
                return Err(err(c.eol, "E0031", msg).hint(hint));
            }
            Ok(SiteStmt::Patch(x))
        }
        "neighbour" => {
            let mut n = Neighbour {
                side: side(c)?,
                gap: 0.0,
                size: (0.0, 0.0),
                height: 0.0,
                at: None,
                look: "massing".into(),
            };
            while c.peek().is_some() {
                if c.eat_word("gap") {
                    n.gap = between(c, "gap", 0.0, MM)?;
                } else if c.eat_word("size") {
                    n.size = c.size()?;
                } else if c.eat_word("height") {
                    n.height = between(c, "height", 1.0, MM)?;
                } else if c.eat_word("at") {
                    n.at = Some(c.number("a distance from the end of the plot")?);
                } else if c.eat_word("look") {
                    n.look = look(c)?;
                } else {
                    return Err(unknown(c, "gap, size, height, at, look"));
                }
            }
            if n.size.0 <= 0.0 || n.size.1 <= 0.0 || n.height <= 0.0 {
                let msg = "a neighbour needs `size` and `height`";
                return Err(err(c.eol, "E0031", msg)
                    .hint("e.g. site neighbour west gap 3000 size 15000x20000 height 18000"));
            }
            Ok(SiteStmt::Neighbour(n))
        }
        _ => Err(err(span, "E0031", format!("unknown `site` line \"{w}\""))
            .hint("site latitude …, site climate …, site cold …, site hot …, site months …, site sun …, site ground …, site pit …, site street …, site neighbour …, site trees …, site hedge …, site fence …, site bed …, site pool …, site paving …")),
    }
}

/// `rule cars …` and `rule trees …`, after that word.
fn quota(c: &mut Cursor, cars: bool) -> R<StmtKind> {
    use crate::model::QuotaOf;
    let form = match cars {
        true => {
            "rule cars 1 for 3 homes up to 80 m2, rule cars 1 for 1 home, rule cars 1 for 30 m2 of shop, office"
        }
        false => "rule trees 1 for 30 m2 (of the plot beside the building)",
    };
    let count = between(c, "how many", 0.0, 1000.0).map_err(|e| e.hint(form))?;
    c.word("for").map_err(|e| e.hint(form))?;
    let each = between(c, "for", 0.01, 1e6).map_err(|e| e.hint(form))?;
    let mut uses = Vec::new();
    let of = if cars && (c.eat_word("homes") || c.eat_word("home")) {
        let to = match c.eat_word("up") {
            true => {
                c.word("to").map_err(|e| e.hint(form))?;
                let m = between(c, "up to", 1.0, 1e6).map_err(|e| e.hint(form))?;
                c.word("m2").map_err(|e| e.hint(form))?;
                Some(m)
            }
            false => None,
        };
        QuotaOf::Homes(to)
    } else {
        c.word("m2").map_err(|e| e.hint(form))?;
        match cars {
            true => {
                c.word("of").map_err(|e| e.hint(form))?;
                uses = c.uses("a use such as shop").map_err(|e| e.hint(form))?;
                QuotaOf::Uses(Vec::new())
            }
            false => QuotaOf::Garden,
        }
    };
    Ok(StmtKind::Quota {
        count,
        each,
        of,
        uses,
    })
}

/// What a floor ratio leaves out: `rule ratio not …`, after `ratio`.
fn ratio(c: &mut Cursor) -> R<StmtKind> {
    use crate::model::Most;
    let form = "rule ratio not stairs, lift, shaft, parking; rule ratio not parking below ground apart (not part of what `all` holds); \
                rule ratio not balcony max 20 percent of home; rule ratio not office max 70 m2; rule ratio not all max 30 percent";
    c.word("not").map_err(|e| e.hint(form))?;
    let all = c.eat_word("all");
    let uses = match all {
        true => Vec::new(),
        false => c
            .uses("stairs, ramp, lift, shaft, balcony or a use such as parking")
            .map_err(|e| e.hint(form))?,
    };
    let below = !all && c.eat_word("below");
    if below {
        c.word("ground").map_err(|e| e.hint(form))?;
    }
    let apart = !all && c.eat_word("apart");
    if all {
        c.word("max").map_err(|e| e.hint(form))?;
    }
    let most = if all || c.eat_word("max") {
        let v = between(c, "max", 0.0, 1e6).map_err(|e| e.hint(form))?;
        if !all && c.eat_word("m2") {
            Some(Most::Area(v))
        } else {
            let whole = match all {
                true => format!("`max {v} percent`"),
                false => format!("`max {v} percent of home`, or `max {v} m2` for each"),
            };
            c.word("percent").map_err(|e| e.hint(whole.clone()))?;
            if !all {
                c.word("of").map_err(|e| e.hint(whole.clone()))?;
                c.word("home").map_err(|e| e.hint(whole))?;
            }
            Some(Most::Share(v))
        }
    } else {
        None
    };
    Ok(StmtKind::Ratio {
        uses,
        below,
        apart,
        most,
    })
}

/// `rule beam span/depth max 14 [min 5] [for B50, B60]`
fn rule(c: &mut Cursor) -> R<StmtKind> {
    let form = "rule beam span/depth max 14, rule slab span/thickness max 30, \
                rule column stress max 10 [min 1] [for C40], rule ramp slope max 15, \
                rule room light min 100 for living, rule light watts max 500";
    let (w, span) = c
        .ident("beam, slab, column, stair, ramp, door, railing, lift, parking, piece, room, light, wet, circuit, compartment, exit, ratio, cars, trees or heat")
        .map_err(|e| e.hint(form))?;
    if w == "room" {
        let form = "rule room height min 2500 [for corridor]; also area, width, passage, headroom; temperature min 22 (degrees), air min 0.5 (volumes per hour), window min 0.09 (m2 to the open air), extract min 40 (m3 per hour), light min 100 (lux of its lamps; of its darkest place by the mean: light even 0.4; of how much they dazzle: light glare max 20; what they take: rule light watts max 500), daylight min 2 (percent of the light outside that half of the room has), sun min 2 (hours, on 03-21 or a day one writes); rule room way max 30000 [for office]; rule room step max 20 [for office] (each is reached on wheels); rule room turn min 1500 [for hall | for one wc] (the circle one turns in); rule room shaft max 6000 [for drain]";
        for measure in rule_measures(Kind::Space) {
            // `even` is said of the light: `rule room light even 0.5`
            // so is `glare`: `rule room light glare max 20`
            if ["even", "glare"].contains(measure)
                || !(c.eat_word(measure) || (*measure == "light" && c.eat_word("lux")))
            {
                continue;
            }
            let even = *measure == "light" && c.eat_word("even");
            let glare = !even && *measure == "light" && c.eat_word("glare");
            let measure = match (even, glare) {
                (true, _) => "even",
                (_, true) => "glare",
                _ => *measure,
            };
            let bound = if ["way", "glare", "step"].contains(&measure) {
                "max"
            } else {
                "min"
            };
            let v = match even {
                true => {
                    c.eat_word("min");
                    between(c, "even", 0.0, 1.0)
                }
                false => {
                    c.word(bound).map_err(|e| e.hint(form))?;
                    between(c, bound, 0.0, 1_000_000.0)
                }
            };
            let v = v.map_err(|e| e.hint(form))?;
            let on = match measure == "sun" && c.eat_word("on") {
                true => Some(day_of(c, "month-day, e.g. rule room sun min 2 on 03-21")?),
                false => None,
            };
            let (mut one, mut types) = (false, Vec::new());
            if c.eat_word("for") {
                one = c.eat_word("one");
                types = c.uses("a use such as living")?;
            }
            return Ok(StmtKind::Rule {
                kind: Kind::Space,
                measure,
                max: (bound == "max").then_some(v),
                min: (bound == "min").then_some(v),
                types,
                one,
                on,
                when: When::default(),
            });
        }
        if c.eat_word("sound") {
            return calm(c);
        }
        if c.eat_word("steps") {
            return steps(c);
        }
        let height = c.eat_word("height");
        if height || c.eat_word("passage") {
            c.word("min").map_err(|e| e.hint(form))?;
            let min = between(c, "min", 1.0, 100_000.0).map_err(|e| e.hint(form))?;
            let uses = match c.eat_word("for") {
                true => c.uses("a use such as corridor")?,
                false => Vec::new(),
            };
            return Ok(match height {
                true => StmtKind::RoomHeight { min, uses },
                false => StmtKind::RoomPassage { min, uses },
            });
        }
        c.word("shaft").map_err(|e| e.hint(form))?;
        c.word("max").map_err(|e| e.hint(form))?;
        let max = between(c, "max", 0.0, 1_000_000.0).map_err(|e| e.hint(form))?;
        let media = match c.eat_word("for") {
            true => c.names("a medium such as drain")?,
            false => Vec::new(),
        };
        return Ok(StmtKind::RoomShaft { max, media });
    }
    if ["light", "lights", "lamp", "lamps"].contains(&w.as_str()) {
        let form = "rule light watts max 500 [for office]: all lamps together; rule light watts max 5 per m2 [for office]: in each room; how bright: rule room light min 100 for living";
        c.word("watts").map_err(|e| e.hint(form))?;
        c.word("max").map_err(|e| e.hint(form))?;
        let max = between(c, "max", 0.0, 1_000_000.0).map_err(|e| e.hint(form))?;
        let each = c.eat_word("per");
        if each {
            c.word("m2").map_err(|e| e.hint(form))?;
        }
        let types = match c.eat_word("for") {
            true => c.uses("a use such as living")?,
            false => Vec::new(),
        };
        return Ok(StmtKind::Rule {
            kind: Kind::Lamp,
            measure: if each { "watts/m2" } else { "watts" },
            max: Some(max),
            min: None,
            types,
            one: false,
            on: None,
            when: When::default(),
        });
    }
    if let Some(kind) = Kind::parse(&w).filter(|k| crate::model::FIRE_KINDS.contains(k))
        && c.eat_word("fire")
    {
        return fire(c, kind);
    }
    if let Some(kind) = Kind::parse(&w).filter(|k| crate::model::SOUND_KINDS.contains(k))
        && c.eat_word("sound")
    {
        return quiet(c, kind);
    }
    if w == "exit" {
        return exit(c);
    }
    if w == "compartment" {
        return compartment(c);
    }
    if w == "heat" {
        return heat(c).map_err(|e| {
            e.hint("rule heat wall max 0.4 [for EW] [in climate 2 to 3], in W/m2K; also roof, floor, window, door")
        });
    }
    if w == "circuit" {
        let form = "rule circuit lights max 9 [for bath], rule circuit sockets max 7, rule circuit cable max 16000; in a home: rule circuit lights min 2, rule circuit count min 4 [from 50 m2]";
        let known = ["lights", "sockets", "count", "cable"];
        let Some(of) = known.into_iter().find(|w| c.eat_word(w)) else {
            return Err(c
                .expected("`lights`, `sockets`, `cable` or `count`")
                .hint(form));
        };
        if ["lights", "count"].contains(&of) && c.eat_word("min") {
            let min = f64::from(whole(c, "min", 1, 100).map_err(|e| e.hint(form))?);
            let from = match c.eat_word("from") {
                true => {
                    let from = between(c, "from", 0.0, 10_000.0).map_err(|e| e.hint(form))?;
                    c.word("m2").map_err(|e| e.hint(form))?;
                    from
                }
                false => 0.0,
            };
            return Ok(StmtKind::Circuits {
                of,
                min,
                from,
                uses: Vec::new(),
            });
        }
        if of == "count" {
            return Err(c.expected("`min`").hint(form));
        }
        c.word("max").map_err(|e| e.hint(form))?;
        if of == "cable" {
            let max = between(c, "max", 1000.0, 500_000.0).map_err(|e| e.hint(form))?;
            let uses = Vec::new();
            return Ok(StmtKind::Circuit { of, max, uses });
        }
        let max = f64::from(whole(c, "max", 1, 100).map_err(|e| e.hint(form))?);
        let uses = match c.eat_word("for") {
            true => c.uses("a use such as kitchen")?,
            false => Vec::new(),
        };
        return Ok(StmtKind::Circuit { of, max, uses });
    }
    if w == "quiet" {
        let form = "rule quiet bedroom, study from lift, riser, plant, wet (wet: baths and kitchens of other homes); or rule quiet none";
        if c.eat_word("none") {
            let (uses, from) = (Vec::new(), Vec::new());
            return Ok(StmtKind::Quiet { uses, from });
        }
        let uses = c.uses("a use such as bedroom").map_err(|e| e.hint(form))?;
        c.word("from").map_err(|e| e.hint(form))?;
        let from = c.uses("`lift`, `riser`, `wet` or a use");
        let from = from.map_err(|e| e.hint(form))?;
        return Ok(StmtKind::Quiet { uses, from });
    }
    if w == "ratio" {
        return ratio(c);
    }
    if ["cars", "trees"].contains(&w.as_str()) {
        return quota(c, w == "cars");
    }
    if w == "wet" {
        let form = "rule wet over not bedroom, living";
        c.word("over").map_err(|e| e.hint(form))?;
        c.word("not").map_err(|e| e.hint(form))?;
        let uses = c.uses("a use such as bedroom");
        return Ok(StmtKind::WetOver {
            uses: uses.map_err(|e| e.hint(form))?,
        });
    }
    let kind = match Kind::parse(&w) {
        Some(
            k @ (Kind::Beam
            | Kind::Slab
            | Kind::Column
            | Kind::Wall
            | Kind::Ramp
            | Kind::Parking
            | Kind::Piece
            | Kind::Stair
            | Kind::Door
            | Kind::Railing
            | Kind::Lift
            | Kind::Duct
            | Kind::Pipe
            | Kind::Footing
            | Kind::Drain),
        ) => k,
        _ => return Err(err(span, "E0033", format!("no rule for \"{w}\"")).hint(form)),
    };
    let form = match kind {
        Kind::Beam => "rule beam span/depth max 14 [min 5] [for B50], rule beam bending max 2.4",
        Kind::Wall => {
            "rule wall stress max 1.5 [for W20] (N/mm2), rule wall height/thickness max 27; also fire, sound, heat: bimowl forms fire"
        }
        Kind::Ramp => {
            "rule ramp slope max 15, rule ramp headroom min 2100, rule ramp width min 2750, rule ramp break max 17; for one walked or wheeled up: rule ramp slope max 6 for people, also rise max 500 (between landings), landing min 1500, width min 1200"
        }
        Kind::Parking => {
            "rule parking aisle min 5000, rule parking width min 2400, rule parking depth min 4900; for a chair: rule parking count min 2 for chairs, also width min 3300, lift max 30000 (mm of way to it)"
        }
        Kind::Stair => {
            "rule stair width min 1200 [for home] (one inside a home), rule stair riser max 180, rule stair tread min 270, \
             rule stair step min 600 max 640 (two risers and a tread), rule stair landing min 1200, rule stair headroom min 2000"
        }
        Kind::Door => {
            "rule door width min 900 [for D90], rule door height min 2100, rule door beside min 500 (free beside the handle, where the leaf opens to)"
        }
        Kind::Railing => "rule railing height min 1100 [for R11]",
        Kind::Footing => {
            "rule footing pressure max 250 [for P25] (kN/m2 on the soil), rule footing slope max 58 (per cent, from the edge of a deeper one up to a higher one)"
        }
        Kind::Duct | Kind::Pipe => "rule duct speed max 6 [for SUP] (m/s), rule pipe speed max 1.5",
        Kind::Piece => {
            "rule piece front min 900 [for kitchen], rule piece litres min 100 for tank (cold water kept for each person; for boiler: hot)"
        }
        Kind::Drain => "rule drain rain max 0.041 (the heaviest rain, in litres a second on a m2)",
        Kind::Lift => {
            "rule lift width min 1200 (narrow side of the car), rule lift area min 1.8, rule lift door min 900 [for P13 | for half | for one] [from 4 storeys]; also count, landing, interval (s), peak (%); rule lift turn min 1500 (a circle before its doors)"
        }
        _ => form,
    };
    let known = rule_measures(kind);
    let first = |m: &&&str| c.is_word(m.split('/').next().unwrap_or(m));
    let measure = *known.iter().find(first).unwrap_or(&known[0]);
    for (i, part) in measure.split('/').enumerate() {
        if (i > 0 && !c.eat(&Tok::Slash)) || !c.eat_word(part) {
            let what = format!("`{}`", known.join("` or `"));
            return Err(c.expected(&what).hint(form));
        }
    }
    // heights are in mm
    let most = match measure {
        "headroom" | "aisle" | "front" | "width" | "depth" | "door" | "height" | "riser"
        | "tread" | "step" | "landing" | "rise" | "turn" | "beside" => 10_000.0,
        // of a way
        "lift" => 200_000.0,
        _ => 1000.0,
    };
    let (mut max, mut min, mut types, mut when) = (None, None, Vec::new(), When::default());
    while c.peek().is_some() && !c.is_word("by") {
        if max.is_none() && c.eat_word("max") {
            max = Some(between(c, "max", 0.0, most)?);
        } else if min.is_none() && c.eat_word("min") {
            min = Some(between(c, "min", 0.0, most)?);
        } else if types.is_empty()
            && !matches!(kind, Kind::Ramp | Kind::Parking | Kind::Stair)
            && c.eat_word("for")
        {
            types.push(c.name("a type name")?);
            while c.eat(&Tok::Comma) {
                types.push(c.name("a type name")?);
            }
        } else if types.is_empty() && kind == Kind::Stair && c.eat_word("for") {
            // a stair inside a home, not one that homes share
            let home = c.name("home")?;
            if home.text != "home" {
                let msg = "a rule for stairs is for all, or `for home`: those inside a home";
                return Err(err(home.span, "E0011", msg).hint(form));
            }
            types.push(home);
        } else if types.is_empty() && kind == Kind::Ramp && c.eat_word("for") {
            let people = c.name("people")?;
            if people.text != crate::model::PEOPLE {
                let msg = "a rule for ramps is for all, or `for people`: those one walks up";
                return Err(err(people.span, "E0011", msg).hint(form));
            }
            types.push(people);
        } else if types.is_empty() && kind == Kind::Parking && c.eat_word("for") {
            let chairs = c.name("chairs")?;
            if chairs.text != crate::model::CHAIRS {
                let msg = "a rule for parking is for all bays, or `for chairs`: those with room beside the car";
                return Err(err(chairs.span, "E0011", msg).hint(form));
            }
            types.push(chairs);
        } else if matches!(kind, Kind::Lift | Kind::Stair)
            && when.storeys.is_none()
            && c.eat_word("from")
        {
            when.storeys = Some(between(c, "storeys", 1.0, 1000.0)?.floor() as usize);
            c.word("storeys").map_err(|e| e.hint(form))?;
        } else if kind == Kind::Stair && !when.no_lift && c.eat_word("without") {
            c.word("lift").map_err(|e| e.hint(form))?;
            when.no_lift = true;
        } else {
            return Err(c.expected("`max`, `min` or `for`, once each").hint(form));
        }
    }
    if kind == Kind::Parking && types.is_empty() && matches!(measure, "count" | "lift") {
        let msg = "how many bays and how far from a lift is asked `for chairs`";
        return Err(err(c.eol, "E0033", msg).hint(form));
    }
    if max.is_none() && min.is_none() || max.zip(min).is_some_and(|(a, b)| a <= b) {
        let msg = "a rule needs `max` or `min`, and max above min";
        return Err(err(c.eol, "E0033", msg).hint(form));
    }
    Ok(StmtKind::Rule {
        kind,
        measure,
        max,
        min,
        types,
        one: false,
        on: None,
        when,
    })
}

/// `EI 60`, `REI 90`: what it does, then minutes.
fn fire_class(c: &mut Cursor) -> R<crate::model::Fire> {
    use crate::model::{Fire, MINUTES};
    let hint =
        "letters and minutes of a test: REI 90 (carries, closed, cool behind), EI 60, E 30, R 120";
    let (w, span) = c.ident("REI, EI, E or R").map_err(|e| e.hint(hint))?;
    let end = w.find(|x: char| x.is_ascii_digit()).unwrap_or(w.len());
    let Some([r, e, i]) = Fire::letters(&w[..end]) else {
        return Err(err(span, "E0011", format!("unknown class of fire \"{w}\"")).hint(hint));
    };
    let minutes = match &w[end..] {
        "" => c.number("minutes such as 60").map_err(|e| e.hint(hint))?,
        n => n.parse().unwrap_or(0.0),
    };
    let Some(minutes) = MINUTES.into_iter().find(|m| f64::from(*m) == minutes) else {
        let all: Vec<String> = MINUTES.iter().map(u32::to_string).collect();
        return Err(err(
            span,
            "E0011",
            format!("no class of fire has {minutes} minutes"),
        )
        .hint(format!("minutes: {}", all.join(", "))));
    };
    Ok(Fire {
        r,
        e,
        i,
        minutes,
        by: None,
    })
}

/// `rule wall fire min EI 60 [for W20] [between home and others] [from 5 storeys]`, after `fire`
fn fire(c: &mut Cursor, kind: Kind) -> R<StmtKind> {
    let form = "rule wall fire min EI 60 between home, lobby and others; rule door fire min EI 30 between home and corridor; rule column fire min R 90 [for C40] [from 5 storeys, from 21500 high]";
    c.word("min").map_err(|e| e.hint(form))?;
    let least = crate::model::Asked::Fire(fire_class(c)?);
    asks(c, kind, least, form)
}

/// `Rw 52 C -2 Ctr -6 [Lnw 75 [dLw 22]]`: what a test of the part alone found, in dB.
fn sound(c: &mut Cursor, kind: Kind) -> R<crate::model::Sound> {
    use crate::model::Sound;
    let hint = match kind {
        Kind::Slab => {
            "dB of a test: sound Rw 55 C -1 Ctr -5 Lnw 76 dLw 22 by \"…\" (Lnw: steps on the bare floor, heard below; dLw: what its layers take away)"
        }
        _ => {
            "dB of a test: sound Rw 52 C -2 Ctr -6 by \"…\" (what C and Ctr add to Rw, if it says so)"
        }
    };
    let mut out = Sound::none();
    let mut said: Vec<&str> = Vec::new();
    for (word, lo, hi) in Sound::WORDS {
        if ["Lnw", "dLw"].contains(&word) && kind != Kind::Slab {
            continue;
        }
        if word == "Rw" {
            c.word(word).map_err(|e| e.hint(hint))?;
        } else if !c.eat_word(word) {
            continue;
        }
        let span = c.span();
        let v = c.number("whole dB").map_err(|e| e.hint(hint))?;
        if v.fract() != 0.0 || !(f64::from(lo)..=f64::from(hi)).contains(&v) {
            let msg = format!("{word} {v}: whole dB from {lo} to {hi}");
            return Err(err(span, "E0011", msg).hint(hint));
        }
        out.set(word, v as i32);
        said.push(word);
    }
    let known = Sound::WORDS.iter().map(|k| k.0);
    if let Some(w) = known.into_iter().find(|w| c.is_word(w)) {
        let msg = match said.contains(&w) {
            false if ["Lnw", "dLw"].contains(&w) => format!("{w} is of slabs, not of a {kind}"),
            _ => format!("`{w}` has its place: Rw, C, Ctr, Lnw, dLw, once each"),
        };
        return Err(err(c.span(), "E0011", msg).hint(hint));
    }
    Ok(out)
}

/// `rule wall sound min Rw 52 with C [for W20] [between home and others]`, after `sound`
fn quiet(c: &mut Cursor, kind: Kind) -> R<StmtKind> {
    let form = "rule wall sound min Rw 52 with C between home and others; rule door sound min Rw 32 between home and corridor (dB of the part alone, as its test says; `with C`, `with Ctr` or neither)";
    c.word("min").map_err(|e| e.hint(form))?;
    c.word("Rw").map_err(|e| e.hint(form))?;
    let rw = whole(c, "Rw", 5, 90).map_err(|e| e.hint(form))? as i32;
    let mut with = None;
    if c.eat_word("with") {
        with = ["C", "Ctr"].into_iter().find(|w| c.eat_word(w));
        if with.is_none() {
            return Err(c.expected("`C` or `Ctr`").hint(form));
        }
    }
    let least = crate::model::Asked::Sound(crate::model::Quiet { rw, with });
    asks(c, kind, least, form)
}

/// `rule room sound min DnT 52 with C door 38 between home and others`, after `sound`
fn calm(c: &mut Cursor) -> R<StmtKind> {
    let form = "rule room sound min DnT 52 with C door 38 between home and others (from room to room, in the building; `door`: where one is between them); of a part alone: rule wall sound min Rw 55";
    c.word("min").map_err(|e| e.hint(form))?;
    c.word("DnT").map_err(|e| e.hint(form))?;
    let least = whole(c, "DnT", 5, 90).map_err(|e| e.hint(form))? as i32;
    let mut with = None;
    if c.eat_word("with") {
        with = ["C", "Ctr"].into_iter().find(|w| c.eat_word(w));
        if with.is_none() {
            return Err(c.expected("`C` or `Ctr`").hint(form));
        }
    }
    let mut door = None;
    if c.eat_word("door") {
        door = Some(whole(c, "door", 5, 90).map_err(|e| e.hint(form))? as i32);
    }
    let least = crate::model::Asked::Room(crate::model::Calm::Air { least, with, door });
    let at = c.span();
    let line = asks(c, Kind::Space, least, form)?;
    if let StmtKind::Part {
        between: Some([a, b]),
        ..
    } = &line
        && let Some(n) = a.iter().chain(b).find(|n| n.text == "outside")
    {
        let msg = "this is from room to room, not from outside";
        return Err(err(n.span, "E0011", msg).hint(form));
    }
    if let StmtKind::Part { types, .. } = &line
        && !types.is_empty()
    {
        return Err(err(at, "E0011", "a room has no type: `between` says which").hint(form));
    }
    Ok(line)
}

/// `rule room steps max 54 of home over home`, after `steps`
fn steps(c: &mut Cursor) -> R<StmtKind> {
    let form = "rule room steps max 54 of home over home, rule room steps max 48 of shop, plant over home (LnT, in the room below)";
    c.word("max").map_err(|e| e.hint(form))?;
    let most = whole(c, "max", 20, 100).map_err(|e| e.hint(form))? as i32;
    let mut between = None;
    if c.eat_word("of") {
        let what = "a use of rooms, `home` or `others`";
        let above = c.uses(what).map_err(|e| e.hint(form))?;
        c.word("over").map_err(|e| e.hint(form))?;
        between = Some([above, c.uses(what).map_err(|e| e.hint(form))?]);
    }
    let when = match c.eat_word("from") {
        true => tall(c, form)?,
        false => When::default(),
    };
    Ok(StmtKind::Part {
        kind: Kind::Space,
        least: crate::model::Asked::Room(crate::model::Calm::Steps { most }),
        types: Vec::new(),
        between,
        when,
    })
}

/// `[for W20] [between home and others] [from 5 storeys]`, after what a rule asks of a part
fn asks(c: &mut Cursor, kind: Kind, least: crate::model::Asked, form: &str) -> R<StmtKind> {
    let (mut types, mut between, mut when) = (Vec::new(), None, When::default());
    while c.peek().is_some() && !c.is_word("by") {
        if types.is_empty() && c.eat_word("for") {
            types = c.names("a type name")?;
        } else if between.is_none() && c.eat_word("between") {
            if matches!(kind, Kind::Column | Kind::Beam) {
                let msg = format!("a {kind} lies between no two rooms");
                return Err(err(c.span(), "E0011", msg).hint(form));
            }
            let what = "a use of rooms, `home`, `others` or `outside`";
            let one = |c: &mut Cursor| -> R<Name> {
                let mut n = c.name(what).map_err(|e| e.hint(form))?;
                if !["home", "others", "outside"].contains(&n.text.as_str()) {
                    n.text = crate::model::usual("room", &n.text).to_string();
                }
                Ok(n)
            };
            let side = |c: &mut Cursor| -> R<Vec<Name>> {
                let mut all = vec![one(c)?];
                while c.eat(&Tok::Comma) {
                    all.push(one(c)?);
                }
                Ok(all)
            };
            let a = side(c)?;
            c.word("and").map_err(|e| e.hint(form))?;
            let b = side(c)?;
            between = Some([a, b]);
        } else if when.storeys.is_none() && when.high.is_none() && c.eat_word("from") {
            when = tall(c, form)?;
        } else {
            return Err(c
                .expected("`for`, `between` or `from`, once each")
                .hint(form));
        }
    }
    Ok(StmtKind::Part {
        kind,
        least,
        types,
        between,
        when,
    })
}

/// `rule exit stair max 60 [for office]`, `rule exit count min 2 [from 50 people]`, after `exit`
fn exit(c: &mut Cursor) -> R<StmtKind> {
    let form = "rule exit stair max 60 [for office] and rule exit door max 100 (persons for each 500 mm of width); rule exit count min 2 from 50 people; rule exit apart min 0.5 (of the diagonal); rule exit dead max 15000 (mm of corridor with one way only); rule exit swing max 50 (persons a door may open against); rule exit protected min 1 [from 5 storeys]";
    let known = [
        "stair",
        "door",
        "count",
        "apart",
        "dead",
        "swing",
        "protected",
    ];
    let Some(of) = known.into_iter().find(|w| c.eat_word(w)) else {
        return Err(c
            .expected("stair, door, count, apart, dead, swing or protected")
            .hint(form));
    };
    let value = match of {
        "count" | "protected" => {
            c.word("min").map_err(|e| e.hint(form))?;
            f64::from(whole(c, "min", 1, 20).map_err(|e| e.hint(form))?)
        }
        "apart" => {
            c.word("min").map_err(|e| e.hint(form))?;
            between(c, "min", 0.05, 1.0).map_err(|e| e.hint(form))?
        }
        "dead" => {
            c.word("max").map_err(|e| e.hint(form))?;
            between(c, "max", 1000.0, 200_000.0).map_err(|e| e.hint(form))?
        }
        _ => {
            c.word("max").map_err(|e| e.hint(form))?;
            between(c, "max", 1.0, 1000.0).map_err(|e| e.hint(form))?
        }
    };
    let (mut from, mut uses, mut when) = (0.0, Vec::new(), When::default());
    while c.peek().is_some() && !c.is_word("by") {
        let once = when == When::default();
        if from == 0.0 && once && c.eat_word("from") {
            if c.peek_at(1) == Some(&Tok::Ident("people".into())) {
                from = f64::from(whole(c, "from", 1, 100_000).map_err(|e| e.hint(form))?);
                c.word("people")?;
            } else {
                when = tall(c, form)?;
            }
        } else if uses.is_empty() && c.eat_word("for") {
            uses = c.uses("a use such as office")?;
        } else {
            return Err(c.expected("`from` or `for`, once each").hint(form));
        }
    }
    Ok(StmtKind::Exit {
        of,
        value,
        from,
        uses,
        when,
    })
}

/// `5 storeys` or `21500 high`, after `from`: from so many on
fn tall(c: &mut Cursor, form: &str) -> R<When> {
    let n = whole(c, "from", 1, 1_000_000).map_err(|e| e.hint(form))?;
    let mut when = When::default();
    if c.eat_word("high") {
        when.high = Some(n);
    } else if c.eat_word("storeys") {
        when.storeys = Some(n as usize);
    } else {
        return Err(c.expected("`storeys` or `high`").hint(form));
    }
    Ok(when)
}

/// `rule compartment area max 2000 [for office] [from 5 storeys]`, after `compartment`
fn compartment(c: &mut Cursor) -> R<StmtKind> {
    let form = "rule compartment area max 2000 [for office] [from 5 storeys] (m2), rule compartment levels max 3, rule compartment fire min EI 60";
    let known = ["area", "levels", "fire"];
    let Some(of) = known.into_iter().find(|w| c.eat_word(w)) else {
        return Err(c.expected("`area`, `levels` or `fire`").hint(form));
    };
    let (mut max, mut least) = (0.0, None);
    if of == "fire" {
        c.word("min").map_err(|e| e.hint(form))?;
        least = Some(fire_class(c)?);
    } else {
        c.word("max").map_err(|e| e.hint(form))?;
        max = between(c, "max", 1.0, 1e6).map_err(|e| e.hint(form))?;
    }
    let mut uses = Vec::new();
    if of != "fire" && c.eat_word("for") {
        uses = c.uses("a use such as office")?;
    }
    let when = match c.eat_word("from") {
        true => tall(c, form)?,
        false => When::default(),
    };
    Ok(StmtKind::Compartment {
        of,
        max,
        least,
        uses,
        when,
    })
}

/// `rule heat wall max 0.4 [for EW] [in climate 2 to 3]`, after `heat`
fn heat(c: &mut Cursor) -> R<StmtKind> {
    let parts = crate::model::HEAT_PARTS;
    let Some(part) = parts.iter().find(|p| c.eat_word(p.0)) else {
        return Err(c.expected("wall, roof, floor, window or door"));
    };
    c.word("max")?;
    let max = between(c, "max", 0.05, 10.0)?;
    let types = match c.eat_word("for") {
        true => c.names("a type name")?,
        false => Vec::new(),
    };
    let mut when = When::default();
    if c.eat_word("in") {
        c.word("climate")?;
        let a = between(c, "climate", 1.0, 9.0)? as u8;
        let b = match c.eat_word("to") {
            true => between(c, "climate", 1.0, 9.0)? as u8,
            false => a,
        };
        when.climate = Some((a, b));
    }
    Ok(StmtKind::Heat {
        part: part.0,
        max,
        types,
        when,
    })
}

/// `load office live 3.0 dead 1.5 [on L01..L05]`, in kN/m²
fn load(c: &mut Cursor) -> R<StmtKind> {
    let form = "load office live 3.0 dead 1.5 on L01..L05 (kN/m2; `load *` for the rest)";
    let usage = match c.eat(&Tok::Star) {
        true => None,
        false => Some(
            c.usage("a use such as office, or *")
                .map_err(|e| e.hint(form))?,
        ),
    };
    let (mut live, mut dead, mut levels) = (None, None, None);
    while c.peek().is_some() {
        if live.is_none() && c.eat_word("live") {
            live = Some(between(c, "live", 0.0, 100.0)?);
        } else if dead.is_none() && c.eat_word("dead") {
            dead = Some(between(c, "dead", 0.0, 100.0)?);
        } else if levels.is_none() && c.eat_word("on") {
            levels = Some(c.name_items("a level or level range")?);
        } else {
            return Err(c.expected("`live`, `dead` or `on`, once each").hint(form));
        }
    }
    if live.is_none() && dead.is_none() {
        return Err(err(c.eol, "E0031", "a load needs `live` or `dead`").hint(form));
    }
    Ok(StmtKind::Load {
        usage,
        live: live.unwrap_or(0.0),
        dead: dead.unwrap_or(0.0),
        levels,
    })
}

fn compass(c: &mut Cursor) -> R<Compass> {
    let (w, span) = c.ident("a direction")?;
    Compass::parse(&w).ok_or_else(|| {
        err(span, "E0032", format!("\"{w}\" is not a direction"))
            .hint(format!("directions: {}", Compass::NAMES.join(", ")))
    })
}

/// A whole number in `lo..=hi`.
fn whole(c: &mut Cursor, what: &str, lo: u32, hi: u32) -> R<u32> {
    let span = c.peek().map_or(c.eol, |t| t.span);
    let v = c.number(what)?;
    if v.fract() == 0.0 && (f64::from(lo)..=f64::from(hi)).contains(&v) {
        Ok(v as u32)
    } else {
        Err(err(
            span,
            "E0032",
            format!("{what} {v}: it goes from {lo} to {hi}"),
        ))
    }
}

/// `06-21 17:00`; the lexer reads the day as a negative number.
/// `03-21`: month and day.
fn day_of(c: &mut Cursor, shape: &str) -> R<(u32, u32)> {
    let month = whole(c, "month", 1, 12).map_err(|e| e.hint(shape))?;
    let span = c.peek().map_or(c.eol, |t| t.span);
    let day = match c.peek_at(0) {
        Some(Tok::Num(v, _)) if (-31.0..=-1.0).contains(v) && v.fract() == 0.0 => -*v as u32,
        _ => return Err(err(span, "E0032", "expected a day after the month").hint(shape)),
    };
    c.pos += 1;
    Ok((month, day))
}

fn sun_time(c: &mut Cursor) -> R<SunTime> {
    let shape = "month-day hour:minute, e.g. sun 06-21 17:00";
    let (month, day) = day_of(c, shape)?;
    let hour = whole(c, "hour", 0, 23).map_err(|e| e.hint(shape))?;
    c.tok(&Tok::Colon).map_err(|e| e.hint(shape))?;
    let minute = whole(c, "minute", 0, 59).map_err(|e| e.hint(shape))?;
    Ok(SunTime {
        month,
        day,
        hour,
        minute,
    })
}

/// ```text
/// shot street from sw [distance 40000]
/// shot living in L03/space/flat-1.living look s
/// shot hall at C/2 level L00 look ne
///   … [eye 1700] [lens 28] [sun 06-21 17:00] [size 1920x1080]
/// ```
fn shot(c: &mut Cursor) -> R<StmtKind> {
    let name = c.name("a shot name")?;
    let shape =
        "shot <name> from sw, or in L03/space/flat-1.living look s, or at C/2 level L00 look e";
    let (mut eye, mut focal) = (1500.0, Some(18.0));
    let mut stand = if c.eat_word("from") {
        (eye, focal) = (1700.0, Some(28.0));
        StandPat::Around {
            from: compass(c)?,
            distance: None,
        }
    } else if c.eat_word("in") {
        let mut space = c.name("the id of a space")?;
        for _ in 0..2 {
            c.tok(&Tok::Slash)
                .map_err(|e| e.hint("e.g. L03/space/flat-1.living"))?;
            let part = c.name("the id of a space")?;
            space.text = format!("{}/{}", space.text, part.text);
        }
        // as one sees a room who sits in it
        (eye, focal) = (1200.0, None);
        if c.eat_word("from") {
            StandPat::Door {
                space,
                door: c.name("a door of the room")?,
            }
        } else {
            c.word("look")
                .map_err(|e| e.hint("or `from <door>`, e.g. from living-kitchen"))?;
            StandPat::Room {
                space,
                look: compass(c)?,
            }
        }
    } else if c.eat_word("at") {
        let at = c.anchor(false)?;
        c.word("level")?;
        let level = c.name("a level")?;
        c.word("look")?;
        StandPat::Grid {
            at,
            level,
            look: compass(c)?,
        }
    } else {
        return Err(c.expected("`from`, `in` or `at`").hint(shape));
    };
    let mut lens = Lens {
        eye,
        focal,
        sun: None,
        mood: Mood::Day,
        size: (1920, 1080),
    };
    while c.peek().is_some() {
        if c.is_word("distance")
            && let StandPat::Around { distance, .. } = &mut stand
        {
            c.pos += 1;
            *distance = Some(between(c, "distance", 100.0, f64::MAX)?);
        } else if c.eat_word("eye") {
            lens.eye = between(c, "eye", 1.0, f64::MAX)?;
        } else if c.eat_word("lens") {
            lens.focal = Some(between(c, "lens", 8.0, 300.0)?);
        } else if c.eat_word("sun") {
            lens.sun = Some(sun_time(c)?);
        } else if c.eat_word("mood") {
            let (w, span) = c.ident("a mood")?;
            lens.mood = Mood::parse(&w).ok_or_else(|| {
                let all = Mood::ALL.map(Mood::as_str).join(", ");
                err(span, "E0032", format!("unknown mood `{w}`")).hint(format!("moods: {all}"))
            })?;
        } else if c.eat_word("size") {
            let span = c.peek().map_or(c.eol, |t| t.span);
            let (w, h) = c.size()?;
            let fine = |v: f64| v.fract() == 0.0 && (16.0..=8192.0).contains(&v);
            if !fine(w) || !fine(h) {
                let msg = format!("size {w}x{h}: 16 to 8192 pixels each way");
                return Err(err(span, "E0032", msg));
            }
            lens.size = (w as u32, h as u32);
        } else {
            let all = match stand {
                StandPat::Around { .. } => "distance, eye, lens, sun, mood, size",
                _ => "eye, lens, sun, mood, size",
            };
            let e = c.expected("a clause of the shot");
            return Err(e.hint(format!("clauses: {all}")));
        }
    }
    Ok(StmtKind::Shot { name, stand, lens })
}

/// `path tour through street, hall, living seconds 20`
fn path(c: &mut Cursor) -> R<StmtKind> {
    let name = c.name("a path name")?;
    let shape = "e.g. path tour through street, hall seconds 20";
    c.word("through").map_err(|e| e.hint(shape))?;
    let mut shots = vec![c.name("a shot")?];
    while c.eat(&Tok::Comma) {
        shots.push(c.name("a shot")?);
    }
    c.word("seconds").map_err(|e| e.hint(shape))?;
    let seconds = between(c, "seconds", 1.0, 3600.0)?;
    Ok(StmtKind::Path {
        name,
        shots,
        seconds,
    })
}

fn region(c: &mut Cursor) -> R<StmtKind> {
    let name = c.name("a region name")?;
    if name.text.contains('.') {
        let msg = format!("\"{}\" cannot be a region name", name.text);
        let hint = "no `.` in it: core.sw is the south-west corner of core";
        return Err(err(name.span, "E0028", msg).hint(hint));
    }
    let base = if c.eat_word("of") {
        RegionBase::Of(c.name("a region name")?)
    } else if c.eat_word("within") {
        RegionBase::Within(Box::new(c.rectangle()?))
    } else {
        return Err(c
            .expected("`within` or `of`")
            .hint("region core within C/3 .. D/4 inset 400 / region lift of core west 3400"));
    };
    let mut without = Vec::new();
    if c.eat_word("without") {
        without.push(c.name("a region name")?);
        while c.eat(&Tok::Comma) {
            without.push(c.name("a region name")?);
        }
    }
    let mut strip: Vec<(Side, f64)> = Vec::new();
    while let Some(s) = Side::ALL.iter().find(|s| c.is_word(s.1)).map(|s| s.0) {
        let lies = |s: Side| matches!(s, Side::West | Side::East);
        if strip
            .iter()
            .any(|o| strip.len() > 1 || lies(o.0) == lies(s))
        {
            let msg = "a region lies along one side, or in the corner of two that meet";
            let hint = "region lift of core west 3400 / region riser of core east 500 south 500";
            return Err(err(c.span(), "E0011", msg).hint(hint));
        }
        c.pos += 1;
        strip.push((s, c.number("the depth of the strip")?));
    }
    let mut inset = (0.0, 0.0);
    if c.eat_word("inset") {
        let next = c.peek_at(1);
        let pair = matches!(next, Some(Tok::Times))
            || matches!(next, Some(Tok::Ident(t)) if t.strip_prefix('x').is_some_and(
                |r| r.is_empty() || r.parse::<f64>().is_ok()))
            || c.peek_at(0) == Some(&Tok::LParen) && !c.closes_line();
        inset = if pair {
            c.size()?
        } else {
            let v = c.number("an inset in mm")?;
            (v, v)
        };
    }
    if c.peek().is_some() {
        return Err(c
            .expected("west, east, south or north with a depth, `inset`, or the end of the line")
            .hint(
                "in this order: region <name> of <region> without <region> west 3400 inset 200",
            ));
    }
    Ok(StmtKind::Region {
        name,
        base,
        without,
        strip,
        inset,
    })
}

fn part(c: &mut Cursor) -> R<Option<Name>> {
    match c.eat_word("part") {
        true => Ok(Some(c.name("the name of a part of the building")?)),
        false => Ok(None),
    }
}

fn use_template(c: &mut Cursor) -> R<Option<Name>> {
    if c.eat_word("use") {
        let name = c.name("a template name")?;
        if c.peek_at(0) == Some(&Tok::Comma) {
            let msg = "a level takes one template";
            let hint = "what else stands there goes under `override <level>`, which adds to it";
            return Err(err(c.span(), "E0011", msg).hint(hint));
        }
        Ok(Some(name))
    } else {
        Ok(None)
    }
}

fn grid(c: &mut Cursor) -> R<StmtKind> {
    let (d, span) = c.ident("`x` or `y`")?;
    let dir = match d.as_str() {
        "x" => AxisDir::X,
        "y" => AxisDir::Y,
        _ => {
            return Err(
                err(span, "E0011", format!("expected `x` or `y`, found \"{d}\""))
                    .hint("grid x A..F every 7500 / grid y 1..4 every 6000"),
            );
        }
    };
    let mut axes = Vec::new();
    while !c.is_word("every") && !c.is_word("at") {
        if c.peek().is_none() {
            return Err(c
                .expected("`every` or `at`")
                .hint("grid x A..F every 7500, or grid x A B C at 0 7500 16000"));
        }
        axes.push(c.name_item("an axis name")?);
        c.eat(&Tok::Comma);
    }
    if axes.is_empty() {
        return Err(c.expected("axis names"));
    }
    let spacing = if c.eat_word("every") {
        let step = c.number("the axis spacing")?;
        let from = if c.eat_word("from") {
            c.number("the first position")?
        } else {
            0.0
        };
        Spacing::Every { step, from }
    } else {
        c.word("at")?;
        let mut v = vec![c.number("an axis position")?];
        while c.peek().is_some() && !c.is_word("turned") {
            c.eat(&Tok::Comma);
            v.push(c.number("an axis position")?);
        }
        Spacing::At(v)
    };
    // `turned 30 at D/1`: axes of a part at an angle
    let turned = if c.eat_word("turned") {
        let form = "grid x P..R every 6000 turned 30 at D/1";
        let degrees = between(c, "turned", -360.0, 360.0).map_err(|e| e.hint(form))?;
        c.word("at").map_err(|e| e.hint(form))?;
        Some((degrees, c.anchor(false)?))
    } else {
        None
    };
    Ok(StmtKind::Grid {
        dir,
        axes,
        spacing,
        turned,
    })
}

/// Allowed properties per type kind: (key, is-size, required group).
fn type_props(kind: Kind) -> &'static [(&'static str, bool)] {
    match kind {
        Kind::Wall => &[
            ("thickness", false),
            ("layers", false),
            ("material", false),
            ("look", false),
            ("mullion", false),
            ("every", false),
            ("spandrel", false),
            ("panels", false),
            ("fins", false),
            ("louvres", false),
            ("bears", false),
            ("density", false),
            ("outside", false),
            ("inside", false),
            ("u", false),
            ("g", false),
            ("fire", false),
            ("sound", false),
        ],
        Kind::Slab => &[
            ("thickness", false),
            ("layers", false),
            ("material", false),
            ("look", false),
            ("density", false),
            ("u", false),
            ("fire", false),
            ("sound", false),
        ],
        Kind::Column => &[
            ("section", true),
            ("diameter", false),
            ("material", false),
            ("density", false),
            ("look", false),
            ("fire", false),
        ],
        Kind::Beam => &[
            ("section", true),
            ("material", false),
            ("look", false),
            ("density", false),
            ("fire", false),
        ],
        Kind::Door => &[
            ("size", true),
            ("sill", false),
            ("frame", false),
            ("panes", true),
            ("infill", false),
            ("opens", false),
            ("material", false),
            ("look", false),
            ("u", false),
            ("g", false),
            ("fire", false),
            ("sound", false),
        ],
        Kind::Window => &[
            ("size", true),
            ("height", false),
            ("every", false),
            ("sill", false),
            ("frame", false),
            ("panes", true),
            ("opens", false),
            ("material", false),
            ("look", false),
            ("u", false),
            ("g", false),
            ("fire", false),
            ("sound", false),
        ],
        Kind::Railing => &[
            ("height", false),
            ("post", false),
            ("every", false),
            ("infill", false),
            ("material", false),
            ("look", false),
        ],
        Kind::Stair => &[
            ("material", false),
            ("thickness", false),
            ("steps", false),
            ("strings", false),
            ("density", false),
            ("look", false),
        ],
        Kind::Lift => &[
            ("size", true),
            ("height", false),
            ("door", false),
            ("persons", false),
            ("speed", false),
            ("look", false),
        ],
        Kind::Footing => &[
            ("size", true),
            ("width", false),
            ("thickness", false),
            ("material", false),
            ("density", false),
            ("look", false),
        ],
        Kind::Drain => &[
            ("diameter", false),
            ("gutter", true),
            ("material", false),
            ("look", false),
        ],
        Kind::Duct | Kind::Pipe | Kind::Tray => &[
            ("section", true),
            ("diameter", false),
            ("medium", false),
            ("sleeve", false),
            ("material", false),
            ("look", false),
        ],
        Kind::Piece => &[
            ("shape", false),
            ("size", true),
            ("height", false),
            ("look", false),
            ("maker", false),
            ("code", false),
            ("price", false),
            ("watts", false),
            ("cools", false),
            ("litres", false),
            ("air", false),
            ("recovers", false),
            ("model", false),
            ("licence", false),
            ("turn", false),
            ("scale", false),
        ],
        _ => &[],
    }
}

fn shapes() -> String {
    format!("shapes: {}", PIECES.map(|x| x.0).join(", "))
}

/// `type lamp SPOT lumens 600 watts 7`
fn lamp(c: &mut Cursor) -> R<StmtKind> {
    use crate::model::{COVE, LAMPS, LIGHT};
    let form = "type lamp SPOT lumens 600 watts 7 [shape ring size 600], or `file \"lamps/spot.ies\"` of its maker; `light` for all that name no type, `cove` for a metre of a lit border";
    let name = c.name("a name such as SPOT").map_err(|e| e.hint(form))?;
    let word = crate::model::usual("point", &name.text);
    let own = [COVE, LIGHT].contains(&name.text.as_str());
    if !own && crate::model::POINTS.contains(&word) {
        let msg = format!("\"{name}\" is a word for a point: {word}");
        return Err(err(name.span, "E0018", msg).hint(form));
    }
    let (mut lumens, mut watts, mut size, mut shape) = (None, None, None, None);
    let mut file = None;
    while c.peek().is_some() {
        let (key, span) = c.ident("lumens, watts or file").map_err(|e| e.hint(form))?;
        if key == "file" && file.is_none() {
            file = Some(string(c, "a file such as lamps/spot.ies").map_err(|e| e.hint(form))?);
            continue;
        }
        if key == "shape" && shape.is_none() {
            let (w, span) = c.ident("a shape such as ring").map_err(|e| e.hint(form))?;
            shape = LAMPS.into_iter().find(|x| x.0 == w);
            if shape.is_none() {
                let msg = format!("unknown shape of a lamp \"{w}\"");
                let known = LAMPS.map(|x| x.0).join(", ");
                return Err(err(span, "E0016", msg).hint(format!("shapes: {known}")));
            }
            continue;
        }
        let (at, most) = match key.as_str() {
            "size" => (&mut size, 3000.0),
            "lumens" => (&mut lumens, 1_000_000.0),
            "watts" => (&mut watts, 10_000.0),
            _ => {
                let msg = format!("unknown property \"{key}\" for type lamp");
                return Err(err(span, "E0016", msg).hint(form));
            }
        };
        if at.is_some() {
            return Err(err(span, "E0018", format!("`{key}` given twice")));
        }
        let least = if key == "size" { 30.0 } else { 0.1 };
        *at = Some(between(c, &key, least, most)?);
    }
    if file.is_none() && (lumens.is_none() || watts.is_none()) {
        let msg = format!("type lamp {name} needs `lumens` and `watts`, or a `file`");
        return Err(err(c.eol, "E0017", msg).hint(form));
    }
    let lamp = LampLine {
        file,
        lumens,
        watts,
        shape: shape.map(|s: (&str, f64)| s.0),
        size,
    };
    Ok(StmtKind::Lamp { name, lamp })
}

fn type_stmt(c: &mut Cursor) -> R<StmtKind> {
    let (k, span) = c.ident("a type kind")?;
    if k == "lamp" {
        return lamp(c);
    }
    let kind = match Kind::parse(&k) {
        Some(kd) if !type_props(kd).is_empty() => kd,
        _ => {
            return Err(
                err(span, "E0015", format!("unknown type kind \"{k}\"")).hint(
                    "type kinds: wall, slab, column, beam, door, window, railing, stair, duct, pipe, tray, piece, lamp, lift",
                ),
            );
        }
    };
    let name = c.name("a type name")?;
    let allowed = type_props(kind);
    let mut props: Vec<Prop> = Vec::new();
    while c.peek().is_some() {
        let (key, kspan) = c.ident("a property")?;
        let Some(&(key, is_size)) = allowed.iter().find(|(a, _)| *a == key) else {
            let keys: Vec<&str> = allowed.iter().map(|p| p.0).collect();
            return Err(err(
                kspan,
                "E0016",
                format!("unknown property \"{key}\" for type {kind}"),
            )
            .hint(format!("{kind} properties: {}", keys.join(", "))));
        };
        if props.iter().any(|p| p.key == key) {
            return Err(err(kspan, "E0018", format!("`{key}` given twice")));
        }
        let value = if is_size {
            let (w, h) = c.size()?;
            let whole = |v: f64| v.fract() == 0.0 && (1.0..=50.0).contains(&v);
            if key == "panes" && !(whole(w) && whole(h)) {
                return Err(err(kspan, "E0016", format!("panes {w}x{h}: count them"))
                    .hint("across x up, e.g. panes 2x1"));
            }
            PropValue::Size(w, h)
        } else if key == "infill" && kind == Kind::Door {
            let (w, wspan) = c.ident("glass or solid")?;
            if !["glass", "solid"].contains(&w.as_str()) {
                return Err(err(wspan, "E0016", format!("unknown infill \"{w}\""))
                    .hint("infill: glass, solid"));
            }
            PropValue::Word(w)
        } else if key == "infill" {
            let (w, wspan) = c.ident("bars, glass or open")?;
            if !Infill::ALL.iter().any(|i| i.1 == w) {
                return Err(err(wspan, "E0016", format!("unknown infill \"{w}\""))
                    .hint("infill: bars, glass, open"));
            }
            PropValue::Word(w)
        } else if ["look", "outside", "inside"].contains(&key) {
            PropValue::Word(c.name("a look or material name")?.text)
        } else if key == "material" || key == "strings" {
            PropValue::Word(c.ident("a material name")?.0)
        } else if key == "steps" {
            let (w, wspan) = c.ident("open or closed")?;
            if !["open", "closed"].contains(&w.as_str()) {
                return Err(err(wspan, "E0016", format!("unknown steps \"{w}\""))
                    .hint("steps: open, closed"));
            }
            PropValue::Word(w)
        } else if key == "shape" {
            let (w, wspan) = c.ident("a shape such as sofa")?;
            if PieceType::built_in(&w).is_none() {
                let msg = format!("unknown shape \"{w}\"");
                return Err(err(wspan, "E0016", msg).hint(shapes()));
            }
            PropValue::Word(w)
        } else if key == "opens" {
            let known: &[&str] = match kind {
                Kind::Window => &crate::model::WINDOW_OPENS,
                _ => &["turn", "slide"],
            };
            let (w, wspan) = c.name("a way to open").map(|n| (n.text, n.span))?;
            if !known.contains(&w.as_str()) {
                return Err(err(wspan, "E0016", format!("unknown way to open \"{w}\""))
                    .hint(format!("opens: {}", known.join(", "))));
            }
            PropValue::Word(w)
        } else if key == "door" {
            PropValue::Word(c.name("a door type")?.text)
        } else if key == "persons" {
            let v = between(c, "persons", 1.0, 100.0)?;
            if v.fract() != 0.0 {
                return Err(err(kspan, "E0011", format!("persons {v}")));
            }
            PropValue::Number(v)
        } else if key == "speed" {
            let v = between(c, "speed", 0.1, 20.0)
                .map_err(|e| e.hint("in metres a second, e.g. 1.6"))?;
            PropValue::Number(v)
        } else if key == "medium" {
            PropValue::Word(c.name("a medium such as air")?.text)
        } else if key == "layers" {
            PropValue::Layers(layers(c, kind)?)
        } else if key == "panels" {
            panels(c)?
        } else if key == "spandrel" {
            let height = c.number("a number for `spandrel`")?;
            match c.peek_at(0) {
                Some(Tok::Ident(w)) if allowed.iter().all(|a| a.0 != w) => {
                    PropValue::Of(height, c.name("a look or material name")?.text)
                }
                _ => PropValue::Number(height),
            }
        } else if ["maker", "code", "model", "licence"].contains(&key) {
            let what = match key {
                "model" => "a glTF or GLB file",
                "licence" => "what the file may be used for",
                k => k,
            };
            let text = string(c, what)?;
            let low = text.to_ascii_lowercase();
            if text.trim().is_empty() {
                return Err(err(kspan, "E0011", format!("`{key}` is empty")));
            }
            if key == "model" && ![".glb", ".gltf"].iter().any(|e| low.ends_with(e)) {
                let hint = "bimowl reads .glb and .gltf; Blender saves others as one of them";
                return Err(err(kspan, "E0016", format!("\"{text}\" is no glTF file")).hint(hint));
            }
            PropValue::Text(text)
        } else if key == "price" {
            PropValue::Number(between(c, "price", 0.0, 1e9)?)
        } else if key == "scale" {
            PropValue::Number(between(c, "scale", 1e-5, 1000.0)?)
        } else if key == "turn" {
            let v = c.number("90, 180 or 270")?;
            if ![0.0, 90.0, 180.0, 270.0].contains(&v) {
                let hint = "turn 90, 180 or 270: how far to the left, seen from above";
                return Err(err(kspan, "E0011", format!("turn {v}")).hint(hint));
            }
            PropValue::Number(v)
        } else if key == "bears" {
            PropValue::Word(if c.eat_word("no") { "no" } else { "yes" }.into())
        } else if key == "sleeve" {
            PropValue::Number(between(c, "sleeve", 0.0, 500.0)?)
        } else if key == "density" {
            PropValue::Number(between(c, "density", 1.0, 25_000.0)?)
        } else if ["watts", "cools", "litres"].contains(&key) {
            PropValue::Number(between(c, key, 1.0, 100_000.0)?)
        } else if key == "air" {
            PropValue::Number(between(c, key, 10.0, 200_000.0)?)
        } else if key == "recovers" {
            let v = between(c, key, 1.0, 95.0)?;
            c.eat_word("percent");
            PropValue::Number(v)
        } else if key == "fire" {
            let mut fire = fire_class(c)?;
            if c.eat_word("by") {
                fire.by = Some(string(c, "the test it is from")?);
            }
            PropValue::Fire(fire)
        } else if key == "sound" {
            let mut sound = sound(c, kind)?;
            if c.eat_word("by") {
                sound.by = Some(string(c, "the test it is from")?);
            }
            PropValue::Sound(sound)
        } else if key == "u" {
            PropValue::Number(between(c, "u", 0.05, 10.0)?)
        } else if key == "g" {
            PropValue::Number(between(c, "g", 0.0, 1.0)?)
        } else {
            PropValue::Number(c.number(&format!("a number for `{key}`"))?)
        };
        props.push(Prop {
            key,
            value,
            span: kspan,
        });
    }
    let has = |k: &str| props.iter().any(|p| p.key == k);
    let required: &[&str] = match kind {
        Kind::Wall | Kind::Slab => &["thickness", "layers"],
        Kind::Column | Kind::Duct | Kind::Pipe | Kind::Tray => &["section", "diameter"],
        Kind::Beam => &["section"],
        Kind::Footing => &["thickness"],
        Kind::Drain => &["diameter"],
        Kind::Railing => &["height"],
        Kind::Stair => &["material"],
        Kind::Window => &["size", "height"],
        _ => &["size"],
    };
    if kind == Kind::Piece && !has("shape") && PieceType::built_in(&name.text).is_none() {
        let msg = format!("type piece {name} needs `shape`");
        return Err(err(c.eol, "E0017", msg).hint(shapes()));
    }
    let gives = |p: &&Prop| ["watts", "cools", "litres", "air", "recovers"].contains(&p.key);
    if let (Some(p), Kind::Piece) = (props.iter().find(gives), kind) {
        let shape = props.iter().find_map(|p| match (&p.value, p.key) {
            (PropValue::Word(w), "shape") => Some(w.clone()),
            _ => None,
        });
        let made = PieceType::built_in(shape.as_deref().unwrap_or(&name.text));
        let (fits, msg, hint) = match p.key {
            "watts" => (
                made.is_some_and(|t| t.heater() || t.shape == "boiler"),
                "only a radiator or a boiler has `watts`",
                "e.g. type piece R22 shape radiator size 1200x100 height 600 watts 1900",
            ),
            "litres" => (
                made.is_some_and(|t| ["boiler", "tank"].contains(&t.shape)),
                "only a boiler or a tank has `litres`",
                "e.g. type piece K24 shape boiler watts 24000 litres 150",
            ),
            "air" | "recovers" => (
                made.is_some_and(|t| t.shape == "air-unit"),
                "only an air-unit has `air` and `recovers`",
                "e.g. type piece AHU shape air-unit size 1800x900 height 1500 air 1500 recovers 75 percent",
            ),
            _ => (
                made.is_some_and(|t| t.cooler()),
                "only a cooler has `cools`",
                "e.g. type piece AC25 shape cooler size 800x200 height 300 cools 2500",
            ),
        };
        if !fits {
            return Err(err(p.span, "E0018", msg).hint(hint));
        }
    }
    if kind != Kind::Piece && !required.iter().any(|k| has(k)) {
        return Err(err(
            c.eol,
            "E0017",
            format!("type {kind} {name} needs `{}`", required.join("` or `")),
        )
        .hint(match kind {
            Kind::Wall => "e.g. thickness 200, or layers render 20, masonry 200, plaster 15",
            Kind::Slab => "e.g. thickness 200, or layers screed 50, concrete 200, plaster 10",
            Kind::Footing => "e.g. size 2500x2500 thickness 600 (a pad), width 1000 thickness 400 (a strip), thickness 1200 (a raft)",
            Kind::Drain => "the downpipe, and the gutter if not 150x100: diameter 100 gutter 150x100",
            Kind::Column | Kind::Beam => "e.g. section 600x600",
            Kind::Stair => "e.g. material timber, material oak strings steel steps open, material concrete thickness 150",
            Kind::Railing => "e.g. height 1100 infill bars material steel",
            k if k.is_run() => "e.g. section 500x300 medium air, or diameter 110 medium drain",
            _ => "e.g. size 900x2100",
        }));
    }
    if kind.is_run() && !has("medium") {
        let msg = format!("type {kind} {name} needs `medium`");
        let hint = "what is in it, as in `shaft … for`: air, water, power, drain, gas, fire";
        return Err(err(c.eol, "E0017", msg).hint(hint));
    }
    let of_lift = ["door", "persons", "speed"];
    if kind == Kind::Lift
        && let Some(k) = of_lift.iter().find(|k| !has(k))
    {
        let msg = format!("type lift {name} needs `{k}`");
        let hint = "e.g. type lift P13 size 1100x2100 door D90 persons 13 speed 1.6";
        return Err(err(c.eol, "E0017", msg).hint(hint));
    }
    let cast = |p: &&Prop| p.key == "material" && p.value == PropValue::Word("concrete".into());
    if kind == Kind::Stair
        && props.iter().any(|p| cast(&p))
        && let Some(p) = props.iter().find(|p| ["steps", "strings"].contains(&p.key))
    {
        let msg = format!("a stair of concrete is cast: it has no `{}`", p.key);
        let hint =
            "`thickness` is that of its leaning slab: type stair S material concrete thickness 150";
        return Err(err(p.span, "E0018", msg).hint(hint));
    }
    // a window has a size, or a height and runs along its wall
    if kind == Kind::Window {
        let ribbon = ["height", "every"].map(has);
        let msg = match (has("size"), ribbon) {
            (true, [true, _] | [_, true]) => "a window has `size`, or `height` and `every`",
            (_, [true, false]) => "a ribbon window needs `every`, its widest pane",
            (false, _) if has("panes") => "`every` says how many panes a ribbon window has",
            _ => "",
        };
        if !msg.is_empty() {
            let hint = "size 1800x1500, or height 1100 every 1500 for a ribbon";
            return Err(err(kspan_of(&props, span), "E0018", msg).hint(hint));
        }
    }
    if let (Kind::Wall, Some(p)) = (
        kind,
        props.iter().find(|p| ["fins", "louvres"].contains(&p.key)),
    ) {
        let other = ["mullion", "spandrel", "panels", "outside", "inside"];
        let msg = if has("fins") && has("louvres") {
            "blades are `fins` or `louvres`, not both".to_string()
        } else if let Some(k) = other.into_iter().find(|k| has(k)) {
            format!("a screen of blades has no `{k}`")
        } else if !has("every") {
            format!("`{}` needs `every`: how far apart the blades are", p.key)
        } else {
            String::new()
        };
        if !msg.is_empty() {
            let hint = "e.g. type wall FN thickness 300 material aluminium fins 50 every 600";
            return Err(err(p.span, "E0018", msg).hint(hint));
        }
    }
    // the layers say it already
    for key in [
        "thickness",
        "material",
        "mullion",
        "every",
        "spandrel",
        "panels",
        "fins",
        "louvres",
    ] {
        if let (true, Some(p)) = (has("layers"), props.iter().find(|p| p.key == key)) {
            let (msg, hint) = match key {
                "thickness" => ("the thickness is the sum of the layers", "leave it out"),
                "material" => ("the layers have the materials", "leave it out"),
                _ => ("a curtain wall has no layers", "give it a type of its own"),
            };
            return Err(err(p.span, "E0018", msg).hint(hint));
        }
    }
    if kind == Kind::Footing && has("size") && has("width") {
        let msg = "a footing has `size` (a pad) or `width` (a strip), not both";
        return Err(err(span, "E0018", msg));
    }
    if has("section") && has("diameter") {
        return Err(err(
            span,
            "E0018",
            format!("a {kind} has `section` or `diameter`, not both"),
        ));
    }
    Ok(StmtKind::Type { kind, name, props })
}

fn kspan_of(props: &[Prop], or: Span) -> Span {
    let of = props.iter().find(|p| ["height", "every"].contains(&p.key));
    of.map_or(or, |p| p.span)
}

/// (has head word, allowed clause keywords, required groups: one of each group)
fn elem_rules(
    k: ElemKind,
) -> (
    bool,
    &'static [&'static str],
    &'static [&'static [&'static str]],
) {
    use ElemKind::*;
    match k {
        Column => (true, &["at", "lean", "rotate", "height", "as"], &[&["at"]]),
        Wall => (
            true,
            &[
                "along", "from", "to", "arc", "loop", "circle", "out", "offset", "height", "lean",
                "under", "as",
            ],
            &[&["along", "from", "loop", "circle"]],
        ),
        Slab => (
            true,
            &[
                "within", "outline", "circle", "margin", "fall", "dome", "vault", "eaves", "as",
            ],
            &[&["within", "outline", "circle"]],
        ),
        Beam => (
            true,
            &["along", "from", "to", "arc", "drop", "as"],
            &[&["along", "from"]],
        ),
        Door => (
            true,
            &[
                "on", "between", "in", "facing", "at", "into", "hinge", "of", "each", "as",
            ],
            &[&["on", "in", "between"]],
        ),
        Window => (
            true,
            &[
                "on", "between", "in", "facing", "along", "at", "sill", "each", "count", "as",
            ],
            &[&["on", "in", "between", "along", "at"]],
        ),
        Opening => (
            false,
            &[
                "on", "between", "in", "facing", "at", "size", "sill", "of", "each", "count", "as",
            ],
            &[&["on", "in", "between"], &["size"]],
        ),
        Void => (
            false,
            &["within", "outline", "circle", "in", "as"],
            &[&["within", "outline", "circle"]],
        ),
        Space => (
            true,
            &["within", "outline", "circle", "margin", "as"],
            &[&["within", "outline", "circle"]],
        ),
        Balcony => (
            true,
            &[
                "on", "between", "at", "width", "depth", "railing", "each", "as",
            ],
            &[&["on"], &["between"], &["depth"]],
        ),
        Railing => (
            true,
            &[
                "along", "from", "to", "arc", "loop", "circle", "round", "out", "offset", "as",
            ],
            &[&["along", "from", "loop", "circle", "round"]],
        ),
        Stair => (
            false,
            &[
                "within", "from", "to", "width", "turn", "straight", "tread", "riser", "up",
                "railing", "as",
            ],
            &[&["from"], &["to", "within"]],
        ),
        Ramp => (
            false,
            &[
                "from",
                "to",
                "arc",
                "width",
                "thickness",
                "ease",
                "for",
                "up",
                "railing",
                "as",
            ],
            &[&["from"], &["to"], &["width"]],
        ),
        Duct | Pipe | Tray => (
            true,
            &[
                "along", "from", "through", "to", "offset", "under", "above", "gap", "as",
            ],
            &[&["along", "from"], &["under", "above"]],
        ),
        Drain => (
            true,
            &["on", "to", "at", "into", "overflow", "fall", "as"],
            &[&["on"]],
        ),
        Dormer => (
            true,
            &[
                "on", "to", "at", "width", "height", "window", "fall", "gable", "inset", "offset",
                "eaves", "as",
            ],
            &[
                &["on"],
                &["to"],
                &["at"],
                &["width"],
                &["height"],
                &["window"],
            ],
        ),
        // `furnish` writes them
        Piece => (true, &["as"], &[]),
        Lift => (true, &[], &[]),
        Footing => (
            true,
            &[
                "under", "within", "outline", "circle", "margin", "deep", "as",
            ],
            &[&["under", "within", "outline", "circle"]],
        ),
        Parking => (
            false,
            &["along", "from", "to", "offset", "aisle", "size", "as"],
            &[&["along", "from"], &["aisle"]],
        ),
    }
}

fn body_stmt(c: &mut Cursor, block: Option<&StmtKind>) -> R<BodyStmt> {
    let span = c.span();
    let (kw, kspan) = c.ident("an element")?;
    let in_template = matches!(block, Some(StmtKind::Template { .. }));
    let kind = match kw.as_str() {
        "remove" | "replace" => {
            if in_template {
                return Err(err(kspan, "E0021", format!("`{kw}` inside a template"))
                    .hint("templates only add elements; use `override <levels>` to change them"));
            }
            let kind = elem_kind(c)?;
            let sel = selector(c)?;
            if kw == "remove" {
                BodyKind::Remove { kind, sel }
            } else {
                c.word("with")?;
                BodyKind::Replace {
                    kind,
                    sel,
                    with: c.name("a type name")?,
                }
            }
        }
        "rooms" => BodyKind::Rooms(rooms(c)?),
        "furnish" => BodyKind::Furnish(furnish(c)?),
        "piece" => {
            let e = err(kspan, "E0010", "a piece is written with `furnish`");
            return Err(e.hint(FURNISH));
        }
        w if ElemKind::parse(w).is_some() => {
            c.pos -= 1;
            BodyKind::Element(elem_stmt(c)?)
        }
        "building" | "language" | "office" | "title" | "board" | "sheets" | "points" | "label"
        | "import" | "let" | "grid" | "level" | "levels" | "type" | "template" | "load"
        | "rule" | "rules" | "finish" | "style" | "override" | "section" | "region" | "shaft"
        | "needs" | "home" | "unit" | "shares" | "people" | "conducts" | "vapour" | "demand"
        | "massing" | "works" | "option" => {
            let hint = match kw.as_str() {
                "finish" => "not indented, with its levels: finish hall levels L00 ceiling board",
                "points" => "not indented; the room of one level: points L01/office: light x6",
                _ => "write it at the start of the line, not indented",
            };
            return Err(err(kspan, "E0022", format!("`{kw}` inside a block")).hint(hint));
        }
        w => {
            return Err(err(kspan, "E0010", format!("unknown element \"{w}\""))
                .hint(format!("in a block: {BODY}")));
        }
    };
    c.end()?;
    Ok(BodyStmt { span, kind })
}

const FURNISH: &str =
    "e.g. furnish living: sofa on south, coffee-table before sofa, armchair x2 beside coffee-table";

fn furnish(c: &mut Cursor) -> R<FurnishStmt> {
    let rooms = c.names("a room name").map_err(|e| e.hint(FURNISH))?;
    c.tok(&Tok::Colon).map_err(|e| e.hint(FURNISH))?;
    let mut pieces = Vec::new();
    loop {
        pieces.push(piece(c)?);
        if !c.eat(&Tok::Comma) {
            break;
        }
    }
    if c.peek().is_some() {
        let e = c.expected("`,`, `gap`, `as` or the end of the line");
        return Err(e.hint(FURNISH));
    }
    Ok(FurnishStmt { rooms, pieces })
}

/// `armchair x2 beside coffee-table gap 300 as seat`
fn piece(c: &mut Cursor) -> R<PieceItem> {
    let piece = c
        .name("a piece such as sofa")
        .map_err(|e| e.hint(FURNISH))?;
    let at = c.span();
    let count = match c.peek_at(0) {
        Some(Tok::Ident(w)) => w.strip_prefix('x').and_then(|n| n.parse::<u32>().ok()),
        _ => None,
    };
    c.pos += usize::from(count.is_some());
    // `on centre` is what one says of a table
    let word =
        |c: &Cursor, k: usize, w: &str| matches!(c.peek_at(k), Some(Tok::Ident(x)) if x == w);
    c.pos += usize::from(word(c, 0, "on") && word(c, 1, "centre"));
    let place = if c.eat_word("on") {
        let wall = side(c)?;
        let from = match c.eat_word("from") {
            true => Some((side(c)?, c.number("the distance from that end")?)),
            false => None,
        };
        PlacePat::On(wall, from)
    } else if c.eat_word("along") {
        PlacePat::Along(side(c)?)
    } else if c.eat_word("centre") {
        PlacePat::Centre(match c.eat_word("look") {
            true => side(c)?,
            false => Look::South,
        })
    } else if c.eat_word("before") {
        PlacePat::Before(c.name("a piece of the room")?)
    } else if c.eat_word("beside") {
        let of = c.name("a piece of the room")?;
        let to = match c.peek_at(0) {
            Some(Tok::Ident(w)) => Look::parse(w),
            _ => None,
        };
        c.pos += usize::from(to.is_some());
        if to.is_none() && count != Some(2) {
            let e = c.expected("the side of it: north, south, east or west");
            return Err(e.hint("x2 without a side puts one on each: nightstand x2 beside bed"));
        }
        PlacePat::Beside(of, to)
    } else if c.eat_word("around") {
        PlacePat::Around(c.name("a table of the room")?)
    } else if c.eat_word("across") {
        PlacePat::Across(c.name("a desk of the room")?)
    } else if c.eat_word("spread") {
        let at = c.span();
        let by = match c.eat_word("by") {
            true => c.number("how many stand together")?,
            false => 1.0,
        };
        if by != 1.0 && !(by % 2.0 == 0.0 && (2.0..=20.0).contains(&by)) {
            let e = err(at, "E0011", format!("no islands of {by}"));
            return Err(e.hint("two rows back to back: desk x12 spread by 4, or 2, 6, 8 … 20"));
        }
        let look = match c.eat_word("look") {
            true => Some(side(c)?),
            false => None,
        };
        PlacePat::Spread(by as u32, look)
    } else if c.eat_word("over") {
        PlacePat::Over(c.name("a piece of the room")?)
    } else if c.eat_word("under") {
        PlacePat::Under(c.name("a window of the level")?)
    } else {
        let e =
            c.expected("`on`, `along`, `centre`, `before`, `beside`, `around`, `across`, `spread`, `over` or `under`");
        return Err(e.hint(FURNISH));
    };
    let most = match place {
        PlacePat::Beside(_, None) => 2,
        PlacePat::Around(_) => 20,
        PlacePat::Across(_) => 6,
        PlacePat::Spread(..) => 200,
        _ => 1,
    };
    if !(1..=most).contains(&count.unwrap_or(1)) {
        let msg = format!("x{} does not go with this place", count.unwrap_or(1));
        let hint = match place {
            PlacePat::Before(_) | PlacePat::Over(_) => {
                "before each of several desks: chair before desk, without a number"
            }
            _ => {
                "several: x2 beside bed, x6 around table, x12 spread by 4; others one by one: lounger on north as l1, lounger beside l1 east"
            }
        };
        return Err(err(at, "E0011", msg).hint(hint));
    }
    let at = c.span();
    let gap = match c.eat_word("gap") {
        true => Some(c.number("a distance")?),
        false => None,
    };
    if gap.is_some() && matches!(place, PlacePat::Spread(..)) {
        let e = err(at, "E0011", "`spread` takes no `gap`".to_string());
        return Err(e.hint("the ways between are as wide as the room allows; what stands at its walls goes before it"));
    }
    let name = match c.eat_word("as") {
        true => Some(c.name("a name")?),
        false => None,
    };
    Ok(PieceItem {
        piece,
        count,
        place,
        gap,
        name,
    })
}

fn rooms(c: &mut Cursor) -> R<RoomsStmt> {
    let form = "rooms in <region> along x wall W10: bath 2400, hall 1500, office rest min 2800";
    c.word("in").map_err(|e| e.hint(form))?;
    let regions = c.names("a region name")?;
    c.word("along").map_err(|e| e.hint(form))?;
    let dir = if c.eat_word("x") {
        AxisDir::X
    } else if c.eat_word("y") {
        AxisDir::Y
    } else {
        return Err(c.expected("`x` or `y`").hint(form));
    };
    let wall = match c.eat_word("wall") {
        true => Some(c.name("a wall type")?),
        false => None,
    };
    let height = match wall.is_some() && c.eat_word("height") {
        true => Some(c.number("a height")?),
        false => None,
    };
    c.tok(&Tok::Colon).map_err(|e| e.hint(form))?;
    let mut rooms = Vec::new();
    loop {
        let usage = c.name("a room usage such as office")?;
        let size = match c.eat_word("rest") {
            true => None,
            false => Some(c.number("a clear width or `rest`")?),
        };
        let mut room = Room {
            usage,
            name: None,
            size,
            min: None,
            max: None,
        };
        loop {
            if c.eat_word("min") {
                room.min = Some(c.number("the least width")?);
            } else if c.eat_word("max") {
                room.max = Some(c.number("the greatest width")?);
            } else if c.eat_word("as") {
                room.name = Some(c.name("a room name")?);
            } else {
                break;
            }
        }
        rooms.push(room);
        if !c.eat(&Tok::Comma) {
            break;
        }
    }
    if c.peek().is_some() {
        let e = c.expected("`,`, `min`, `max`, `as` or the end of the line");
        return Err(e.hint(form));
    }
    Ok(RoomsStmt {
        regions,
        dir,
        wall,
        height,
        rooms,
    })
}

fn elem_kind(c: &mut Cursor) -> R<ElemKind> {
    let (w, span) = c.ident("an element kind")?;
    ElemKind::parse(&w).ok_or_else(|| {
        err(span, "E0010", format!("unknown element \"{w}\"")).hint(
            "elements: column, wall, slab, beam, door, window, opening, void, space, stair, ramp, parking, railing, balcony, footing, drain, piece (furniture)",
        )
    })
}

fn selector(c: &mut Cursor) -> R<Selector> {
    if let Some(t) = c.peek()
        && t.tok == Tok::Star
    {
        c.pos += 1;
        return Ok(Selector::All(t.span));
    }
    if c.eat_word("at") {
        let at = c.anchors(true)?;
        if let Some(p) = at.iter().find(|p| matches!(p.at, PointPat::Region(..))) {
            let msg = format!("`{p}` cannot select elements");
            return Err(err(p.span, "E0011", msg).hint("give grid crossings (C/3) or names"));
        }
        return Ok(Selector::At(at));
    }
    // `guard*`: all whose names begin so
    let begun = |c: &mut Cursor, mut n: Name| {
        let end = n.span.col + n.text.chars().count() as u32;
        let star =
            |t: &Token| t.tok == Tok::Star && (t.span.line, t.span.col) == (n.span.line, end);
        if c.peek().is_some_and(star) {
            c.pos += 1;
            n.text.push('*');
        }
        n
    };
    let first = c.name("`*`, `at <grid>` or element names")?;
    let mut v = vec![begun(c, first)];
    while c.eat(&Tok::Comma) {
        let next = c.name("an element name")?;
        v.push(begun(c, next));
    }
    Ok(Selector::Names(v))
}

fn elem_stmt(c: &mut Cursor) -> R<ElemStmt> {
    let (kw, kspan) = c.ident("an element")?;
    let kind = ElemKind::parse(&kw).expect("caller checked the keyword");
    let (has_head, allowed, required) = elem_rules(kind);
    let clause_next = c
        .peek()
        .is_none_or(|t| matches!(&t.tok, Tok::Ident(w) if allowed.contains(&w.as_str())));
    // what a stair is made of may be left open
    let has_head = has_head || kind == ElemKind::Stair && !clause_next;
    if has_head && clause_next {
        let what = if kind == ElemKind::Space {
            "a usage such as office"
        } else {
            "a type name"
        };
        return Err(err(c.span(), "E0020", format!("{kw} needs {what}")).hint(example(kind)));
    }
    let head = if has_head {
        let what = if kind == ElemKind::Space {
            "a usage such as office"
        } else {
            "a type name"
        };
        Some(c.name(what)?)
    } else {
        None
    };
    let mut clauses: Vec<Clause> = Vec::new();
    while let Some(t) = c.peek() {
        if t.tok == Tok::Comma && clauses.last().is_some_and(|l| l.keyword() == "on") {
            let msg = format!("a {kw} goes on one line of walls");
            let hint = format!("write a line for each axis: {kw} … on A, and {kw} … on D");
            return Err(err(t.span, "E0011", msg).hint(hint));
        }
        let (w, wspan) = c.ident("a clause")?;
        if kind == ElemKind::Dormer && w == "between" {
            let hint = "half a bay beside one: `at B offset 1500`, or name an axis there";
            return Err(err(wspan, "E0019", "a dormer stands at an axis").hint(hint));
        }
        if kind == ElemKind::Door && w == "sill" {
            let hint = "a hatch is a type of its own: `type door H50 size 500x900 sill 900`";
            return Err(err(wspan, "E0019", "`sill` is said of the type of a door").hint(hint));
        }
        if !allowed.contains(&w.as_str()) {
            return Err(err(wspan, "E0019", format!("`{w}` is not allowed on {kw}"))
                .hint(format!("{kw} takes: {}", allowed.join(", "))));
        }
        let repeat_ok = match kind {
            ElemKind::Wall | ElemKind::Railing | ElemKind::Beam => {
                matches!(w.as_str(), "to" | "arc")
            }
            ElemKind::Duct | ElemKind::Pipe | ElemKind::Tray => w == "to",
            _ => false,
        };
        if !repeat_ok && clauses.iter().any(|cl| cl.keyword() == w) {
            return Err(err(t.span, "E0018", format!("`{w}` given twice")));
        }
        let routed = clauses.iter().any(|x| matches!(x, Clause::FromShaft(_)));
        clauses.push(match w.as_str() {
            "to" if routed => Clause::ToRooms(c.names("a room name")?),
            _ => clause(c, kind, &w)?,
        });
    }
    for group in required {
        if !clauses.iter().any(|cl| group.contains(&cl.keyword())) {
            return Err(err(
                kspan,
                "E0020",
                format!("{kw} needs `{}`", group.join("` or `")),
            )
            .hint(example(kind)));
        }
    }
    if clauses
        .iter()
        .filter(|cl| matches!(cl, Clause::Hang(_)))
        .count()
        > 1
    {
        let msg = format!("{kw} has one of `under` and `above`");
        return Err(err(kspan, "E0018", msg).hint(example(kind)));
    }
    Ok(ElemStmt {
        kind,
        head,
        clauses,
    })
}

fn example(k: ElemKind) -> &'static str {
    match k {
        ElemKind::Column => "e.g. column C60 at */*",
        ElemKind::Wall => "e.g. wall W20 along 1 from A to F",
        ElemKind::Slab => "e.g. slab S25 within A/1 .. F/4",
        ElemKind::Beam => "e.g. beam B50 along *",
        ElemKind::Door => "e.g. door D90 on 1 between A and B",
        ElemKind::Window => "e.g. window F15 on 1 between A and F each bay",
        ElemKind::Opening => "e.g. opening on 1 between A and B size 1200x600 sill 900",
        ElemKind::Void => "e.g. void within C/3 .. D/4",
        ElemKind::Space => "e.g. space office within A/1 .. C/2",
        ElemKind::Balcony => "e.g. balcony S15 on 1 between A and B depth 1500 railing R11",
        ElemKind::Railing => "e.g. railing R11 along 1 from A to B offset -1500",
        ElemKind::Duct => "e.g. duct SUP along B from 1 to 3 offset 1500 under beams",
        ElemKind::Pipe => "e.g. pipe CW along B from 1 to 3 offset 1500 under slab",
        ElemKind::Tray => "e.g. tray T30 along B from 1 to 3 offset 1500 above ceiling",
        ElemKind::Piece => FURNISH,
        ElemKind::Lift => "e.g. shaft lift within lift levels B1..L12 cars 2 P13 doors south",
        ElemKind::Footing => {
            "e.g. footing P25 under column *, or footing R12 within A/1 .. F/4 as raft"
        }
        ElemKind::Drain => {
            "e.g. drain R100 on house at A, C, or on a flat roof: drain R100 on plate to north, drain R100 on plate into riser"
        }
        ElemKind::Dormer => {
            "e.g. dormer W20 on house to south at B, C width 2400 height 1700 window F12"
        }
        ElemKind::Parking => "e.g. parking along 1 from A to F aisle north 6000 size 2500x5000",
        ElemKind::Ramp => "e.g. ramp width 3500 from B/1+(0,2000) to E/1+(0,2000) as down",
        ElemKind::Stair => {
            "e.g. stair within well from south turn right as st, or one flight: stair width 1200 from C/4+(400,-2000) to D/4+(-400,-2000) as st"
        }
    }
}

fn clause(c: &mut Cursor, kind: ElemKind, w: &str) -> R<Clause> {
    Ok(match w {
        "to" if kind == ElemKind::Drain => Clause::ToSides(c.sides()?),
        "overflow" => Clause::Overflow(c.sides()?),
        "into" if kind == ElemKind::Drain => Clause::IntoShafts(c.names("a shaft name")?),
        "fall" if kind == ElemKind::Drain => Clause::Slight(between(c, "fall", 0.5, 10.0)?),
        "to" if kind == ElemKind::Dormer => {
            let (span, all) = (c.span(), c.sides()?);
            if all.len() > 1 {
                let msg = "a dormer looks to one side";
                return Err(err(span, "E0011", msg).hint("write one line for each side"));
            }
            Clause::ToSides(all)
        }
        "fall" if kind == ElemKind::Dormer => Clause::Slight(between(c, "fall", 1.0, 200.0)?),
        "gable" => Clause::Gable(between(c, "gable", 10.0, 200.0)?),
        "inset" => Clause::Inset(between(c, "inset", 0.0, 20_000.0)?),
        "window" => Clause::OfWindow(c.name("a window type")?),
        "width" if kind == ElemKind::Dormer => Clause::Width(between(c, "width", 600.0, 20_000.0)?),
        "height" if kind == ElemKind::Dormer => {
            Clause::Height(between(c, "height", 400.0, 6000.0)?)
        }
        "at" if matches!(kind, ElemKind::Drain | ElemKind::Dormer) => {
            let all = Clause::AtAxes(c.names("an axis")?);
            if [Tok::Plus, Tok::Minus].iter().any(|t| c.eat(t)) {
                let msg = "`at` takes axes only";
                let hint = match kind {
                    ElemKind::Dormer => {
                        "`offset` puts it beside: at B offset 1300, or offset -1300"
                    }
                    _ => "name an axis there: extra axes may stand between the others",
                };
                return Err(err(c.span(), "E0011", msg).hint(hint));
            }
            all
        }
        "at" if kind == ElemKind::Column => Clause::At(c.anchors(true)?),
        // a skylight, over a point; everything else, along its wall
        "at" if kind == ElemKind::Window && c.point_starts() => Clause::At(c.anchors(true)?),
        "at" => {
            let v = c.number("a distance along the wall")?;
            let hosted = [ElemKind::Door, ElemKind::Window, ElemKind::Opening].contains(&kind);
            let from = match hosted && c.eat_word("from") {
                true => {
                    Some(c.name("one of the axes of `between`, or north, south, east or west")?)
                }
                false => None,
            };
            Clause::AtDist(v, from)
        }
        "along" => Clause::Along(c.name_items("an axis, axis range or `*`")?),
        "from"
            if matches!(kind, ElemKind::Duct | ElemKind::Pipe | ElemKind::Tray)
                && c.eat_word("shaft") =>
        {
            Clause::FromShaft(c.name("a shaft name")?)
        }
        "through" => Clause::Through(c.names("a room name")?),
        "from" => Clause::From(c.endpoint()?),
        "to" => Clause::To(c.endpoint()?),
        "within" => {
            let (a, b) = c.rectangle()?;
            Clause::Within(a, b)
        }
        "outline" => {
            let (corners, arcs) = c.outline()?;
            Clause::Outline(corners, arcs)
        }
        "circle" => {
            let hint = "e.g. circle C/2 radius 9000";
            let at = c.anchor(false).map_err(|e| e.hint(hint))?;
            c.word("radius").map_err(|e| e.hint(hint))?;
            Clause::Circle(at, c.number("a radius").map_err(|e| e.hint(hint))?)
        }
        "loop" | "round" => {
            let from = c.pos;
            let first = c.anchor(false);
            let (corners, arcs) = match first {
                // all round a rectangle
                Ok(a) if c.eat(&Tok::DotDot) => {
                    let b = c.anchor(false)?;
                    (around(a, b)?, Vec::new())
                }
                _ => {
                    c.pos = from;
                    c.outline()?
                }
            };
            match w {
                "round" => Clause::Around(corners),
                _ => Clause::Loop(corners, arcs),
            }
        }
        "arc" => {
            let hint = "how far the middle is to the right of the straight way, e.g. from A/1 arc 2000 to D/1";
            Clause::Arc(c.number("a rise").map_err(|e| e.hint(hint))?)
        }
        "on" => Clause::On(c.name("an axis")?),
        "between" => {
            let a = c.name("an axis")?;
            c.word("and")?;
            Clause::Between(a, c.name("an axis")?)
        }
        "in" => Clause::In(c.name("a host element name")?),
        "into" => Clause::Into(c.name("a room")?),
        "facing" => Clause::Facing(compass(c)?),
        "hinge" => {
            let what = "the side its hinges are on: north, south, east or west";
            let (w, span) = c.ident(what)?;
            let look = Look::parse(&w).ok_or_else(|| {
                err(span, "E0011", format!("expected {what}, found \"{w}\""))
                    .hint("e.g. door D90 on 1 between A and B into hall hinge west")
            })?;
            Clause::Hinge(look)
        }
        "of" => Clause::Of(c.names("a region name")?),
        "offset" => Clause::Offset(c.number("an offset")?),
        "height" => Clause::Height(c.number("a height")?),
        "rotate" => Clause::Rotate(c.number("an angle in degrees")?),
        "sill" => Clause::Sill(c.number("a sill height")?),
        "drop" => Clause::Drop(c.number("a drop below the level")?),
        "depth" => Clause::Depth(c.number("a depth")?),
        "railing" if matches!(kind, ElemKind::Stair | ElemKind::Ramp) => {
            let ty = c.name("a railing type")?;
            let words = [Guarded::Left, Guarded::Right, Guarded::Both];
            Clause::Guard(ty, words.into_iter().find(|w| c.eat_word(w.name())))
        }
        "railing" => Clause::Railing(c.name("a railing type")?),
        "width" => Clause::Width(c.number("a width")?),
        "tread" => Clause::Tread(between(c, "tread", 200.0, 500.0)?),
        "riser" => Clause::Riser(between(c, "riser", 100.0, 250.0)?),
        "straight" => Clause::Straight,
        "turn" => match c.eat_word("right") {
            true => Clause::Turn(true),
            false if c.eat_word("left") => Clause::Turn(false),
            false => return Err(c.expected("`left` or `right`, as one walks up")),
        },
        "thickness" => Clause::Thickness(c.number("a thickness")?),
        "ease" => Clause::Ease(between(c, "ease", 500.0, 10000.0)?),
        "for" if kind == ElemKind::Ramp => {
            c.word(crate::model::PEOPLE)?;
            Clause::ForPeople
        }
        "fall" => {
            let from = c.span();
            let percent = c.number("how steep it is, in percent")?;
            if !(1.0..=300.0).contains(&percent) {
                let msg = format!("a fall is 1 to 300 percent, not {percent}");
                return Err(err(from, "E0011", msg).hint("33 is about 18 degrees, 100 is 45"));
            }
            let mut to = Vec::new();
            while to.is_empty()
                || matches!(c.peek_at(0), Some(Tok::Ident(w)) if Look::parse(w).is_some())
            {
                let (w, span) = c.ident("the side it falls to: north, south, east or west")?;
                match Look::parse(&w) {
                    Some(l) if !to.contains(&l) => to.push(l),
                    Some(_) => {
                        return Err(err(span, "E0011", format!("\"{w}\" is there twice")));
                    }
                    None => {
                        let msg = format!("expected north, south, east or west, found \"{w}\"");
                        let hint = "e.g. fall 33 north south (a gable roof)";
                        return Err(err(span, "E0011", msg).hint(hint));
                    }
                }
            }
            Clause::Fall(percent, to)
        }
        "dome" => Clause::Round(Curve::Dome {
            rise: between(c, "dome", 100.0, 100_000.0)?,
        }),
        "vault" => {
            let hint = "e.g. slab V15 within A/1 .. F/3 vault 3000 along x";
            let rise = between(c, "vault", 100.0, 100_000.0).map_err(|e| e.hint(hint))?;
            c.word("along").map_err(|e| e.hint(hint))?;
            let along_x = c.eat_word("x");
            if !along_x {
                c.word("y").map_err(|e| e.hint(hint))?;
            }
            Clause::Round(Curve::Vault { rise, along_x })
        }
        "out" => {
            let hint = "to the inside: the loop of a region with `inset 150`; doors and windows still find it by its axis";
            Clause::Out(between(c, "out", 0.0, 20_000.0).map_err(|e| e.hint(hint))?)
        }
        "deep" => Clause::Deep(between(c, "deep", 0.0, 50_000.0)?),
        "margin" => Clause::Margin(between(c, "margin", 0.0, 10_000.0)?),
        "eaves" => Clause::Eaves(c.number("how far the roof goes on past its outline")?),
        "under" if matches!(kind, ElemKind::Duct | ElemKind::Pipe | ElemKind::Tray) => {
            let hang = match c.eat_word("beams") {
                true => Hang::UnderBeams,
                false if c.eat_word("slab") => Hang::UnderSlab,
                false => return Err(c.expected("`slab` or `beams`")),
            };
            Clause::Hang(hang)
        }
        "above" => {
            c.word("ceiling")?;
            Clause::Hang(Hang::AboveCeiling)
        }
        "gap" => Clause::Gap(between(c, "gap", 0.0, 5000.0)?),
        "under" if kind == ElemKind::Footing => {
            let what = match c.eat_word("column") {
                true => ElemKind::Column,
                false if c.eat_word("wall") => ElemKind::Wall,
                false => {
                    let e = c.expected("`column` or `wall`");
                    return Err(e.hint(example(kind)));
                }
            };
            Clause::Carries(what, selector(c)?)
        }
        "under" => {
            c.word("roof")?;
            Clause::UnderRoof
        }
        "lean" => {
            let mut ways = Vec::new();
            while ways.is_empty() || matches!(c.peek_at(0), Some(Tok::Num(..))) {
                let from = c.span();
                let far = c.number("how far the head is beside the foot")?;
                if far <= 0.0 {
                    let msg = "a lean is above 0; the side says where to".to_string();
                    let hint =
                        "column C60 at B/1 lean 1500 south, or two ways: lean 500 north 300 west";
                    return Err(err(from, "E0011", msg).hint(hint));
                }
                if kind == ElemKind::Wall && ways.is_empty() {
                    if c.eat_word("out") {
                        return Ok(Clause::LeanOut(far));
                    }
                    if c.eat_word("in") {
                        return Ok(Clause::LeanOut(0.0 - far));
                    }
                }
                let (w, span) = c.ident("the side it leans to: north, south, east or west")?;
                let Some(side) = Look::parse(&w) else {
                    let msg = format!("expected north, south, east or west, found \"{w}\"");
                    return Err(
                        err(span, "E0011", msg).hint("e.g. column C40 at */1 lean 1500 south")
                    );
                };
                ways.push((far, side));
            }
            Clause::Lean(ways)
        }
        "aisle" => {
            let (w, span) = c.ident("the side of the aisle: north, south, east or west")?;
            let Some(side) = Look::parse(&w) else {
                let msg = format!("expected north, south, east or west, found \"{w}\"");
                return Err(err(span, "E0011", msg).hint(example(kind)));
            };
            let wide = matches!(c.peek_at(0), Some(Tok::Num(..)));
            Clause::Aisle(side, wide.then(|| c.number("a width")).transpose()?)
        }
        "size" => {
            let (a, b) = c.size()?;
            Clause::Size(a, b)
        }
        "count" => {
            let span = c.span();
            let n = c.number("a count")?;
            if n < 1.0 || n.fract() != 0.0 || n > 1000.0 {
                return Err(err(span, "E0011", "expected a whole count from 1 to 1000"));
            }
            Clause::Count(n as u32)
        }
        "each" => {
            c.word("bay")?;
            Clause::EachBay
        }
        "up" if c.eat_word("half") => Clause::UpHalf,
        "up" => {
            c.word("to")?;
            Clause::UpTo(c.name("a level name")?)
        }
        "as" => Clause::As(c.name("an element name")?),
        _ => unreachable!("allow-list and match agree"),
    })
}

/// The corners of `A/1 .. D/3`, round to the left.
fn around(a: AnchorPat, b: AnchorPat) -> R<Vec<AnchorPat>> {
    let (PointPat::Grid(ax, ay), PointPat::Grid(bx, by)) = (&a.at, &b.at) else {
        let msg = "a rectangle to go round is between two grid references";
        return Err(err(a.span, "E0011", msg).hint("e.g. loop A/1 .. D/3, or loop <region>"));
    };
    let (o, p) = (a.offset.unwrap_or_default(), b.offset.unwrap_or_default());
    let at = |x: &NameItem, y: &NameItem, dx: f64, dy: f64| AnchorPat {
        at: PointPat::Grid(x.clone(), y.clone()),
        offset: (dx != 0.0 || dy != 0.0).then_some((dx, dy)),
        span: a.span,
    };
    Ok(vec![
        at(ax, ay, o.0, o.1),
        at(bx, ay, p.0, o.1),
        at(bx, by, p.0, p.1),
        at(ax, by, o.0, p.1),
    ])
}
