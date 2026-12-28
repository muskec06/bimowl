// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Paths of SVG as lines and cubic curves.

use bimowl_core::math::Exact;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Seg {
    Move(f64, f64),
    Line(f64, f64),
    Curve([f64; 6]),
    Close,
}

struct Words<'a> {
    s: &'a [u8],
    i: usize,
}

impl Words<'_> {
    fn gap(&mut self) {
        while self
            .s
            .get(self.i)
            .is_some_and(|c| c.is_ascii_whitespace() || *c == b',')
        {
            self.i += 1;
        }
    }

    fn letter(&mut self) -> Option<u8> {
        self.gap();
        let c = *self.s.get(self.i)?;
        c.is_ascii_alphabetic().then(|| {
            self.i += 1;
            c
        })
    }

    fn number(&mut self) -> Option<f64> {
        self.gap();
        let from = self.i;
        let mut dot = false;
        while let Some(c) = self.s.get(self.i) {
            let first = self.i == from;
            let after = !first && matches!(self.s[self.i - 1], b'e' | b'E');
            match c {
                b'+' | b'-' if first || after => {}
                b'.' if !dot => dot = true,
                b'0'..=b'9' => {}
                b'e' | b'E' if !first => dot = true,
                _ => break,
            }
            self.i += 1;
        }
        std::str::from_utf8(&self.s[from..self.i])
            .ok()?
            .parse()
            .ok()
    }

    /// A flag of an arc may stand without a gap.
    fn flag(&mut self) -> Option<bool> {
        self.gap();
        let c = *self.s.get(self.i)?;
        self.i += 1;
        Some(c == b'1')
    }
}

/// The parts of a path up to the first word that is none.
pub fn path(d: &str) -> Vec<Seg> {
    let mut w = Words {
        s: d.as_bytes(),
        i: 0,
    };
    let mut out = Vec::new();
    let (mut x, mut y) = (0.0, 0.0);
    let (mut sx, mut sy) = (0.0, 0.0);
    // the last control point, for S and T
    let mut last: Option<(u8, f64, f64)> = None;
    let mut command = 0u8;
    loop {
        match w.letter() {
            Some(c) => command = c,
            None if w.i >= w.s.len() || command == 0 => break,
            // more points without a letter: lines after a move
            None => {
                command = match command {
                    b'M' => b'L',
                    b'm' => b'l',
                    b'Z' | b'z' => break,
                    c => c,
                }
            }
        }
        let (bx, by) = if command.is_ascii_lowercase() {
            (x, y)
        } else {
            (0.0, 0.0)
        };
        let kind = command.to_ascii_uppercase();
        let done = step(
            &mut w,
            &mut out,
            kind,
            (bx, by),
            (&mut x, &mut y),
            &mut last,
        );
        if done.is_none() {
            break;
        }
        match kind {
            b'M' => (sx, sy) = (x, y),
            b'Z' => (x, y) = (sx, sy),
            _ => {}
        }
    }
    out
}

fn step(
    w: &mut Words,
    out: &mut Vec<Seg>,
    kind: u8,
    (bx, by): (f64, f64),
    (x, y): (&mut f64, &mut f64),
    last: &mut Option<(u8, f64, f64)>,
) -> Option<()> {
    let from = (*x, *y);
    let mirrored = |kinds: &[u8]| match *last {
        Some((k, cx, cy)) if kinds.contains(&k) => (2.0 * from.0 - cx, 2.0 * from.1 - cy),
        _ => from,
    };
    let mut now = None;
    match kind {
        b'M' | b'L' => {
            (*x, *y) = (bx + w.number()?, by + w.number()?);
            out.push(if kind == b'M' {
                Seg::Move(*x, *y)
            } else {
                Seg::Line(*x, *y)
            });
        }
        b'H' => {
            *x = bx + w.number()?;
            out.push(Seg::Line(*x, *y));
        }
        b'V' => {
            *y = by + w.number()?;
            out.push(Seg::Line(*x, *y));
        }
        b'C' | b'S' => {
            let a = match kind {
                b'C' => (bx + w.number()?, by + w.number()?),
                _ => mirrored(b"CS"),
            };
            let b = (bx + w.number()?, by + w.number()?);
            (*x, *y) = (bx + w.number()?, by + w.number()?);
            out.push(Seg::Curve([a.0, a.1, b.0, b.1, *x, *y]));
            now = Some((kind, b.0, b.1));
        }
        b'Q' | b'T' => {
            let q = match kind {
                b'Q' => (bx + w.number()?, by + w.number()?),
                _ => mirrored(b"QT"),
            };
            (*x, *y) = (bx + w.number()?, by + w.number()?);
            let to = |a: f64, b: f64| a + (b - a) * 2.0 / 3.0;
            let (a, b) = (
                (to(from.0, q.0), to(from.1, q.1)),
                (to(*x, q.0), to(*y, q.1)),
            );
            out.push(Seg::Curve([a.0, a.1, b.0, b.1, *x, *y]));
            now = Some((kind, q.0, q.1));
        }
        b'A' => {
            let r = (w.number()?, w.number()?);
            let turn = w.number()?;
            let (large, sweep) = (w.flag()?, w.flag()?);
            (*x, *y) = (bx + w.number()?, by + w.number()?);
            arc(out, from, r, turn, (large, sweep), (*x, *y));
        }
        b'Z' => out.push(Seg::Close),
        _ => return None,
    }
    *last = now;
    Some(())
}

/// An arc as SVG writes it (appendix B.2.4 of the standard), in curves of at most a quarter.
fn arc(
    out: &mut Vec<Seg>,
    a: (f64, f64),
    (rx, ry): (f64, f64),
    turn: f64,
    (large, sweep): (bool, bool),
    b: (f64, f64),
) {
    let (mut rx, mut ry) = (rx.abs(), ry.abs());
    if rx < 1e-9 || ry < 1e-9 {
        out.push(Seg::Line(b.0, b.1));
        return;
    }
    if (a.0 - b.0).abs() + (a.1 - b.1).abs() < 1e-9 {
        return;
    }
    let (s, c) = turn.to_radians().sine_cosine();
    let (dx, dy) = ((a.0 - b.0) / 2.0, (a.1 - b.1) / 2.0);
    let (px, py) = (c * dx + s * dy, c * dy - s * dx);
    let over = (px / rx).powi(2) + (py / ry).powi(2);
    if over > 1.0 {
        rx *= over.sqrt();
        ry *= over.sqrt();
    }
    let (r2, q2) = (rx * rx * py * py, ry * ry * px * px);
    let k = ((rx * rx * ry * ry - r2 - q2) / (r2 + q2)).max(0.0).sqrt();
    let k = if large == sweep { -k } else { k };
    let (ux, uy) = (k * rx * py / ry, -k * ry * px / rx);
    let mid = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let (cx, cy) = (c * ux - s * uy + mid.0, s * ux + c * uy + mid.1);
    let from = ((py - uy) / ry).arctangent2((px - ux) / rx);
    let to = ((-py - uy) / ry).arctangent2((-px - ux) / rx);
    let full = std::f64::consts::TAU;
    let mut sum = to - from;
    if sweep && sum < 0.0 {
        sum += full;
    } else if !sweep && sum > 0.0 {
        sum -= full;
    }
    let n = (sum.abs() / (full / 4.0) - 1e-9).ceil().max(1.0);
    let part = sum / n;
    // 4/3 tan(part / 4)
    let (hs, hc) = (part / 4.0).sine_cosine();
    let h = 4.0 / 3.0 * hs / hc;
    let at = |u: f64, v: f64| (cx + rx * u * c - ry * v * s, cy + rx * u * s + ry * v * c);
    for i in 0..n as usize {
        let (s0, c0) = (from + part * i as f64).sine_cosine();
        let (s1, c1) = (from + part * (i + 1) as f64).sine_cosine();
        let p = at(c0 - h * s0, s0 + h * c0);
        let q = at(c1 + h * s1, s1 - h * c1);
        let end = if i + 1 == n as usize { b } else { at(c1, s1) };
        out.push(Seg::Curve([p.0, p.1, q.0, q.1, end.0, end.1]));
    }
}

/// A box, its corners round by `r`.
pub fn rect((x, y, w, h): (f64, f64, f64, f64), r: f64) -> Vec<Seg> {
    let r = r.min(w / 2.0).min(h / 2.0);
    if r <= 0.0 {
        let to = [(x + w, y), (x + w, y + h), (x, y + h)].map(|q| Seg::Line(q.0, q.1));
        return [&[Seg::Move(x, y)][..], &to, &[Seg::Close]].concat();
    }
    let (a, b) = (x + w, y + h);
    path(&format!(
        "M{},{y}H{}A{r},{r} 0 0 1 {a},{}V{}A{r},{r} 0 0 1 {},{b}H{}A{r},{r} 0 0 1 {x},{}V{}A{r},{r} 0 0 1 {},{y}Z",
        x + r,
        a - r,
        y + r,
        b - r,
        a - r,
        x + r,
        b - r,
        y + r,
        x + r
    ))
}

pub fn oval((x, y): (f64, f64), (a, b): (f64, f64)) -> Vec<Seg> {
    path(&format!(
        "M{},{y}A{a},{b} 0 1 1 {},{y}A{a},{b} 0 1 1 {},{y}Z",
        x - a,
        x + a,
        x - a
    ))
}

/// `points` of a polygon or polyline.
pub fn points(s: &str, close: bool) -> Vec<Seg> {
    let mut w = Words {
        s: s.as_bytes(),
        i: 0,
    };
    let mut out = Vec::new();
    while let (Some(x), Some(y)) = (w.number(), w.number()) {
        out.push(if out.is_empty() {
            Seg::Move(x, y)
        } else {
            Seg::Line(x, y)
        });
    }
    if close && !out.is_empty() {
        out.push(Seg::Close);
    }
    out
}
