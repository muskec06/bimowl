// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Pictures of the SVG drawings of bimowl, as PNG: for an agent to look at a sheet, which reads
//! an SVG file as text only. Filled areas, lines, dashes, patterns, clip paths and letters of our
//! own; the same bytes on every machine. Photographs in a sheet are left as a grey field.

mod deflate;
mod flat;
mod letters;
mod raster;
#[cfg(test)]
mod tests;

pub use deflate::deflate;

use bimowl_svg::path::Seg;
use bimowl_svg::style::Sheet;
use bimowl_svg::xml::{self, Node};
use bimowl_svg::{Matrix, ONE, Paint, State, base64, clip, font, placed, shape, times, view};
use flat::{Line, P, Pen, dashed, lines, stroke};
use raster::{Mask, fill};
use std::collections::HashMap;
use std::rc::Rc;

/// The longer side of a picture if none is asked for: what models look at without making it smaller.
pub const LONG: u32 = 1568;
/// The thinnest line, in points: thinner ones would be too pale to see.
const THIN: f64 = 0.55;
/// Points of a pattern for one of the picture, each way.
const FINE: f64 = 3.0;

/// A file, and what did not make it into it.
#[derive(Debug, Clone, PartialEq)]
pub struct Png {
    pub bytes: Vec<u8>,
    pub size: (u32, u32),
    /// Letters there is no drawing of, shown as `?`.
    pub missing: Vec<char>,
    /// Kinds of elements left out.
    pub skipped: Vec<String>,
}

/// Points of three colours.
struct Points {
    size: (i32, i32),
    rgb: Vec<[u8; 3]>,
    /// How much is painted, where the ground is to be seen (patterns).
    full: Vec<u8>,
}

impl Points {
    fn new(size: (i32, i32), ground: Option<[u8; 3]>) -> Points {
        let n = (size.0 * size.1) as usize;
        Points {
            size,
            rgb: vec![ground.unwrap_or([255; 3]); n],
            full: vec![if ground.is_some() { 255 } else { 0 }; n],
        }
    }

    /// Lays a colour over a point, `a` of 255.
    fn lay(&mut self, i: usize, rgb: [u8; 3], a: u32) {
        let under = u32::from(self.full[i]);
        let sum = a * 255 + under * (255 - a);
        if a == 0 || sum == 0 {
            return;
        }
        for (old, new) in self.rgb[i].iter_mut().zip(rgb) {
            let v = u32::from(new) * a * 255 + u32::from(*old) * under * (255 - a);
            *old = ((v + sum / 2) / sum) as u8;
        }
        self.full[i] = ((sum + 127) / 255) as u8;
    }
}

struct Tile {
    points: Points,
    /// From the picture to the points of the tile.
    back: Matrix,
}

struct Doc<'a> {
    root: &'a Node,
    sheet: &'a Sheet,
    /// Its patterns are not those of another drawing.
    number: usize,
}

#[derive(Default)]
struct Out {
    missing: Vec<char>,
    skipped: Vec<String>,
    tiles: HashMap<String, Option<Rc<Tile>>>,
    inner: usize,
}

/// Where one draws now.
struct Place<'a> {
    points: &'a mut Points,
    ctm: Matrix,
    clip: Option<Rc<Mask>>,
}

/// How much larger a move makes things.
fn scale(m: &Matrix) -> f64 {
    (m[0] * m[3] - m[1] * m[2]).abs().sqrt()
}

fn inverse(m: &Matrix) -> Option<Matrix> {
    let d = m[0] * m[3] - m[1] * m[2];
    if d.abs() < 1e-12 {
        return None;
    }
    let (a, b, c, e) = (m[3] / d, -m[1] / d, -m[2] / d, m[0] / d);
    Some([a, b, c, e, -(a * m[4] + c * m[5]), -(b * m[4] + e * m[5])])
}

fn opacity(v: f64) -> u32 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u32
}

impl Out {
    fn skip(&mut self, what: &str) {
        if !self.skipped.iter().any(|s| s == what) {
            self.skipped.push(what.to_string());
        }
    }

    /// Paints what `mask` covers.
    fn paint(&mut self, d: &Doc, to: &mut Place, mask: Option<Mask>, how: &Paint, cover: f64) {
        let mask = match (mask, &to.clip) {
            (Some(m), Some(c)) => m.within(c),
            (Some(m), None) => m,
            _ => return,
        };
        let cover = opacity(cover);
        let tile = match how {
            Paint::None => return,
            Paint::Rgb(_) => None,
            Paint::Pattern(id) => match self.tile(d, id, &to.ctm) {
                Some(t) => Some(t),
                None => return,
            },
        };
        let wide = to.points.size.0;
        for y in 0..mask.h {
            for x in 0..mask.w {
                let c = u32::from(mask.cover[(y * mask.w + x) as usize]);
                if c == 0 {
                    continue;
                }
                let a = (c * cover + 127) / 255;
                let (px, py) = (x + mask.x, y + mask.y);
                let at = (py * wide + px) as usize;
                match (&tile, how) {
                    (Some(t), _) => {
                        let (rgb, full) = t.at(px, py);
                        to.points.lay(at, rgb, (a * full + 127) / 255);
                    }
                    (None, Paint::Rgb(rgb)) => to.points.lay(at, *rgb, a),
                    _ => {}
                }
            }
        }
    }

    /// A pattern as it lies on the picture, one piece of it drawn finely.
    fn tile(&mut self, d: &Doc, id: &str, ctm: &Matrix) -> Option<Rc<Tile>> {
        let key = format!("{} {id} {ctm:?}", d.number);
        if let Some(t) = self.tiles.get(&key) {
            return t.clone();
        }
        let made = self.piece(d, id, ctm).map(Rc::new);
        self.tiles.insert(key, made.clone());
        made
    }

    fn piece(&mut self, d: &Doc, id: &str, ctm: &Matrix) -> Option<Tile> {
        let own = d.root.find(id)?;
        let base = match own.get("href") {
            Some(h) => d.root.find(h.trim_start_matches('#'))?,
            None => own,
        };
        let size = |w: &str| own.get(w).or(base.get(w)).and_then(xml::number);
        let (w, h) = (size("width")?, size("height")?);
        let turn = own.get("patternTransform").or(base.get("patternTransform"));
        let m = times(ctm, &turn.map_or(ONE, bimowl_svg::transform));
        let k = scale(&m) * FINE;
        let many = |v: f64| (v * k).round().clamp(1.0, 4000.0);
        let (nx, ny) = (many(w), many(h));
        let mut points = Points::new((nx as i32, ny as i32), None);
        let own = [nx / w, 0.0, 0.0, ny / h, 0.0, 0.0];
        let mut to = Place {
            points: &mut points,
            ctm: own,
            clip: None,
        };
        for n in &base.children {
            self.node(d, &mut vec![d.root, base], n, &State::new(), &mut to);
        }
        let back = times(&own, &inverse(&m)?);
        Some(Tile { points, back })
    }

    fn shape(&mut self, d: &Doc, to: &mut Place, st: &State, segs: &[Seg]) {
        let size = to.points.size;
        let all = lines(segs, &to.ctm, 0.1);
        if st.fill != Paint::None {
            let rings: Vec<Vec<P>> = all.iter().map(|l| l.at.clone()).collect();
            let mask = fill(&rings, st.even, size);
            self.paint(d, to, mask, &st.fill, st.cover.0);
        }
        if st.stroke != Paint::None && st.width > 0.0 {
            let k = scale(&to.ctm);
            let dash: Vec<f64> = st.dash.iter().map(|v| v * k).collect();
            let wide = (st.width * k).max(THIN);
            self.pen(d, to, &all, (&dash, wide, true), st);
        }
    }

    fn pen(
        &mut self,
        d: &Doc,
        to: &mut Place,
        all: &[Line],
        (dash, wide, sharp): (&[f64], f64, bool),
        st: &State,
    ) {
        let pen = Pen {
            half: wide / 2.0,
            cap: st.round.0,
            join: st.round.1,
            sharp,
        };
        let parts = all.iter().flat_map(|l| dashed(l, dash));
        let rings: Vec<Vec<P>> = parts.flat_map(|l| stroke(&l, pen)).collect();
        let mask = fill(&rings, false, to.points.size);
        self.paint(d, to, mask, &st.stroke, st.cover.1);
    }

    fn node<'a>(
        &mut self,
        d: &Doc<'a>,
        inside: &mut Vec<&'a Node>,
        n: &'a Node,
        parent: &State,
        to: &mut Place,
    ) {
        if bimowl_svg::unseen(n) {
            return;
        }
        let st = parent.of(d.sheet, inside, n);
        let kept = (to.ctm, to.clip.clone());
        if let Some(m) = n.get("transform") {
            to.ctm = times(&to.ctm, &bimowl_svg::transform(m));
        }
        if let Some(segs) = clip(d.root, n) {
            cut(to, &segs);
        }
        match n.tag.as_str() {
            "g" | "a" => {
                inside.push(n);
                for x in &n.children {
                    self.node(d, inside, x, &st, to);
                }
                inside.pop();
            }
            "text" => self.text(d, n, &st, to),
            "use" => {
                let id = n.get("href").or(n.get("xlink:href")).unwrap_or_default();
                let of = d.root.find(id.trim_start_matches('#'));
                match of.filter(|of| of.tag != "use") {
                    Some(of) => {
                        let by = [1.0, 0.0, 0.0, 1.0, n.number("x"), n.number("y")];
                        to.ctm = times(&to.ctm, &by);
                        self.node(d, &mut vec![d.root], of, &st, to);
                    }
                    None => self.skip("use"),
                }
            }
            "image" => self.image(d, n, to),
            other => match shape(d.root, n) {
                Some(segs) => self.shape(d, to, &st, &segs),
                None => self.skip(other),
            },
        }
        (to.ctm, to.clip) = kept;
    }

    /// A drawing in the drawing; a photograph is a grey field.
    fn image(&mut self, d: &Doc, n: &Node, to: &mut Place) {
        let data = n.get("href").and_then(|h| h.split_once(";base64,"));
        let text = data
            .and_then(|x| base64(x.1))
            .and_then(|b| String::from_utf8(b).ok());
        let root = text.and_then(|t| xml::parse(&t).ok());
        let Some(root) = root.filter(|r| view(r)[2] > 0.0 && view(r)[3] > 0.0) else {
            self.skip("photograph");
            let at = ["x", "y", "width", "height"].map(|k| n.number(k));
            let grey = State {
                fill: Paint::Rgb([224; 3]),
                ..State::new()
            };
            let field = bimowl_svg::path::rect((at[0], at[1], at[2], at[3]), 0.0);
            return self.shape(d, to, &grey, &field);
        };
        let sheet = Sheet::read(&root);
        let (m, [x, y, w, h]) = placed(n, view(&root));
        cut(to, &bimowl_svg::path::rect((x, y, w, h), 0.0));
        to.ctm = times(&to.ctm, &m);
        self.inner += 1;
        let own = Doc {
            root: &root,
            sheet: &sheet,
            number: self.inner,
        };
        for x in &root.children {
            self.node(&own, &mut vec![&root], x, &State::new(), to);
        }
    }

    fn text(&mut self, d: &Doc, n: &Node, st: &State, to: &mut Place) {
        let text = bimowl_svg::words(n);
        if text.is_empty() || st.fill == Paint::None {
            return;
        }
        let run = font::run(&text, st.bold, &mut self.missing);
        let x = n.number("x") - f64::from(run.width) / 1000.0 * st.size * st.side;
        // the middle between the highest and the lowest letter
        let y = n.number("y") + if st.central { st.size * 0.35 } else { 0.0 };
        let k = st.size / 100.0;
        let wide = |code: u8, bold: bool| f64::from(font::width(code, bold)) / 10.0;
        let mut all = Vec::new();
        let mut write = |code: u8, along: f64, up: f64, missing: &mut Vec<char>| {
            let plain = wide(code, false);
            let letter = letters::letter(code, plain).unwrap_or_else(|| {
                let c = char::from(code);
                if !missing.contains(&c) {
                    missing.push(c);
                }
                letters::letter(b'?', plain).unwrap_or_default()
            });
            // those of a bold text are wider
            let kx = k * wide(code, st.bold) / plain;
            let m = [kx, 0.0, 0.0, -k, x + along * k, y - up * k];
            let m = times(&to.ctm, &m);
            all.extend(letter.into_iter().map(|l| Line {
                at: l.at.iter().map(|p| flat::to(&m, *p)).collect(),
                closed: l.closed,
            }));
        };
        let mut along = 0.0;
        for code in &run.codes {
            write(*code, along, 0.0, &mut self.missing);
            along += wide(*code, st.bold);
        }
        for (code, along, up) in &run.marks {
            write(
                *code,
                f64::from(*along) / 10.0,
                f64::from(*up) / 10.0,
                &mut self.missing,
            );
        }
        let size = st.size * scale(&to.ctm);
        let wide = size * if st.bold { 0.12 } else { 0.085 };
        let ink = State {
            stroke: st.fill.clone(),
            round: (true, true),
            cover: (0.0, st.cover.0),
            ..State::new()
        };
        self.pen(d, to, &all, (&[], wide.max(0.7), false), &ink);
    }
}

/// From now on only what is in the path is seen.
fn cut(to: &mut Place, segs: &[Seg]) {
    let rings: Vec<Vec<P>> = lines(segs, &to.ctm, 0.1)
        .into_iter()
        .map(|l| l.at)
        .collect();
    let own = fill(&rings, false, to.points.size);
    let own = match (own, &to.clip) {
        (Some(m), Some(c)) => m.within(c),
        (Some(m), None) => m,
        (None, _) => Mask {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
            cover: Vec::new(),
        },
    };
    to.clip = Some(Rc::new(own));
}

impl Tile {
    /// The colour at a point of the picture, and how much of it is painted.
    fn at(&self, x: i32, y: i32) -> ([u8; 3], u32) {
        let (w, h) = self.points.size;
        let n = FINE as i32;
        let mut sum = [0u32; 3];
        let mut full = 0u32;
        for i in 0..n * n {
            let part = |k: i32| (f64::from(k) + 0.5) / FINE;
            let p = (f64::from(x) + part(i % n), f64::from(y) + part(i / n));
            let (u, v) = flat::to(&self.back, p);
            let (u, v) = (
                (u.floor() as i32).rem_euclid(w),
                (v.floor() as i32).rem_euclid(h),
            );
            let at = (v * w + u) as usize;
            let a = u32::from(self.points.full[at]);
            full += a;
            for (s, c) in sum.iter_mut().zip(self.points.rgb[at]) {
                *s += u32::from(c) * a;
            }
        }
        let most = (n * n) as u32;
        (
            sum.map(|s| (s / full.max(1)).min(255) as u8),
            (full + most / 2) / most,
        )
    }
}

/// A picture of a drawing, its longer side `long` points.
pub fn png(svg: &str, long: u32) -> Result<Png, String> {
    let (points, out) = drawn(svg, long)?;
    Ok(Png {
        bytes: file(&points),
        size: (points.size.0 as u32, points.size.1 as u32),
        missing: out.missing,
        skipped: out.skipped,
    })
}

fn drawn(svg: &str, long: u32) -> Result<(Points, Out), String> {
    let root = xml::parse(svg)?;
    let sheet = Sheet::read(&root);
    let [x, y, w, h] = view(&root);
    if w <= 0.0 || h <= 0.0 {
        return Err("a drawing without a size".into());
    }
    let k = f64::from(long) / w.max(h);
    let many = |v: f64| (v * k).round().max(1.0);
    let (nx, ny) = (many(w), many(h));
    let mut points = Points::new((nx as i32, ny as i32), Some([255; 3]));
    let mut out = Out::default();
    let doc = Doc {
        root: &root,
        sheet: &sheet,
        number: 0,
    };
    let mut to = Place {
        points: &mut points,
        ctm: [k, 0.0, 0.0, k, -x * k, -y * k],
        clip: None,
    };
    for n in &root.children {
        out.node(&doc, &mut vec![&root], n, &State::new(), &mut to);
    }
    Ok((points, out))
}

/// Checks of the parts of a PNG file.
fn crc(bytes: impl Iterator<Item = u8>) -> u32 {
    !bytes.fold(!0u32, |mut c, b| {
        c ^= u32::from(b);
        for _ in 0..8 {
            c = if c & 1 == 1 {
                c >> 1 ^ 0xedb8_8320
            } else {
                c >> 1
            };
        }
        c
    })
}

fn part(out: &mut Vec<u8>, name: &[u8; 4], data: &[u8]) {
    out.extend((data.len() as u32).to_be_bytes());
    out.extend(name);
    out.extend(data);
    let all = name.iter().chain(data).copied();
    out.extend(crc(all).to_be_bytes());
}

fn file(p: &Points) -> Vec<u8> {
    let (w, h) = (p.size.0 as usize, p.size.1 as usize);
    // a sheet without colours takes a third
    let grey = p.rgb.iter().all(|c| c[0] == c[1] && c[1] == c[2]);
    let each = if grey { 1 } else { 3 };
    let mut raw = Vec::with_capacity((w * each + 1) * h);
    for row in p.rgb.chunks(w) {
        raw.push(0);
        raw.extend(row.iter().flat_map(|c| c[..each].iter().copied()));
    }
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut head = Vec::new();
    head.extend((w as u32).to_be_bytes());
    head.extend((h as u32).to_be_bytes());
    head.extend([8, if grey { 0 } else { 2 }, 0, 0, 0]);
    part(&mut out, b"IHDR", &head);
    let mut data = vec![0x78, 0x01];
    data.extend(deflate(&raw));
    let (mut a, mut b) = (1u32, 0u32);
    // as many as fit before the sums run over
    for some in raw.chunks(5000) {
        for v in some {
            a += u32::from(*v);
            b += a;
        }
        (a, b) = (a % 65521, b % 65521);
    }
    data.extend((b << 16 | a).to_be_bytes());
    part(&mut out, b"IDAT", &data);
    part(&mut out, b"IEND", &[]);
    out
}
