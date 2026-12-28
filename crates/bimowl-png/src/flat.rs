// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Paths as straight lines, and lines with a width as outlines to fill.

use bimowl_core::math::Exact;
use bimowl_svg::Matrix;
use bimowl_svg::path::Seg;

pub type P = (f64, f64);

/// Points one after another, and whether the last leads back to the first.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub at: Vec<P>,
    pub closed: bool,
}

pub fn to(m: &Matrix, (x, y): P) -> P {
    (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5])
}

/// A path moved by `m`, no further than `off` from its curves.
pub fn lines(segs: &[Seg], m: &Matrix, off: f64) -> Vec<Line> {
    let mut out: Vec<Line> = Vec::new();
    let mut start = (0.0, 0.0);
    // a line may go on after a path was closed
    let mut open = false;
    for s in segs {
        if let Seg::Move(x, y) = s {
            start = to(m, (*x, *y));
            out.push(Line {
                at: vec![start],
                closed: false,
            });
            open = true;
            continue;
        }
        if !open {
            out.push(Line {
                at: vec![start],
                closed: false,
            });
            open = true;
        }
        let Some(line) = out.last_mut() else { continue };
        match s {
            Seg::Line(x, y) => line.at.push(to(m, (*x, *y))),
            Seg::Curve(v) => {
                let a = line.at[line.at.len() - 1];
                let [b, c, d] = [(v[0], v[1]), (v[2], v[3]), (v[4], v[5])].map(|q| to(m, q));
                let bend = |a: P, b: P, c: P| {
                    let (x, y) = (a.0 - 2.0 * b.0 + c.0, a.1 - 2.0 * b.1 + c.1);
                    (x * x + y * y).sqrt()
                };
                let most = bend(a, b, c).max(bend(b, c, d));
                let n = (most * 0.75 / off).sqrt().ceil().clamp(1.0, 200.0) as u32;
                for i in 1..=n {
                    let t = f64::from(i) / f64::from(n);
                    let u = 1.0 - t;
                    let k = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
                    let mix = |a, b, c, d| k[0] * a + k[1] * b + k[2] * c + k[3] * d;
                    line.at
                        .push((mix(a.0, b.0, c.0, d.0), mix(a.1, b.1, c.1, d.1)));
                }
            }
            Seg::Close => {
                line.closed = true;
                open = false;
            }
            Seg::Move(..) => {}
        }
    }
    out
}

/// The parts of a line that a dash draws.
pub fn dashed(line: &Line, dash: &[f64]) -> Vec<Line> {
    let whole: f64 = dash.iter().sum();
    if dash.is_empty() || whole <= 0.05 || dash.iter().any(|d| *d < 0.0) {
        return vec![line.clone()];
    }
    let mut at = line.at.clone();
    if line.closed {
        at.push(line.at[0]);
    }
    let mut out = Vec::new();
    let (mut k, mut left) = (0, dash[0]);
    let mut now = vec![at[0]];
    // one more length makes an odd list go on with a gap where it had a line
    let on = |k: usize| k.is_multiple_of(2);
    for w in at.windows(2) {
        let (a, b) = (w[0], w[1]);
        let long = ((b.0 - a.0) * (b.0 - a.0) + (b.1 - a.1) * (b.1 - a.1)).sqrt();
        let mut done = 0.0;
        while long - done > left {
            done += left;
            let t = done / long;
            let p = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            now.push(p);
            if on(k) {
                out.push(Line {
                    at: std::mem::take(&mut now),
                    closed: false,
                });
            }
            now = vec![p];
            k += 1;
            left = dash[k % dash.len()];
            if left <= 0.0 && out.len() > 100_000 {
                return out;
            }
        }
        left -= long - done;
        now.push(b);
    }
    if on(k) && now.len() > 1 {
        out.push(Line {
            at: now,
            closed: false,
        });
    }
    out
}

/// How a line ends and turns.
#[derive(Debug, Clone, Copy)]
pub struct Pen {
    /// Half its width.
    pub half: f64,
    pub cap: bool,
    pub join: bool,
    /// Thin upright and level lines go to the nearest row of points; letters would lose their shape.
    pub sharp: bool,
}

/// Turned one way, so that one over another fills and does not cut.
fn right(mut v: Vec<P>) -> Vec<P> {
    let next = v.iter().cycle().skip(1);
    let area: f64 = v.iter().zip(next).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum();
    if area < 0.0 {
        v.reverse();
    }
    v
}

fn disc((x, y): P, r: f64) -> Vec<P> {
    let n = (r * 4.0).ceil().clamp(8.0, 48.0) as u32;
    let turn = std::f64::consts::TAU / f64::from(n);
    let each = (0..n).map(|i| {
        let (s, c) = (turn * f64::from(i)).sine_cosine();
        (x + r * c, y + r * s)
    });
    right(each.collect())
}

/// What a line covers, in pieces that lie over each other.
pub fn stroke(line: &Line, pen: Pen) -> Vec<Vec<P>> {
    let r = pen.half;
    let mut at: Vec<P> = Vec::with_capacity(line.at.len() + 1);
    for p in &line.at {
        let far = |q: &P| (p.0 - q.0).abs() + (p.1 - q.1).abs() > 1e-6;
        if at.last().is_none_or(far) {
            at.push(*p);
        }
    }
    if line.closed && at.len() > 1 {
        let far = (at[0].0 - at[at.len() - 1].0).abs() + (at[0].1 - at[at.len() - 1].1).abs();
        if far > 1e-6 {
            at.push(at[0]);
        }
    }
    if at.len() < 2 {
        return if pen.cap {
            vec![disc(at[0], r)]
        } else {
            Vec::new()
        };
    }
    let thin = r <= 0.9;
    let n = at.len() - 1;
    let mut out = Vec::with_capacity(n * 2);
    let way: Vec<P> = at
        .windows(2)
        .map(|w| {
            let (x, y) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
            let l = (x * x + y * y).sqrt();
            (x / l, y / l)
        })
        .collect();
    for i in 0..n {
        let (mut a, mut b, u) = (at[i], at[i + 1], way[i]);
        // a thin line is as sharp as it can be if its middle is that of a row of points
        if thin && pen.sharp {
            if u.1.abs() < 1e-9 {
                (a.1, b.1) = (a.1.floor() + 0.5, a.1.floor() + 0.5);
            } else if u.0.abs() < 1e-9 {
                (a.0, b.0) = (a.0.floor() + 0.5, a.0.floor() + 0.5);
            }
        }
        let (first, last) = (i == 0 && !line.closed, i + 1 == n && !line.closed);
        // in letters nothing sticks out where a curve goes on
        let more = |end: bool| match (thin, end) {
            (true, true) if pen.cap => r,
            (true, false) if pen.sharp => r,
            _ => 0.0,
        };
        let (s, e) = (more(first), more(last));
        a = (a.0 - u.0 * s, a.1 - u.1 * s);
        b = (b.0 + u.0 * e, b.1 + u.1 * e);
        let (nx, ny) = (-u.1 * r, u.0 * r);
        out.push(right(vec![
            (a.0 + nx, a.1 + ny),
            (b.0 + nx, b.1 + ny),
            (b.0 - nx, b.1 - ny),
            (a.0 - nx, a.1 - ny),
        ]));
        if thin {
            continue;
        }
        if first && pen.cap {
            out.push(disc(at[0], r));
        }
        if last {
            if pen.cap {
                out.push(disc(at[n], r));
            }
            continue;
        }
        let (p, v) = (at[i + 1], way[(i + 1) % n]);
        if pen.join {
            out.push(disc(p, r));
            continue;
        }
        // the outer side of the turn, to a point unless it is too sharp
        let turn = u.0 * v.1 - u.1 * v.0;
        let side = if turn > 0.0 { -r } else { r };
        let (c, d) = (
            (p.0 - u.1 * side, p.1 + u.0 * side),
            (p.0 - v.1 * side, p.1 + v.0 * side),
        );
        let mut corner = vec![p, c];
        let cos = u.0 * v.0 + u.1 * v.1;
        // a miter is 1 / sin(half the angle) long: four at most
        if 2.0 / (1.0 + cos).max(1e-9) <= 16.0 {
            let m = ((c.0 + d.0) / 2.0 - p.0, (c.1 + d.1) / 2.0 - p.1);
            let l2 = m.0 * m.0 + m.1 * m.1;
            corner.push((p.0 + m.0 * r * r / l2, p.1 + m.1 * r * r / l2));
        }
        corner.push(d);
        out.push(right(corner));
    }
    out
}
