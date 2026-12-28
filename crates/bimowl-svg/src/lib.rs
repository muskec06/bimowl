// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Reads the part of SVG that our own drawings use (and the plain marks of offices): what the
//! writers of PDF and of pictures have in common. Paths and simple shapes, rules by tag and class,
//! moves, clip paths, and the letters of Helvetica with their widths.

pub mod font;
pub mod path;
pub mod style;
pub mod xml;

use bimowl_core::math::Exact;
use path::Seg;
use style::Sheet;
use xml::Node;

pub type Matrix = [f64; 6];
pub const ONE: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// First `b`, then `a`.
pub fn times(a: &Matrix, b: &Matrix) -> Matrix {
    [
        a[0] * b[0] + a[2] * b[1],
        a[1] * b[0] + a[3] * b[1],
        a[0] * b[2] + a[2] * b[3],
        a[1] * b[2] + a[3] * b[3],
        a[0] * b[4] + a[2] * b[5] + a[4],
        a[1] * b[4] + a[3] * b[5] + a[5],
    ]
}

#[derive(Debug, Clone, PartialEq)]
pub enum Paint {
    None,
    Rgb([u8; 3]),
    Pattern(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct State {
    pub fill: Paint,
    pub stroke: Paint,
    pub width: f64,
    pub dash: Vec<f64>,
    pub round: (bool, bool),
    pub cover: (f64, f64),
    pub even: bool,
    pub size: f64,
    pub bold: bool,
    /// 0 start, 0.5 middle, 1 end.
    pub side: f64,
    pub central: bool,
}

impl Default for State {
    fn default() -> State {
        State::new()
    }
}

impl State {
    /// Of a node inside others: what it takes over, then its own, its class and its `style`.
    pub fn of(&self, sheet: &Sheet, inside: &[&Node], n: &Node) -> State {
        let mut st = self.clone();
        for (k, v) in &n.attrs {
            st.set(k, v);
        }
        for (k, v) in sheet.of(inside, n) {
            st.set(k, v);
        }
        for (k, v) in style::pairs(n.get("style").unwrap_or_default()) {
            st.set(&k, &v);
        }
        st
    }

    pub fn new() -> State {
        State {
            fill: Paint::Rgb([0; 3]),
            stroke: Paint::None,
            width: 1.0,
            dash: Vec::new(),
            round: (false, false),
            cover: (1.0, 1.0),
            even: false,
            size: 16.0,
            bold: false,
            side: 0.0,
            central: false,
        }
    }

    pub fn set(&mut self, name: &str, value: &str) {
        let v = value.trim();
        let n = xml::number(v);
        match name {
            "fill" => self.fill = paint(v).unwrap_or(self.fill.clone()),
            "stroke" => self.stroke = paint(v).unwrap_or(self.stroke.clone()),
            "stroke-width" => self.width = n.unwrap_or(self.width),
            "stroke-dasharray" => {
                let all = v.split([' ', ',']).filter_map(xml::number);
                self.dash = all.collect();
            }
            "stroke-linecap" => self.round.0 = v == "round",
            "stroke-linejoin" => self.round.1 = v == "round",
            "fill-opacity" => self.cover.0 = n.unwrap_or(1.0),
            "stroke-opacity" => self.cover.1 = n.unwrap_or(1.0),
            "fill-rule" => self.even = v == "evenodd",
            "font-size" => self.size = n.unwrap_or(self.size),
            "font-weight" => self.bold = v == "bold" || n.is_some_and(|n| n >= 600.0),
            "text-anchor" => {
                self.side = match v {
                    "middle" => 0.5,
                    "end" => 1.0,
                    _ => 0.0,
                }
            }
            "dominant-baseline" => self.central = v == "central" || v == "middle",
            _ => {}
        }
    }
}

pub fn paint(v: &str) -> Option<Paint> {
    if let Some(id) = v.strip_prefix("url(#") {
        return Some(Paint::Pattern(id.trim_end_matches(')').to_string()));
    }
    if let Some(h) = v.strip_prefix('#') {
        let long: String = match h.len() {
            3 => h.chars().flat_map(|c| [c, c]).collect(),
            _ => h.to_string(),
        };
        let part = |i: usize| u8::from_str_radix(long.get(i..i + 2)?, 16).ok();
        return Some(Paint::Rgb([part(0)?, part(2)?, part(4)?]));
    }
    match v {
        "none" | "transparent" => Some(Paint::None),
        "black" => Some(Paint::Rgb([0; 3])),
        "white" => Some(Paint::Rgb([255; 3])),
        _ => None,
    }
}

pub fn transform(s: &str) -> Matrix {
    let mut m = ONE;
    let mut rest = s;
    while let Some((name, more)) = rest.split_once('(') {
        let Some((inner, after)) = more.split_once(')') else {
            break;
        };
        let v: Vec<f64> = (inner.split([' ', ',']))
            .filter(|w| !w.is_empty())
            .filter_map(xml::number)
            .collect();
        let at = |i: usize| v.get(i).copied().unwrap_or(0.0);
        let one = match name.trim().trim_start_matches(',').trim() {
            "matrix" => [at(0), at(1), at(2), at(3), at(4), at(5)],
            "translate" => [1.0, 0.0, 0.0, 1.0, at(0), at(1)],
            "scale" => [
                at(0),
                0.0,
                0.0,
                v.get(1).copied().unwrap_or(at(0)),
                0.0,
                0.0,
            ],
            "rotate" => {
                let (s, c) = at(0).to_radians().sine_cosine();
                let turn = [c, s, -s, c, 0.0, 0.0];
                let back = [1.0, 0.0, 0.0, 1.0, -at(1), -at(2)];
                times(&[1.0, 0.0, 0.0, 1.0, at(1), at(2)], &times(&turn, &back))
            }
            _ => ONE,
        };
        m = times(&m, &one);
        rest = after;
    }
    m
}

/// How the box `[x, y, w, h]` comes to lie in the place of an image, and what cuts it.
pub fn placed(n: &Node, [x, y, w, h]: [f64; 4]) -> (Matrix, [f64; 4]) {
    let at = ["x", "y", "width", "height"].map(|k| n.number(k));
    let how = n.get("preserveAspectRatio").unwrap_or_default();
    let (a, b) = (at[2] / w, at[3] / h);
    let full = how.ends_with("slice");
    let k = if full { a.max(b) } else { a.min(b) };
    let (dx, dy) = ((at[2] - w * k) / 2.0, (at[3] - h * k) / 2.0);
    // what lies outside the picture is not seen, nor outside its place
    let all = [at[0] + dx, at[1] + dy, w * k, h * k];
    (
        [k, 0.0, 0.0, k, at[0] + dx - x * k, at[1] + dy - y * k],
        if full { at } else { all },
    )
}

/// Left, top, width and height of what a drawing shows.
pub fn view(root: &Node) -> [f64; 4] {
    let v: Vec<f64> = (root.get("viewBox").unwrap_or_default().split([' ', ',']))
        .filter_map(xml::number)
        .collect();
    match v[..] {
        [x, y, w, h] => [x, y, w, h],
        _ => [0.0, 0.0, root.number("width"), root.number("height")],
    }
}

/// What is kept to be used by name, or is not drawn at all.
pub fn unseen(n: &Node) -> bool {
    [
        "defs", "style", "title", "desc", "metadata", "clipPath", "pattern", "filter", "symbol",
    ]
    .contains(&n.tag.as_str())
}

/// The clip path of a node.
pub fn clip(root: &Node, n: &Node) -> Option<Vec<Seg>> {
    let id = n.get("clip-path")?.strip_prefix("url(#")?;
    let of = root.find(id.trim_end_matches(')'))?;
    let d = of.children.iter().filter_map(|p| p.get("d"));
    Some(d.flat_map(path::path).collect())
}

/// The outline of a path or a simple shape.
pub fn shape(root: &Node, n: &Node) -> Option<Vec<Seg>> {
    let v = |w: &str| n.number(w);
    Some(match n.tag.as_str() {
        "path" => path::path(n.get("d").unwrap_or_default()),
        "rect" => {
            // `100%` of the drawing
            let all = view(root);
            let part = |w: &str, of: f64| match n.get(w) {
                Some(x) if x.ends_with('%') => v(w) / 100.0 * of,
                _ => v(w),
            };
            let size = (part("width", all[2]), part("height", all[3]));
            path::rect((v("x"), v("y"), size.0, size.1), v("rx"))
        }
        "circle" => path::oval((v("cx"), v("cy")), (v("r"), v("r"))),
        "ellipse" => path::oval((v("cx"), v("cy")), (v("rx"), v("ry"))),
        "line" => vec![Seg::Move(v("x1"), v("y1")), Seg::Line(v("x2"), v("y2"))],
        "polygon" => path::points(n.get("points").unwrap_or_default(), true),
        "polyline" => path::points(n.get("points").unwrap_or_default(), false),
        _ => return None,
    })
}

/// What a text says.
pub fn words(n: &Node) -> String {
    let more = n.children.iter().filter(|t| t.tag == "tspan");
    let all = more.map(|t| t.text.trim());
    n.text.trim().to_string() + &all.collect::<String>()
}

pub fn base64(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() / 4 * 3);
    let (mut bits, mut n) = (0u32, 0);
    for b in s.bytes().filter(|b| *b != b'=' && !b.is_ascii_whitespace()) {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        bits = bits << 6 | u32::from(v);
        n += 6;
        if n >= 8 {
            n -= 8;
            out.push((bits >> n) as u8);
            bits &= (1 << n) - 1;
        }
    }
    Some(out)
}
