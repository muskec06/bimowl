// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! bimowl-brief: the brief as tests (docs/BRIEF.md). A brief is a small requirements file
//! next to the model; `bimowl test` checks the model against it. This module parses it.
//!
//! ```text
//! brief "Tower 30"
//! prices "../sample.prices"
//! require levels >= 30
//! require height <= 110 m
//! require elements column >= 1000
//! require space type office area >= 40000 m2
//! require level L01..L29 count door >= 4
//! require grid x spacing <= 9 m
//! require cost <= 320000000
//! ```

pub mod eval;

use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{Kind, Look};
use bimowl_qto::Measure;
use std::fmt;

/// Comparison of a measured value with the required one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl Op {
    fn parse(s: &str) -> Option<Op> {
        Some(match s {
            "=" | "==" => Op::Eq,
            "!=" => Op::Ne,
            "<" => Op::Lt,
            "<=" => Op::Le,
            ">" => Op::Gt,
            ">=" => Op::Ge,
            _ => return None,
        })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Op::Eq => "=",
            Op::Ne => "!=",
            Op::Lt => "<",
            Op::Le => "<=",
            Op::Gt => ">",
            Op::Ge => ">=",
        }
    }

    /// Whether `got op want` holds, with a tolerance of 1e-9 relative for `=` and `!=`.
    pub fn holds(self, got: f64, want: f64) -> bool {
        let eq = (got - want).abs() <= 1e-9 * want.abs().max(1.0);
        match self {
            Op::Eq => eq,
            Op::Ne => !eq,
            Op::Lt => got < want && !eq,
            Op::Le => got <= want || eq,
            Op::Gt => got > want && !eq,
            Op::Ge => got >= want || eq,
        }
    }
}

/// Element filter: globs on type (usage for spaces), level and material.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Filter {
    pub type_pat: Option<String>,
    pub level_pat: Option<String>,
    pub material_pat: Option<String>,
}

impl fmt::Display for Filter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (k, v) in [
            ("type", &self.type_pat),
            ("level", &self.level_pat),
            ("material", &self.material_pat),
        ] {
            if let Some(v) = v {
                write!(f, " {k} {v}")?;
            }
        }
        Ok(())
    }
}

/// What a requirement measures.
#[derive(Debug, Clone, PartialEq)]
pub enum Subject {
    /// Number of levels.
    Levels,
    /// Elevation of the top level (usually the roof), m.
    Height,
    /// Number of elements of a kind.
    Elements(Kind, Filter),
    /// Sum of a measure over elements of a kind.
    Sum(Kind, Filter, Measure),
    /// Per level (levels matching the glob or range): number of elements of a kind.
    PerLevel(String, Kind, Filter),
    /// Every spacing between neighbouring axes of a direction ('x' or 'y'), in m.
    GridSpacing(char),
    /// kg of CO2 of what is built, by the values of the price book; `true`: for a m2 gross.
    Carbon(bool),
    /// Budget total in the price book's currency.
    Cost,
    /// Lines with a warning about load path or pre-sizing.
    Structure,
    /// Share of the plot the building covers, in per cent.
    Coverage,
    /// Floor area above ground for each m2 of plot.
    FloorRatio,
    /// From the building to a side of the plot, or to the nearest one, in m.
    Setback(Option<Look>),
    /// Homes with these rooms (`2+1`), of a type or on levels: how many, or the area of each.
    Home(Option<String>, Filter, HomeMeasure),
}

/// What is asked of homes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HomeMeasure {
    Count,
    Net,
    Gross,
    Balcony,
}

impl HomeMeasure {
    const ALL: [(&'static str, HomeMeasure); 4] = [
        ("count", HomeMeasure::Count),
        ("net", HomeMeasure::Net),
        ("gross", HomeMeasure::Gross),
        ("balcony", HomeMeasure::Balcony),
    ];

    pub fn name(self) -> &'static str {
        Self::ALL[self as usize].0
    }
}

/// Unit a requirement value is given in; values are stored in m, m2, m3 or plain numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    None,
    Length,
    Area,
    Volume,
    Percent,
    /// kg
    Mass,
    /// kg/m2
    Each,
}

impl Subject {
    pub fn unit(&self) -> Unit {
        match self {
            Subject::Levels
            | Subject::Elements(..)
            | Subject::PerLevel(..)
            | Subject::Cost
            | Subject::FloorRatio
            | Subject::Home(_, _, HomeMeasure::Count)
            | Subject::Structure => Unit::None,
            Subject::Carbon(false) => Unit::Mass,
            Subject::Carbon(true) => Unit::Each,
            Subject::Home(..) => Unit::Area,
            Subject::Coverage => Unit::Percent,
            Subject::Height | Subject::GridSpacing(_) | Subject::Setback(_) => Unit::Length,
            Subject::Sum(_, _, m) => match m.unit() {
                "m" => Unit::Length,
                "m2" => Unit::Area,
                "m3" => Unit::Volume,
                _ => Unit::None,
            },
        }
    }
}

impl fmt::Display for Subject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Subject::Levels => write!(f, "levels"),
            Subject::Height => write!(f, "height"),
            Subject::Elements(k, fl) => write!(f, "elements {}{fl}", k.as_str()),
            Subject::Sum(k, fl, m) => write!(f, "{}{fl} {}", k.as_str(), m.name()),
            Subject::PerLevel(l, k, fl) => write!(f, "level {l} count {}{fl}", k.as_str()),
            Subject::GridSpacing(a) => write!(f, "grid {a} spacing"),
            Subject::Cost => write!(f, "cost"),
            Subject::Carbon(_) => write!(f, "carbon"),
            Subject::Structure => write!(f, "structure warnings"),
            Subject::Coverage => write!(f, "coverage"),
            Subject::FloorRatio => write!(f, "floor ratio"),
            Subject::Setback(None) => write!(f, "setback"),
            Subject::Setback(Some(l)) => write!(f, "setback {}", l.name()),
            Subject::Home(plan, fl, m) => {
                let plan = plan.as_ref().map_or(String::new(), |p| format!(" {p}"));
                write!(f, "home{plan}{fl} {}", m.name())
            }
        }
    }
}

/// One requirement line.
#[derive(Debug, Clone, PartialEq)]
pub struct Req {
    pub line: u32,
    pub subject: Subject,
    pub op: Op,
    /// In m, m2, m3 or a plain number, per [`Subject::unit`]; per cent if `of_gross`.
    pub value: f64,
    /// The value is a share of the gross floor area.
    pub of_gross: bool,
}

/// Plain decimal without float noise: `110`, `7.5`.
pub fn num(v: f64) -> String {
    let r = (v * 1e6).round() / 1e6;
    format!("{}", if r == 0.0 { 0.0 } else { r })
}

impl fmt::Display for Req {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let unit = match self.subject.unit() {
            _ if self.of_gross => " % of gross",
            Unit::None => "",
            Unit::Length => " m",
            Unit::Area => " m2",
            Unit::Volume => " m3",
            Unit::Percent => " %",
            Unit::Mass => " kg",
            Unit::Each => " kg/m2",
        };
        write!(
            f,
            "require {} {} {}{unit}",
            self.subject,
            self.op.as_str(),
            num(self.value)
        )
    }
}

/// A parsed brief.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Brief {
    pub name: String,
    /// Price book path as written (relative to the brief) and its line.
    pub prices: Option<(String, u32)>,
    pub reqs: Vec<Req>,
}

impl fmt::Display for Brief {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "brief \"{}\"", self.name)?;
        if let Some((p, _)) = &self.prices {
            writeln!(f, "prices \"{p}\"")?;
        }
        for r in &self.reqs {
            writeln!(f, "{r}")?;
        }
        Ok(())
    }
}

const HINT: &str = "require levels >= 30 | height <= 110 m | elements column >= 100 | \
                    space type office area >= 4000 m2 | level L01..L09 count door >= 4 | \
                    home 2+1 count >= 12 | home type A net >= 60 m2 | grid x spacing <= 9 m | coverage <= 40 % | floor ratio <= 1.5 | setback north >= 5 m | structure warnings = 0 | cost <= 1000000 | carbon <= 400 kg/m2";

/// `110`, `7.5` → number; `110m`, `25cm` style suffixes split off.
fn split_unit(s: &str) -> (&str, &str) {
    let i = s
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(s.len());
    (&s[..i], &s[i..])
}

struct P<'a> {
    file: &'a str,
    line: u32,
    w: Vec<(usize, String)>,
    eol: usize,
    i: usize,
}

type Res<T> = Result<T, Diagnostic>;

impl P<'_> {
    fn err(&self, col: usize, code: &'static str, msg: impl Into<String>) -> Diagnostic {
        Diagnostic::error(self.file, self.line, col as u32, code, msg)
    }

    fn col(&self) -> usize {
        self.w.get(self.i).map_or(self.eol, |x| x.0)
    }

    fn peek(&self) -> Option<&str> {
        self.w.get(self.i).map(|x| x.1.as_str())
    }

    fn next(&mut self) -> Option<String> {
        let w = self.w.get(self.i).map(|x| x.1.clone());
        self.i += 1;
        w
    }

    fn kind(&mut self) -> Res<Kind> {
        let col = self.col();
        let w = self.next().unwrap_or_default();
        Kind::parse(&w).ok_or_else(|| {
            let words: Vec<&str> = Kind::ALL.iter().map(|k| k.as_str()).collect();
            self.err(col, "E0305", format!("unknown kind \"{w}\""))
                .with_hint(format!("kinds: {}", words.join(", ")))
        })
    }

    fn filter(&mut self) -> Res<Filter> {
        let mut f = Filter::default();
        while let Some(k @ ("type" | "usage" | "level" | "material")) = self.peek() {
            let k = k.to_string();
            self.i += 1;
            let col = self.col();
            let v = self
                .next()
                .ok_or_else(|| self.err(col, "E0301", format!("{k} needs a pattern")))?;
            match k.as_str() {
                "type" | "usage" => f.type_pat = Some(v),
                "level" => f.level_pat = Some(v),
                _ => f.material_pat = Some(v),
            }
        }
        Ok(f)
    }

    fn subject(&mut self) -> Res<Subject> {
        let col = self.col();
        let head = self.next().unwrap_or_default();
        Ok(match head.as_str() {
            "levels" => Subject::Levels,
            "height" => Subject::Height,
            "cost" => Subject::Cost,
            "carbon" => Subject::Carbon(self.w.iter().any(|x| x.1.ends_with("kg/m2"))),
            "structure" => {
                let wcol = self.col();
                if self.next().as_deref() != Some("warnings") {
                    return Err(self
                        .err(wcol, "E0301", "expected warnings")
                        .with_hint("require structure warnings = 0"));
                }
                Subject::Structure
            }
            "coverage" => Subject::Coverage,
            "floor" => {
                let wcol = self.col();
                if self.next().as_deref() != Some("ratio") {
                    return Err(self
                        .err(wcol, "E0301", "expected ratio")
                        .with_hint("require floor ratio <= 1.5"));
                }
                Subject::FloorRatio
            }
            "setback" => {
                let scol = self.col();
                let side = self.peek().filter(|w| Op::parse(w).is_none());
                let side = side.map(str::to_string);
                self.i += usize::from(side.is_some());
                match side.map(|s| Look::parse(&s).ok_or(s)).transpose() {
                    Ok(l) => Subject::Setback(l),
                    Err(s) => {
                        let msg = format!("the plot has no side \"{s}\"");
                        let hint = "north, south, east, west, or none for all: require setback north >= 5 m";
                        return Err(self.err(scol, "E0301", msg).with_hint(hint));
                    }
                }
            }
            "home" => {
                let rooms = |w: &str| {
                    let n = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
                    w.split_once('+').is_some_and(|(a, b)| n(a) && n(b))
                };
                let plan = self.peek().filter(|w| rooms(w)).map(str::to_string);
                self.i += usize::from(plan.is_some());
                let f = self.filter()?;
                let mcol = self.col();
                let m = self.next().unwrap_or_default();
                let hint = "require home 2+1 count >= 12 | require home type A net >= 60 m2";
                if f.material_pat.is_some() {
                    let e = self.err(col, "E0301", "a home has no material");
                    return Err(e.with_hint(hint));
                }
                let Some((_, m)) = HomeMeasure::ALL.iter().find(|x| x.0 == m) else {
                    let e = format!("home has no measure \"{m}\"");
                    let hint = format!("measures: count, net, gross, balcony; {hint}");
                    return Err(self.err(mcol, "E0306", e).with_hint(hint));
                };
                Subject::Home(plan, f, *m)
            }
            "elements" => {
                let k = self.kind()?;
                Subject::Elements(k, self.filter()?)
            }
            "level" => {
                let lcol = self.col();
                let l = self
                    .next()
                    .ok_or_else(|| self.err(lcol, "E0301", "level needs a name, glob or range"))?;
                if self.peek() != Some("count") {
                    return Err(self
                        .err(self.col(), "E0301", "expected count after the level")
                        .with_hint("require level L01..L09 count door >= 4"));
                }
                self.i += 1;
                let k = self.kind()?;
                Subject::PerLevel(l, k, self.filter()?)
            }
            "grid" => {
                let acol = self.col();
                let a = match self.next().as_deref() {
                    Some("x") => 'x',
                    Some("y") => 'y',
                    _ => return Err(self.err(acol, "E0301", "grid needs x or y")),
                };
                if self.next().as_deref() != Some("spacing") {
                    return Err(self
                        .err(acol, "E0301", "expected spacing")
                        .with_hint("require grid x spacing <= 9 m"));
                }
                Subject::GridSpacing(a)
            }
            other => {
                let Some(k) = Kind::parse(other) else {
                    return Err(self
                        .err(col, "E0301", format!("unknown subject \"{other}\""))
                        .with_hint(HINT));
                };
                let f = self.filter()?;
                // `require parking >= 60` means bays
                if k == Kind::Parking && self.peek().is_some_and(|w| Op::parse(w).is_some()) {
                    return Ok(Subject::Sum(k, f, Measure::Count));
                }
                let mcol = self.col();
                let m = self.next().unwrap_or_default();
                match Measure::parse(&m).filter(|x| Measure::of(k).contains(x)) {
                    Some(x) => Subject::Sum(k, f, x),
                    None => {
                        let names: Vec<_> = Measure::of(k).iter().map(|x| x.name()).collect();
                        return Err(self
                            .err(mcol, "E0306", format!("{other} has no measure \"{m}\""))
                            .with_hint(format!("measures: {}", names.join(", "))));
                    }
                }
            }
        })
    }

    /// Whether the value is written `2 %` or `2%`.
    fn share(&self) -> bool {
        let at = |i: usize| self.w.get(i).map_or("", |x| x.1.as_str());
        at(self.i).ends_with('%') || at(self.i + 1).starts_with('%')
    }

    /// `2 % of gross`, for areas only.
    fn percent(&mut self, want: Unit) -> Res<f64> {
        let hint = "require space type plant area >= 2 % of gross";
        let col = self.col();
        if want != Unit::Area {
            let msg = "only an area can be a share of the gross area";
            return Err(self.err(col, "E0304", msg).with_hint(hint));
        }
        let w = self.next().unwrap_or_default();
        let n = match w.strip_suffix('%') {
            Some(n) => n,
            None => {
                self.i += 1;
                w.as_str()
            }
        };
        let v: f64 = n
            .parse()
            .map_err(|_| self.err(col, "E0303", format!("bad number \"{w}\"")))?;
        for word in ["of", "gross"] {
            let col = self.col();
            if self.next().as_deref() != Some(word) {
                let msg = "expected `of gross` after %";
                return Err(self.err(col, "E0303", msg).with_hint(hint));
            }
        }
        Ok(v)
    }

    /// Value and unit, converted to the subject's unit.
    fn value(&mut self, want: Unit) -> Res<f64> {
        let col = self.col();
        let w = self
            .next()
            .ok_or_else(|| self.err(col, "E0303", "missing value"))?;
        let (n, mut u) = split_unit(&w);
        let v: f64 = n
            .parse()
            .map_err(|_| self.err(col, "E0303", format!("bad number \"{w}\"")))?;
        let u_owned;
        if u.is_empty()
            && let Some(next) = self.peek()
        {
            u_owned = next.to_string();
            self.i += 1;
            u = &u_owned;
        }
        let (unit, factor) = match u {
            "" => (Unit::None, 1.0),
            "mm" => (Unit::Length, 1e-3),
            "cm" => (Unit::Length, 1e-2),
            "m" => (Unit::Length, 1.0),
            "m2" => (Unit::Area, 1.0),
            "m3" => (Unit::Volume, 1.0),
            "%" => (Unit::Percent, 1.0),
            "kg" => (Unit::Mass, 1.0),
            "t" => (Unit::Mass, 1000.0),
            "kg/m2" => (Unit::Each, 1.0),
            other => {
                return Err(self
                    .err(col, "E0303", format!("unknown unit \"{other}\""))
                    .with_hint(
                        "units: mm, cm, m, m2, m3, %, kg, t, kg/m2; counts and cost have none",
                    ));
            }
        };
        if unit != want {
            let name = |u: Unit| match u {
                Unit::None => "no unit",
                Unit::Length => "a length (mm, cm, m)",
                Unit::Area => "an area (m2)",
                Unit::Volume => "a volume (m3)",
                Unit::Percent => "a share of the plot (40 %)",
                Unit::Mass | Unit::Each => "a mass (kg, t or kg/m2)",
            };
            return Err(self.err(
                col,
                "E0304",
                format!("needs {}, got {}", name(want), name(unit)),
            ));
        }
        Ok(v * factor)
    }
}

/// What a brief allows on the plot, for the site plan: the strictest line of each.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Limits {
    /// Kept free along each side, in mm, in the order of `Look::ALL`.
    pub back: [Option<f64>; 4],
    /// In per cent.
    pub coverage: Option<f64>,
    pub ratio: Option<f64>,
}

impl Brief {
    pub fn limits(&self) -> Limits {
        let mut l = Limits::default();
        for r in &self.reqs {
            let (most, least) = (
                matches!(r.op, Op::Le | Op::Lt),
                matches!(r.op, Op::Ge | Op::Gt),
            );
            let low = |x: Option<f64>| Some(x.map_or(r.value, |x| x.min(r.value)));
            match &r.subject {
                Subject::Coverage if most => l.coverage = low(l.coverage),
                Subject::FloorRatio if most => l.ratio = low(l.ratio),
                Subject::Setback(side) if least => {
                    for x in Look::ALL {
                        if side.is_none_or(|s| s == x) {
                            let v = &mut l.back[x as usize];
                            *v = Some(v.unwrap_or(0.0).max(r.value * 1000.0));
                        }
                    }
                }
                _ => {}
            }
        }
        l
    }
}

/// Parses a brief. `file` names it in diagnostics.
pub fn parse(file: &str, src: &str) -> (Brief, Vec<Diagnostic>) {
    let mut b = Brief::default();
    let mut diags = Vec::new();
    let mut named = false;
    for (n, text) in src.lines().enumerate() {
        let line = n as u32 + 1;
        let w = match bimowl_cost::book::words(text) {
            Ok(w) => w,
            Err(col) => {
                diags.push(Diagnostic::error(
                    file,
                    line,
                    col as u32,
                    "E0301",
                    "unclosed quote",
                ));
                continue;
            }
        };
        let Some((c0, head)) = w.first().cloned() else {
            continue;
        };
        let mut p = P {
            file,
            line,
            eol: text.len() + 1,
            w,
            i: 1,
        };
        let one = |p: &P| (p.w.len() == 2).then(|| p.w[1].1.clone());
        match head.as_str() {
            "brief" | "prices" => {
                let Some(v) = one(&p) else {
                    diags.push(p.err(c0, "E0301", format!("{head} takes one quoted text")));
                    continue;
                };
                let dup = if head == "brief" {
                    std::mem::replace(&mut named, true)
                } else {
                    b.prices.is_some()
                };
                if dup {
                    diags.push(p.err(c0, "E0308", format!("{head} is given twice")));
                } else if head == "brief" {
                    b.name = v;
                } else {
                    b.prices = Some((v, line));
                }
            }
            "require" => {
                let r = p.subject().and_then(|subject| {
                    let ocol = p.col();
                    let op = p.next().unwrap_or_default();
                    let op = Op::parse(&op).ok_or_else(|| {
                        p.err(
                            ocol,
                            "E0302",
                            format!("expected a comparison, got \"{op}\""),
                        )
                        .with_hint("one of = != < <= > >=")
                    })?;
                    let of_gross = subject.unit() != Unit::Percent && p.share();
                    let value = match of_gross {
                        true => p.percent(subject.unit())?,
                        false => p.value(subject.unit())?,
                    };
                    if p.i < p.w.len() {
                        return Err(p.err(p.col(), "E0301", "unexpected text after the value"));
                    }
                    Ok(Req {
                        line,
                        subject,
                        op,
                        value,
                        of_gross,
                    })
                });
                match r {
                    Ok(r) => b.reqs.push(r),
                    Err(d) => diags.push(d),
                }
            }
            other => diags.push(
                p.err(c0, "E0301", format!("unknown statement \"{other}\""))
                    .with_hint("statements: brief, prices, require"),
            ),
        }
    }
    if !named {
        diags.push(
            Diagnostic::warning(file, 1, 1, "W0301", "brief has no name")
                .with_hint("first line: brief \"<project>\""),
        );
    }
    if b.prices.is_none()
        && let Some(r) = b
            .reqs
            .iter()
            .find(|r| matches!(r.subject, Subject::Cost | Subject::Carbon(_)))
    {
        diags.push(
            Diagnostic::error(
                file,
                r.line,
                9,
                "E0307",
                format!("{} needs a price book", r.subject),
            )
            .with_hint("add: prices \"<book>.prices\""),
        );
    }
    diags.sort_by_key(|d| (d.line, d.col));
    (b, diags)
}
