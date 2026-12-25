// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! PDF sheets out of the SVG drawings of bimowl: one page for each, as large as the paper of the
//! sheet, everything as vectors, patterns and symbols kept once. The same bytes each time.
//!
//! It reads the part of SVG that our own writers use (and the plain marks of offices): paths and
//! simple shapes, groups, `use`, patterns, clip paths, texts, pictures, rules by tag and
//! class. A blurred shadow is drawn as a plain one. What it does not know it leaves out and tells.

mod font;
mod path;
pub mod picture;
mod style;
#[cfg(test)]
mod tests;
mod xml;

use bimowl_core::math::Exact;
use path::Seg;
use std::fmt::Write as _;
use style::Sheet;
use xml::Node;

type Matrix = [f64; 6];
const ONE: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// First `b`, then `a`.
fn times(a: &Matrix, b: &Matrix) -> Matrix {
    [
        a[0] * b[0] + a[2] * b[1],
        a[1] * b[0] + a[3] * b[1],
        a[0] * b[2] + a[2] * b[3],
        a[1] * b[2] + a[3] * b[3],
        a[0] * b[4] + a[2] * b[5] + a[4],
        a[1] * b[4] + a[3] * b[5] + a[5],
    ]
}

/// A file, and what did not make it into it.
#[derive(Debug, Clone, PartialEq)]
pub struct Pdf {
    pub bytes: Vec<u8>,
    /// Letters the font lacks, written as `?`.
    pub missing: Vec<char>,
    /// Kinds of elements left out.
    pub skipped: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
enum Paint {
    None,
    Rgb([u8; 3]),
    Pattern(String),
}

#[derive(Debug, Clone, PartialEq)]
struct State {
    fill: Paint,
    stroke: Paint,
    width: f64,
    dash: Vec<f64>,
    round: (bool, bool),
    cover: (f64, f64),
    even: bool,
    size: f64,
    bold: bool,
    /// 0 start, 0.5 middle, 1 end.
    side: f64,
    central: bool,
}

impl State {
    fn new() -> State {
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

    fn set(&mut self, name: &str, value: &str) {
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

fn paint(v: &str) -> Option<Paint> {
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

/// Four decimals, without zeros at the end.
fn f(v: f64) -> String {
    digits(v, 4)
}

fn digits(v: f64, n: usize) -> String {
    let s = format!("{v:.n$}");
    let s = match s.contains('.') {
        true => s.trim_end_matches('0').trim_end_matches('.'),
        false => &s,
    };
    if s == "-0" { "0".into() } else { s.to_string() }
}

fn matrix(m: &Matrix) -> String {
    let all: Vec<String> = m.iter().map(|v| digits(*v, 6)).collect();
    all.join(" ")
}

fn transform(s: &str) -> Matrix {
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

/// A stream of drawing, and what is set in it.
struct Canvas {
    s: String,
    now: Option<State>,
    /// Pattern shown as the fill now.
    tile: Option<usize>,
}

impl Canvas {
    fn new() -> Canvas {
        Canvas {
            s: String::new(),
            now: None,
            tile: None,
        }
    }

    fn within(&mut self, start: &str, draw: impl FnOnce(&mut Canvas)) {
        let kept = (self.now.clone(), self.tile);
        let _ = writeln!(self.s, "q {start}");
        draw(self);
        self.s.push_str("Q\n");
        (self.now, self.tile) = kept;
    }
}

struct Doc<'a> {
    root: &'a Node,
    sheet: &'a Sheet,
    /// Patterns and symbols of another sheet are not those of this one, though their names are.
    page: usize,
}

#[derive(Default)]
struct Out {
    /// Opacities in thousandths, of fills and strokes.
    covers: Vec<(u32, u32)>,
    /// Key, then the object without its number.
    tiles: Vec<(String, String)>,
    forms: Vec<(String, String)>,
    pictures: Vec<picture::Picture>,
    missing: Vec<char>,
    skipped: Vec<String>,
    /// Drawings inside drawings: each has names of its own.
    inner: usize,
}

fn stream(more: &str, content: &str) -> String {
    let head = format!("<<{more}/Length {}>>", content.len());
    format!("{head}\nstream\n{content}\nendstream")
}

impl Out {
    fn cover(&mut self, c: (f64, f64)) -> usize {
        let key = |v: f64| (v.clamp(0.0, 1.0) * 1000.0).round() as u32;
        let key = (key(c.0), key(c.1));
        let at = self.covers.iter().position(|k| *k == key);
        at.unwrap_or_else(|| {
            self.covers.push(key);
            self.covers.len() - 1
        })
    }

    /// Writes what differs from what is set.
    fn state(&mut self, d: &Doc, c: &mut Canvas, want: &State, ctm: &Matrix) {
        let now = c.now.clone();
        let differs = |same: &dyn Fn(&State) -> bool| now.as_ref().is_none_or(|n| !same(n));
        let rgb = |v: &[u8; 3]| {
            let v = v.map(|x| digits(f64::from(x) / 255.0, 3));
            v.join(" ")
        };
        match &want.fill {
            Paint::Rgb(v) if differs(&|n| n.fill == want.fill) => {
                let _ = write!(c.s, "{} rg ", rgb(v));
            }
            Paint::Pattern(id) => {
                let tile = self.tile(d, id, ctm);
                if let Some(k) =
                    tile.filter(|t| c.tile != Some(*t) || differs(&|n| n.fill == want.fill))
                {
                    let _ = write!(c.s, "/Pattern cs /T{k} scn ");
                    c.tile = Some(k);
                }
            }
            _ => {}
        }
        if let Paint::Rgb(v) = &want.stroke {
            if differs(&|n| n.stroke == want.stroke) {
                let _ = write!(c.s, "{} RG ", rgb(v));
            }
            if differs(&|n| n.width == want.width) {
                let _ = write!(c.s, "{} w ", f(want.width));
            }
            if differs(&|n| n.dash == want.dash) {
                let v: Vec<String> = want.dash.iter().map(|v| f(*v)).collect();
                let _ = write!(c.s, "[{}] 0 d ", v.join(" "));
            }
            if differs(&|n| n.round == want.round) {
                let (cap, join) = want.round;
                let _ = write!(c.s, "{} J {} j ", u8::from(cap), u8::from(join));
            }
        }
        if now.as_ref().map_or((1.0, 1.0), |n| n.cover) != want.cover {
            let k = self.cover(want.cover);
            let _ = write!(c.s, "/G{k} gs ");
        }
        // what was not written is still as it was
        let mut set = want.clone();
        if let Some(n) = now {
            if want.fill == Paint::None {
                set.fill = n.fill;
            }
            if want.stroke == Paint::None {
                (set.stroke, set.width, set.dash, set.round) = (n.stroke, n.width, n.dash, n.round);
            }
        } else if want.stroke == Paint::None {
            set.width = -1.0;
            set.dash = vec![-1.0];
        }
        c.now = Some(set);
    }

    /// A pattern as it lies on the page.
    fn tile(&mut self, d: &Doc, id: &str, ctm: &Matrix) -> Option<usize> {
        let own = d.root.find(id)?;
        let base = match own.get("href") {
            Some(h) => d.root.find(h.trim_start_matches('#'))?,
            None => own,
        };
        let size = |w: &str| own.get(w).or(base.get(w)).and_then(xml::number);
        let (w, h) = (size("width")?, size("height")?);
        let turn = own.get("patternTransform").or(base.get("patternTransform"));
        let m = times(ctm, &turn.map_or(ONE, transform));
        let key = format!("{} {id} {}", d.page, matrix(&m));
        if let Some(k) = self.tiles.iter().position(|t| t.0 == key) {
            return Some(k);
        }
        let mut c = Canvas::new();
        for n in &base.children {
            self.node(d, &mut vec![d.root, base], n, &State::new(), &ONE, &mut c);
        }
        let more = format!(
            "/Type/Pattern/PatternType 1/PaintType 1/TilingType 1/BBox[0 0 {0} {1}]/XStep {0}/YStep {1}/Matrix[{2}]/Resources 8 0 R",
            f(w),
            f(h),
            matrix(&m)
        );
        self.tiles.push((key, stream(&more, &c.s)));
        Some(self.tiles.len() - 1)
    }

    fn shape(&mut self, d: &Doc, c: &mut Canvas, st: &State, ctm: &Matrix, segs: &[Seg]) {
        let fills = match &st.fill {
            Paint::None => false,
            Paint::Rgb(_) => true,
            Paint::Pattern(id) => d.root.find(id).is_some(),
        };
        let lines = matches!(st.stroke, Paint::Rgb(_)) && st.width > 0.0;
        if segs.is_empty() || !fills && !lines {
            return;
        }
        self.state(d, c, st, ctm);
        trace(&mut c.s, segs);
        c.s.push_str(match (fills, lines, st.even) {
            (true, true, false) => "B\n",
            (true, true, true) => "B*\n",
            (true, false, false) => "f\n",
            (true, false, true) => "f*\n",
            _ => "S\n",
        });
    }

    fn node<'a>(
        &mut self,
        d: &Doc<'a>,
        inside: &mut Vec<&'a Node>,
        n: &'a Node,
        parent: &State,
        ctm: &Matrix,
        c: &mut Canvas,
    ) {
        if matches!(
            n.tag.as_str(),
            "defs"
                | "style"
                | "title"
                | "desc"
                | "metadata"
                | "clipPath"
                | "pattern"
                | "filter"
                | "symbol"
        ) {
            return;
        }
        let mut st = parent.clone();
        for (k, v) in &n.attrs {
            st.set(k, v);
        }
        for (k, v) in d.sheet.of(inside, n) {
            st.set(k, v);
        }
        for (k, v) in style::pairs(n.get("style").unwrap_or_default()) {
            st.set(&k, &v);
        }
        // moved, or cut: a frame of its own
        let moved = n.get("transform").map(transform);
        let cut = n.get("clip-path").and_then(|v| {
            let id = v.strip_prefix("url(#")?.trim_end_matches(')');
            let of = d.root.find(id)?;
            let d = of.children.iter().filter_map(|p| p.get("d"));
            Some(d.flat_map(path::path).collect::<Vec<Seg>>())
        });
        if moved.is_none() && cut.is_none() {
            return self.inner(d, inside, n, &st, ctm, c);
        }
        let ctm = moved.map_or(*ctm, |m| times(ctm, &m));
        let mut start = moved.map_or(String::new(), |m| format!("{} cm ", matrix(&m)));
        if let Some(segs) = cut {
            trace(&mut start, &segs);
            start += "W n";
        }
        c.within(&start, |c| self.inner(d, inside, n, &st, &ctm, c));
    }

    fn inner<'a>(
        &mut self,
        d: &Doc<'a>,
        inside: &mut Vec<&'a Node>,
        n: &'a Node,
        st: &State,
        ctm: &Matrix,
        c: &mut Canvas,
    ) {
        let v = |w: &str| n.number(w);
        let segs = match n.tag.as_str() {
            "g" | "a" => {
                inside.push(n);
                for x in &n.children {
                    self.node(d, inside, x, st, ctm, c);
                }
                inside.pop();
                return;
            }
            "text" => return self.text(d, n, st, ctm, c),
            "use" => return self.symbol(d, n, st, ctm, c),
            "image" => return self.image(n, ctm, c),
            "path" => path::path(n.get("d").unwrap_or_default()),
            "rect" => {
                // `100%` of the drawing
                let all = view(d.root);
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
            other => return self.skip(other),
        };
        self.shape(d, c, st, ctm, &segs);
    }

    fn skip(&mut self, what: &str) {
        if !self.skipped.iter().any(|s| s == what) {
            self.skipped.push(what.to_string());
        }
    }

    /// A drawing used by name, kept once for each look it takes from where it is used.
    fn symbol(&mut self, d: &Doc, n: &Node, st: &State, ctm: &Matrix, c: &mut Canvas) {
        let id = n.get("href").or(n.get("xlink:href")).unwrap_or_default();
        let id = id.trim_start_matches('#');
        let Some(of) = d.root.find(id).filter(|of| of.tag != "use") else {
            return self.skip("use");
        };
        let key = format!("{} {id} {st:?}", d.page);
        let k = match self.forms.iter().position(|x| x.0 == key) {
            Some(k) => k,
            None => {
                let mut inner = Canvas::new();
                self.node(d, &mut vec![d.root], of, st, ctm, &mut inner);
                let more =
                    "/Type/XObject/Subtype/Form/BBox[-99999 -99999 99999 99999]/Resources 8 0 R";
                self.forms.push((key, stream(more, &inner.s)));
                self.forms.len() - 1
            }
        };
        let (x, y) = (n.number("x"), n.number("y"));
        // it starts from what a page starts from
        let _ = writeln!(c.s, "q 1 0 0 1 {} {} cm /G0 gs /F{k} Do Q", f(x), f(y));
    }

    /// A picture, or a drawing in the drawing: the mark of an office.
    fn image(&mut self, n: &Node, ctm: &Matrix, c: &mut Canvas) {
        let data = n.get("href").and_then(|h| h.split_once(";base64,"));
        let Some(data) = data.and_then(|d| base64(d.1)) else {
            return self.skip("image");
        };
        if let Some(own) = picture::picture(&data) {
            let (w, h) = (f64::from(own.size.0), f64::from(own.size.1));
            let (m, clip) = placed(n, [0.0, 0.0, w, h]);
            self.pictures.push(own);
            // the square of a picture stands on its foot
            let m = times(&m, &[w, 0.0, 0.0, -h, 0.0, h]);
            let k = self.pictures.len() - 1;
            let _ = writeln!(c.s, "q {clip}{} cm /G0 gs /P{k} Do Q", matrix(&m));
            return;
        }
        let text = String::from_utf8(data).ok();
        let Some(root) = text.and_then(|t| xml::parse(&t).ok()) else {
            return self.skip("image");
        };
        let sheet = Sheet::read(&root);
        let all = view(&root);
        if all[2] <= 0.0 || all[3] <= 0.0 {
            return self.skip("image");
        }
        let (m, clip) = placed(n, all);

        self.inner += 1;
        let doc = Doc {
            root: &root,
            sheet: &sheet,
            // apart from the names of the sheets themselves
            page: usize::MAX - self.inner,
        };
        c.within(&format!("{clip}{} cm", matrix(&m)), |c| {
            c.now = None;
            for x in &root.children {
                self.node(&doc, &mut vec![&root], x, &State::new(), &times(ctm, &m), c);
            }
        });
    }

    fn text(&mut self, d: &Doc, n: &Node, st: &State, ctm: &Matrix, c: &mut Canvas) {
        let mut text = n.text.trim().to_string();
        for t in n.children.iter().filter(|t| t.tag == "tspan") {
            text += t.text.trim();
        }
        if text.is_empty() || st.fill == Paint::None {
            return;
        }
        let run = font::run(&text, st.bold, &mut self.missing);
        let k = st.size / 1000.0;
        let x = n.number("x") - f64::from(run.width) * k * st.side;
        // the middle between the highest and the lowest letter
        let y = n.number("y") + if st.central { st.size * 0.35 } else { 0.0 };
        let mut st = st.clone();
        st.stroke = Paint::None;
        self.state(d, c, &st, ctm);
        let composed = font::composed(&text);
        if composed {
            let hex: String = text.encode_utf16().map(|u| format!("{u:04X}")).collect();
            let _ = write!(c.s, "/Span<</ActualText<FEFF{hex}>>>BDC ");
        }
        let hex = |v: &[u8]| v.iter().map(|b| format!("{b:02X}")).collect::<String>();
        let name = if st.bold { "B" } else { "R" };
        let _ = write!(
            c.s,
            "BT /{name} {} Tf 1 0 0 -1 {} {} Tm <{}> Tj",
            f(st.size),
            f(x),
            f(y),
            hex(&run.codes)
        );
        for (code, along, up) in &run.marks {
            let at = (x + f64::from(*along) * k, y - f64::from(*up) * k);
            let _ = write!(
                c.s,
                " 1 0 0 -1 {} {} Tm <{}> Tj",
                f(at.0),
                f(at.1),
                hex(&[*code])
            );
        }
        c.s.push_str(if composed { " ET EMC\n" } else { " ET\n" });
    }
}

fn trace(s: &mut String, segs: &[Seg]) {
    for x in segs {
        let _ = match x {
            Seg::Move(x, y) => write!(s, "{} {} m ", f(*x), f(*y)),
            Seg::Line(x, y) => write!(s, "{} {} l ", f(*x), f(*y)),
            Seg::Curve(v) => {
                let v = v.map(f);
                write!(s, "{} c ", v.join(" "))
            }
            Seg::Close => write!(s, "h "),
        };
    }
}

/// How the box `[x, y, w, h]` comes to lie in the place of an image, and what cuts it.
fn placed(n: &Node, [x, y, w, h]: [f64; 4]) -> (Matrix, String) {
    let at = ["x", "y", "width", "height"].map(|k| n.number(k));
    let how = n.get("preserveAspectRatio").unwrap_or_default();
    let (a, b) = (at[2] / w, at[3] / h);
    let full = how.ends_with("slice");
    let k = if full { a.max(b) } else { a.min(b) };
    let (dx, dy) = ((at[2] - w * k) / 2.0, (at[3] - h * k) / 2.0);
    // what lies outside the picture is not seen, nor outside its place
    let all = [at[0] + dx, at[1] + dy, w * k, h * k];
    let clip = format!("{} re W n ", if full { at } else { all }.map(f).join(" "));
    (
        [k, 0.0, 0.0, k, at[0] + dx - x * k, at[1] + dy - y * k],
        clip,
    )
}

/// Left, top, width and height of what a drawing shows.
fn view(root: &Node) -> [f64; 4] {
    let v: Vec<f64> = (root.get("viewBox").unwrap_or_default().split([' ', ',']))
        .filter_map(xml::number)
        .collect();
    match v[..] {
        [x, y, w, h] => [x, y, w, h],
        _ => [0.0, 0.0, root.number("width"), root.number("height")],
    }
}

fn base64(s: &str) -> Option<Vec<u8>> {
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

/// The length `420mm` in points.
fn points(s: Option<&str>) -> Option<f64> {
    let s = s?.trim();
    let v = xml::number(s)?;
    Some(
        match s.trim_start_matches(|c: char| !c.is_ascii_alphabetic()) {
            "mm" => v * 72.0 / 25.4,
            "cm" => v * 72.0 / 2.54,
            "in" => v * 72.0,
            "pt" => v,
            _ => v * 0.75,
        },
    )
}

/// A page for each drawing.
pub fn pdf(sheets: &[String], title: &str) -> Result<Pdf, String> {
    let mut out = Out::default();
    // the first is what a page starts from
    out.cover((1.0, 1.0));
    let mut pages: Vec<([f64; 2], String)> = Vec::new();
    for (page, svg) in sheets.iter().enumerate() {
        let root = xml::parse(svg)?;
        let sheet = Sheet::read(&root);
        let [x, y, w, h] = view(&root);
        let size = (points(root.get("width")), points(root.get("height")));
        let (Some(pw), Some(ph)) = size else {
            return Err("a drawing without a size".into());
        };
        if w <= 0.0 || h <= 0.0 {
            return Err("a drawing without a size".into());
        }
        let m = [pw / w, 0.0, 0.0, -ph / h, -x * pw / w, ph + y * ph / h];
        let mut c = Canvas::new();
        let doc = Doc {
            root: &root,
            sheet: &sheet,
            page,
        };
        c.within(&format!("{} cm", matrix(&m)), |c| {
            for n in &root.children {
                out.node(&doc, &mut vec![&root], n, &State::new(), &m, c);
            }
        });
        pages.push(([pw, ph], c.s));
    }
    Ok(Pdf {
        bytes: file(&out, &pages, title),
        missing: out.missing,
        skipped: out.skipped,
    })
}

fn file(out: &Out, pages: &[([f64; 2], String)], title: &str) -> Vec<u8> {
    let tile = |k: usize| 9 + k;
    let form = |k: usize| tile(out.tiles.len()) + k;
    let picture = |k: usize| form(out.forms.len()) + k;
    let page = |k: usize| picture(out.pictures.len()) + 2 * k;
    let refs = |v: &mut dyn Iterator<Item = String>| v.collect::<Vec<_>>().join("");
    let kids = refs(&mut (0..pages.len()).map(|k| format!("{} 0 R ", page(k))));
    let covers = refs(&mut out.covers.iter().enumerate().map(|(k, c)| {
        let v = |x: u32| digits(f64::from(x) / 1000.0, 3);
        format!("/G{k}<</ca {}/CA {}>>", v(c.0), v(c.1))
    }));
    let tiles = refs(&mut (0..out.tiles.len()).map(|k| format!("/T{k} {} 0 R", tile(k))));
    let forms = refs(&mut (0..out.forms.len()).map(|k| format!("/F{k} {} 0 R", form(k))));
    let forms =
        forms + &refs(&mut (0..out.pictures.len()).map(|k| format!("/P{k} {} 0 R", picture(k))));
    let title: String = title.encode_utf16().map(|u| format!("{u:04X}")).collect();
    let small = format!("/Font<</R 4 0 R/B 5 0 R>>/ExtGState<<{covers}>>");
    let font = |name: &str| format!("<</Type/Font/Subtype/Type1/BaseFont/{name}/Encoding 6 0 R>>");
    let objects = vec![
        "<</Type/Catalog/Pages 2 0 R>>".to_string(),
        format!("<</Type/Pages/Kids[{kids}]/Count {}>>", pages.len()),
        format!("<</Title<FEFF{title}>/Producer(bimowl)>>"),
        font("Helvetica"),
        font("Helvetica-Bold"),
        format!(
            "<</Type/Encoding/BaseEncoding/WinAnsiEncoding/Differences[{}]>>",
            font::DIFFERENCES.replacen('/', " /", 1)
        ),
        format!("<<{small}/Pattern<<{tiles}>>/XObject<<{forms}>>>>"),
        format!("<<{small}>>"),
    ];
    let mut objects: Vec<Vec<u8>> = objects.into_iter().map(String::into_bytes).collect();
    objects.extend(
        out.tiles
            .iter()
            .chain(&out.forms)
            .map(|x| x.1.clone().into_bytes()),
    );
    objects.extend(out.pictures.iter().map(|x| x.object.clone()));
    for (k, ([w, h], content)) in pages.iter().enumerate() {
        let own = format!(
            "<</Type/Page/Parent 2 0 R/MediaBox[0 0 {} {}]/Resources 7 0 R/Contents {} 0 R>>",
            digits(*w, 3),
            digits(*h, 3),
            page(k) + 1
        );
        objects.push(own.into_bytes());
        objects.push(stream("", content).into_bytes());
    }
    // the second line tells programs that this is no plain text
    let mut b = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut places = Vec::new();
    for (i, o) in objects.iter().enumerate() {
        places.push(b.len());
        b.extend(format!("{} 0 obj\n", i + 1).bytes());
        b.extend(o);
        b.extend(b"\nendobj\n");
    }
    let xref = b.len();
    let mut end = format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
    for p in places {
        let _ = writeln!(end, "{p:010} 00000 n ");
    }
    let _ = write!(
        end,
        "trailer\n<</Size {}/Root 1 0 R/Info 3 0 R>>\nstartxref\n{xref}\n%%EOF\n",
        objects.len() + 1
    );
    b.extend(end.bytes());
    b
}
