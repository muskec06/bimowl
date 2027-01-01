// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! DXF writer for [`Drawing`]s: AutoCAD R2000 (AC1015) ASCII, millimetres, model space.
//!
//! Every drawing layer becomes a DXF layer with a colour, line type and line weight; lines,
//! polygons, hatches, circles, arcs and texts map one to one onto LINE, LWPOLYLINE, HATCH,
//! CIRCLE, ARC and TEXT; a [`Shape::Dim`] becomes an aligned DIMENSION with its own
//! anonymous block. The element id of a primitive is attached as XDATA (application
//! `BIMOWL`). Handles are numbered in writing order, so the output is deterministic (D-043).

use bimowl_core::math::Exact;
use bimowl_core::model::kin;
use bimowl_core::model::{Arc, Edge, Point2};
use bimowl_draw::labels::{DIM_TEXT, dim_text_at};
use bimowl_draw::room::JOINTS;
use bimowl_draw::svg::{Mark, bulge, from_sheet, scale, text_size};
use bimowl_draw::{Drawing, LAYERS, Shape, dim_text};
use std::fmt::Write;

mod lisp;
pub use lisp::lisp;

/// Colour (ACI), line type and line weight (1/100 mm) of a layer.
fn layer_style(layer: &str) -> (u8, &'static str, i32) {
    match layer {
        "S-GRID" => (1, "CENTER", 13),
        "A-BGND" => (9, "Continuous", 13),
        "S-SLAB-EDGE" => (8, "DASHED", 18),
        "A-WALL" | "S-COLS" | "S-SLAB" | "S-FNDN" => (7, "Continuous", 50),
        "A-WALL-HATCH" | "S-COLS-HATCH" | "S-SLAB-HATCH" | "S-FNDN-HATCH" => (8, "Continuous", 13),
        "A-LEVEL" => (8, "DASHED", 13),
        "A-WALL-PRJ" => (8, "Continuous", 18),
        "A-WALL-LAYR" => (8, "Continuous", 9),
        JOINTS => (9, "Continuous", 9),
        "A-GLAZ" => (4, "Continuous", 13),
        "A-HRAL" => (6, "Continuous", 18),
        "A-FURN" => (8, "Continuous", 13),
        "P-FIXT" => (4, "Continuous", 13),
        "M-DUCT" => (5, "Continuous", 25),
        "P-PIPE" => (3, "Continuous", 25),
        "P-PIPE-EXST" => (8, "Continuous", 25),
        "M-HOTW-SUPP" => (1, "Continuous", 25),
        "M-HOTW-RETN" => (5, "DASHED", 25),
        "P-DOMW-COLD" => (3, "Continuous", 25),
        "P-DOMW-HOTW" => (30, "Continuous", 25),
        "P-SANR-PIPE" => (34, "Continuous", 35),
        "M-HVAC-EXHS" => (134, "Continuous", 25),
        "M-HVAC-SPLY" => (162, "Continuous", 25),
        "M-HVAC-RETN" => (42, "Continuous", 25),
        "P-STRM" => (4, "Continuous", 25),
        "E-TRAY" => (30, "Continuous", 25),
        "P-DOMW" => (150, "Continuous", 18),
        "P-SANR" => (34, "Continuous", 18),
        "E-POWR" => (1, "Continuous", 18),
        "E-LITE" => (30, "Continuous", 18),
        "E-LITE-SWCH" => (30, "DASHED", 18),
        "E-LITE-LUXX" => (150, "Continuous", 18),
        "A-LITE-DAYL" => (32, "Continuous", 18),
        "A-PRKG-WAYS" => (5, "Continuous", 25),
        "A-PRKG-NONE" => (1, "Continuous", 50),
        "A-ACCS-WAYS" => (5, "Continuous", 35),
        "A-ACCS-TURN" => (5, "DASHED", 25),
        "A-ACCS-NONE" => (1, "Continuous", 50),
        "A-EGRS-WAYS" => (3, "DASHED", 30),
        "A-EGRS-EXIT" => (3, "Continuous", 50),
        "A-FIRE-0030" => (92, "Continuous", 90),
        "A-FIRE-0060" => (42, "Continuous", 90),
        "A-FIRE-0090" => (30, "Continuous", 90),
        "A-FIRE-0120" => (200, "Continuous", 90),
        "A-SOUN-0030" => (34, "Continuous", 90),
        "A-SOUN-0040" => (42, "Continuous", 90),
        "A-SOUN-0050" => (150, "Continuous", 90),
        "A-SOUN-0055" => (92, "Continuous", 90),
        "A-SOUN-WEAK" => (1, "Continuous", 90),
        "A-FIRE-WEAK" => (1, "Continuous", 90),
        "E-DATA" => (6, "Continuous", 18),
        "C-PROP" => (8, "CENTER", 25),
        "C-SETB" => (1, "DASHED", 18),
        "C-ROAD" | "C-BLDG" => (8, "Continuous", 25),
        "L-PVMT" => (9, "Continuous", 13),
        "L-WALL" => (8, "Continuous", 25),
        "L-POOL" => (5, "Continuous", 18),
        "L-TREE" => (3, "Continuous", 13),
        "L-FURN" => (8, "Continuous", 13),
        "A-OVHD" => (7, "DASHED", 18),
        "A-OPNG" => (8, "DASHED", 13),
        "A-DIMS" => (3, "Continuous", 13),
        "A-DEMO" => (2, "DASHED", 35),
        "A-DEMO-HATCH" => (2, "Continuous", 13),
        "A-NEWW" => (1, "Continuous", 35),
        "A-NEWW-HATCH" => (1, "Continuous", 13),
        CLOUDS => (1, "Continuous", 35),
        _ => (7, "Continuous", 18),
    }
}

/// Line types in paper millimetres; `$LTSCALE` is the sheet scale.
const LTYPES: [(&str, &str, &[f64]); 3] = [
    ("Continuous", "Solid line", &[]),
    ("CENTER", "Center ____ _ ____ _", &[6.0, -1.5, 1.0, -1.5]),
    ("DASHED", "Dashed __ __ __", &[2.0, -1.0]),
];

/// Group-code writer with a handle counter.
struct W {
    s: String,
    next: u32,
}

impl W {
    fn new(first: u32) -> W {
        W {
            s: String::new(),
            next: first,
        }
    }
    fn h(&mut self) -> String {
        let h = format!("{:X}", self.next);
        self.next += 1;
        h
    }
    fn p(&mut self, code: i32, v: impl std::fmt::Display) {
        let _ = write!(self.s, "{code:>3}\n{v}\n");
    }
    /// Text of a user. R2000 files are not Unicode: other characters are written as `\U+0131`.
    fn t(&mut self, code: i32, v: &str) {
        self.p(code, plain(v));
    }
    fn f(&mut self, code: i32, v: f64) {
        self.p(code, num(v));
    }
    fn xy(&mut self, code: i32, q: Point2) {
        self.f(code, q.x);
        self.f(code + 10, q.y);
        self.f(code + 20, 0.0);
    }
    /// Entity head: type, handle, owner, layer.
    fn ent(&mut self, kind: &str, owner: &str, layer: &str) {
        let h = self.h();
        self.p(0, kind);
        self.p(5, h);
        self.p(330, owner);
        self.p(100, "AcDbEntity");
        self.p(8, layer);
    }
    fn xdata(&mut self, id: Option<&str>) {
        if let Some(id) = id {
            self.p(1001, "BIMOWL");
            self.t(1000, id);
        }
    }
}

/// ASCII form of a text: `\U+XXXX` for the rest, a space for what would break the line.
fn plain(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    for c in v.chars() {
        if c.is_control() {
            out.push(' ');
        } else if c.is_ascii() {
            out.push(c);
        } else {
            for u in c.encode_utf16(&mut [0; 2]) {
                let _ = write!(out, "\\U+{u:04X}");
            }
        }
    }
    out
}

/// Shortest exact-enough decimal: 0.001 mm, no trailing zeros, never "-0".
fn num(v: f64) -> String {
    let r = (v * 1000.0).round() / 1000.0;
    let r = if r == 0.0 { 0.0 } else { r };
    let s = format!("{r:.3}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s.is_empty() || s == "-" {
        "0".into()
    } else {
        s.to_string()
    }
}

fn sub(a: Point2, b: Point2) -> Point2 {
    Point2::new(a.x - b.x, a.y - b.y)
}

fn add(a: Point2, b: Point2, k: f64) -> Point2 {
    Point2::new(a.x + b.x * k, a.y + b.y * k)
}

/// Geometry of a dimension at 1:`n`, in model mm: extension lines, dimension line and ticks,
/// then the text.
struct DimGeom {
    lines: Vec<(Point2, Point2)>,
    text_at: Point2,
    angle: f64,
    height: f64,
    /// Point on the dimension line at the second extension line.
    p2: Point2,
    text: String,
}

fn dim_geom(a: Point2, b: Point2, off: f64, shift: Point2, n: f64) -> Option<DimGeom> {
    let v = sub(b, a);
    let l = (v.x * v.x + v.y * v.y).sqrt();
    if l < 1e-9 {
        return None;
    }
    let d = Point2::new(v.x / l, v.y / l);
    let nm = Point2::new(-d.y, d.x);
    let sg = if off < 0.0 { -1.0 } else { 1.0 };
    let (a2, b2) = (add(a, nm, off), add(b, nm, off));
    let (gap, over, t) = (0.8 * n * sg, 1.0 * n * sg, 0.8 * n);
    let tick = Point2::new((d.x + nm.x) * t / 2.0, (d.y + nm.y) * t / 2.0);
    let lines = vec![
        (add(a, nm, gap), add(a2, nm, over)),
        (add(b, nm, gap), add(b2, nm, over)),
        (a2, b2),
        (sub(a2, tick), add(a2, tick, 1.0)),
        (sub(b2, tick), add(b2, tick, 1.0)),
    ];
    let (text_at, angle) = dim_text_at(a, b, off, shift, n);
    Some(DimGeom {
        lines,
        text_at,
        angle,
        height: DIM_TEXT * n,
        p2: b2,
        text: dim_text(a, b),
    })
}

/// Width factor of the texts: the stroke font is wide, and labels are placed for this width.
const CHAR_WIDTH: f64 = 0.7;

fn text(w: &mut W, owner: &str, layer: &str, at: Point2, h: f64, angle: f64, t: &str) {
    w.ent("TEXT", owner, layer);
    w.p(100, "AcDbText");
    w.xy(10, at);
    w.f(40, h);
    w.t(1, t);
    w.f(41, CHAR_WIDTH);
    if angle != 0.0 {
        w.f(50, angle);
    }
    w.p(7, "Standard");
    w.p(72, 1);
    w.xy(11, at);
    w.p(100, "AcDbText");
    w.p(73, 2);
}

fn line(w: &mut W, owner: &str, layer: &str, a: Point2, b: Point2) {
    w.ent("LINE", owner, layer);
    w.p(100, "AcDbLine");
    w.xy(10, a);
    w.xy(11, b);
}

/// The layer of border and title block, only in files that have one.
const BLOCK: &str = "A-ANNO-TTLB";
/// That of the clouds round what changed.
const CLOUDS: &str = "A-ANNO-REVS";

/// The DXF text of a drawing. `subtitle` (e.g. the model file) goes into the header comment.
pub fn dxf(d: &Drawing, subtitle: &str) -> String {
    stamped(d, subtitle, &[])
}

/// The same with a border and a title block, or a cover: marks on paper, set round the building in its
/// true size.
pub fn stamped(d: &Drawing, subtitle: &str, marks: &[Mark]) -> String {
    // with a border the garden ends there
    let trimmed = (!marks.is_empty()).then(|| bimowl_draw::trimmed(d));
    let at = from_sheet(d);
    let d = trimmed.as_ref().unwrap_or(d);
    let (x0, y0, x1, y1) = match marks {
        [] => d.bounds(),
        _ => {
            let (a, b) = (at((0.0, d.paper.size.1)), at((d.paper.size.0, 0.0)));
            (a.x, a.y, b.x, b.y)
        }
    };
    let n = scale(d);
    // the font of AutoCAD's own that every drawing had has no letters beyond Western Europe everywhere
    let font = if matches!(d.language.as_str(), "" | "en") {
        "txt"
    } else {
        "arial.ttf"
    };
    let cloudy = marks.iter().any(|m| matches!(m, Mark::Cloud(_)));
    let works = |x: &bimowl_draw::Prim| bimowl_draw::works::LAYERS.contains(&x.layer);
    let worked = d.prims.iter().any(works);
    let tiled = d.prims.iter().any(|x| x.layer == JOINTS);
    let fitted = bimowl_draw::fitters::LAYERS.into_iter();
    let fitted = fitted.filter(|l| d.prims.iter().any(|x| x.layer == *l));
    let extra: Vec<&str> = (!marks.is_empty())
        .then_some(BLOCK)
        .into_iter()
        .chain(tiled.then_some(JOINTS))
        .chain(cloudy.then_some(CLOUDS))
        .chain(fitted)
        .chain(
            worked
                .then_some(bimowl_draw::works::LAYERS)
                .into_iter()
                .flatten(),
        )
        .collect();
    let dims: Vec<DimGeom> = d
        .prims
        .iter()
        .filter_map(|p| match p.shape {
            Shape::Dim(a, b, off, t) => dim_geom(a, b, off, t, n),
            _ => None,
        })
        .collect();

    // fixed handles: tables 1–9, root dictionaries A, C and 13, layouts D–E, styles F–12; B is
    // that of a table which only a DWG has (D-091)
    let mut w = W::new(0x20);
    let (t_vport, t_ltype, t_layer, t_style, t_view, t_ucs, t_appid, t_dimstyle, t_brec) =
        ("1", "2", "3", "4", "5", "6", "7", "8", "9");
    let (root, groups, layouts, lay_model, lay_paper) = ("A", "13", "C", "D", "E");
    // AutoCAD demands the plot style names and a plot style on every layer (D-077)
    let (plot_styles, plot_normal, mlines, mline) = ("F", "10", "11", "12");

    // TABLES
    let table = |w: &mut W, name: &str, h: &str, count: usize| {
        w.p(0, "TABLE");
        w.p(2, name);
        w.p(5, h);
        w.p(330, "0");
        w.p(100, "AcDbSymbolTable");
        w.p(70, count);
    };
    let record = |w: &mut W, kind: &str, owner: &str, sub: &str| -> String {
        let h = w.h();
        w.p(0, kind);
        w.p(if kind == "DIMSTYLE" { 105 } else { 5 }, &h);
        w.p(330, owner);
        w.p(100, "AcDbSymbolTableRecord");
        w.p(100, sub);
        h
    };
    let mut t = W::new(0);
    std::mem::swap(&mut t.next, &mut w.next);
    t.p(0, "SECTION");
    t.p(2, "TABLES");
    // VPORT: the active view frames the drawing
    table(&mut t, "VPORT", t_vport, 1);
    record(&mut t, "VPORT", t_vport, "AcDbViewportTableRecord");
    t.p(2, "*Active");
    t.p(70, 0);
    for (c, v) in [(10, 0.0), (20, 0.0), (11, 1.0), (21, 1.0)] {
        t.f(c, v);
    }
    t.f(12, (x0 + x1) / 2.0);
    t.f(22, (y0 + y1) / 2.0);
    for (c, v) in [
        (13, 0.0),
        (23, 0.0),
        (14, 10.0),
        (24, 10.0),
        (15, 10.0),
        (25, 10.0),
    ] {
        t.f(c, v);
    }
    for (c, v) in [
        (16, 0.0),
        (26, 0.0),
        (36, 1.0),
        (17, 0.0),
        (27, 0.0),
        (37, 0.0),
    ] {
        t.f(c, v);
    }
    t.f(40, ((y1 - y0) * 1.1).max((x1 - x0) * 1.1 / 1.414));
    t.f(41, 1.414);
    t.f(42, 50.0);
    for c in [43, 44, 50, 51] {
        t.f(c, 0.0);
    }
    for (c, v) in [
        (71, 0),
        (72, 100),
        (73, 1),
        (74, 3),
        (75, 0),
        (76, 0),
        (77, 0),
        (78, 0),
        (281, 0),
        (65, 0),
    ] {
        t.p(c, v);
    }
    t.f(146, 0.0);
    t.p(0, "ENDTAB");
    // LTYPE
    table(&mut t, "LTYPE", t_ltype, LTYPES.len() + 2);
    for name in ["ByBlock", "ByLayer"] {
        record(&mut t, "LTYPE", t_ltype, "AcDbLinetypeTableRecord");
        t.p(2, name);
        t.p(70, 0);
        t.p(3, "");
        t.p(72, 65);
        t.p(73, 0);
        t.f(40, 0.0);
    }
    for (name, desc, dashes) in LTYPES {
        record(&mut t, "LTYPE", t_ltype, "AcDbLinetypeTableRecord");
        t.p(2, name);
        t.p(70, 0);
        t.p(3, desc);
        t.p(72, 65);
        t.p(73, dashes.len());
        t.f(40, dashes.iter().map(|x| x.abs()).sum());
        for x in dashes {
            t.f(49, *x);
            t.p(74, 0);
        }
    }
    t.p(0, "ENDTAB");
    // LAYER: "0" and every drawing layer, in the fixed order
    // ("Defpoints" holds dimension definition points in CAD programs and never plots)
    let layers = LAYERS.len() + 2 + extra.len();
    table(&mut t, "LAYER", t_layer, layers);
    for name in (["0", "Defpoints"].into_iter().chain(LAYERS)).chain(extra.iter().copied()) {
        record(&mut t, "LAYER", t_layer, "AcDbLayerTableRecord");
        let (c, lt, lw) = match name {
            "0" | "Defpoints" => (7, "Continuous", -3),
            _ => layer_style(name),
        };
        t.p(2, name);
        t.p(70, 0);
        t.p(62, c);
        t.p(6, lt);
        if name == "Defpoints" {
            t.p(290, 0);
        }
        t.p(370, lw);
        t.p(390, plot_normal);
    }
    t.p(0, "ENDTAB");
    // STYLE
    table(&mut t, "STYLE", t_style, 1);
    let style = record(&mut t, "STYLE", t_style, "AcDbTextStyleTableRecord");
    t.p(2, "Standard");
    t.p(70, 0);
    t.f(40, 0.0);
    t.f(41, CHAR_WIDTH);
    t.f(50, 0.0);
    t.p(71, 0);
    t.f(42, 2.5);
    t.p(3, font);
    t.p(4, "");
    t.p(0, "ENDTAB");
    for (name, h) in [("VIEW", t_view), ("UCS", t_ucs)] {
        table(&mut t, name, h, 0);
        t.p(0, "ENDTAB");
    }
    table(&mut t, "APPID", t_appid, 2);
    for name in ["ACAD", "BIMOWL"] {
        record(&mut t, "APPID", t_appid, "AcDbRegAppTableRecord");
        t.p(2, name);
        t.p(70, 0);
    }
    t.p(0, "ENDTAB");
    // DIMSTYLE: values in paper mm, DIMSCALE = sheet scale; ticks, text above the line
    table(&mut t, "DIMSTYLE", t_dimstyle, 2);
    t.p(100, "AcDbDimStyleTable");
    for name in ["Standard", "bimowl"] {
        record(&mut t, "DIMSTYLE", t_dimstyle, "AcDbDimStyleTableRecord");
        t.p(2, name);
        t.p(70, 0);
        t.f(40, if name == "bimowl" { n } else { 1.0 });
        t.f(41, 2.5);
        t.f(42, 0.8);
        t.f(44, 1.0);
        t.f(140, 2.0);
        t.f(142, if name == "bimowl" { 0.8 } else { 0.0 });
        t.f(147, 0.6);
        t.p(73, 0);
        t.p(74, 0);
        t.p(77, 1);
        t.p(271, 0);
        // a moved text leaves its dimension line where it is
        t.p(279, 2);
        t.p(340, &style);
    }
    t.p(0, "ENDTAB");
    // BLOCK_RECORD: model, paper and one anonymous block per dimension
    table(&mut t, "BLOCK_RECORD", t_brec, dims.len() + 2);
    let mut brecs = Vec::new();
    for (i, name) in ["*Model_Space".to_string(), "*Paper_Space".to_string()]
        .into_iter()
        .chain((1..=dims.len()).map(|k| format!("*D{k}")))
        .enumerate()
    {
        let h = record(&mut t, "BLOCK_RECORD", t_brec, "AcDbBlockTableRecord");
        t.p(2, &name);
        if i < 2 {
            t.p(340, if i == 0 { lay_model } else { lay_paper });
        }
        brecs.push((name, h));
    }
    t.p(0, "ENDTAB");
    t.p(0, "ENDSEC");
    std::mem::swap(&mut t.next, &mut w.next);
    w.s.push_str(&t.s);
    let ms = brecs[0].1.clone();

    // BLOCKS
    w.p(0, "SECTION");
    w.p(2, "BLOCKS");
    for (i, (name, rec)) in brecs.iter().enumerate() {
        w.ent("BLOCK", rec, "0");
        w.p(100, "AcDbBlockBegin");
        w.p(2, name);
        w.p(70, u8::from(i >= 2));
        w.xy(10, Point2::new(0.0, 0.0));
        w.p(3, name);
        w.p(1, "");
        if i >= 2 {
            let g = &dims[i - 2];
            for (a, b) in &g.lines {
                line(&mut w, rec, "A-DIMS", *a, *b);
            }
            text(&mut w, rec, "A-DIMS", g.text_at, g.height, g.angle, &g.text);
        }
        w.ent("ENDBLK", rec, "0");
        w.p(100, "AcDbBlockEnd");
    }
    w.p(0, "ENDSEC");

    // ENTITIES
    w.p(0, "SECTION");
    w.p(2, "ENTITIES");
    let mut k = 0;
    for p in &d.prims {
        let id = p.id.as_deref();
        match &p.shape {
            Shape::Line(a, b) => line(&mut w, &ms, p.layer, *a, *b),
            Shape::Polygon(v) => {
                w.ent("LWPOLYLINE", &ms, p.layer);
                w.p(100, "AcDbPolyline");
                let edges = Arc::edges(v, &d.arcs);
                w.p(90, edges.len());
                w.p(70, 1);
                for (i, (q, e)) in edges.iter().enumerate() {
                    w.f(10, q.x);
                    w.f(20, q.y);
                    if let Edge::Arc(mid) = e {
                        // the tangent of a quarter of the angle, positive to the left
                        let next = edges[(i + 1) % edges.len()].0;
                        w.f(42, (Arc::through(*q, *mid, next).turn() / 4.0).tangent());
                    }
                }
            }
            Shape::Hatch(v, class) => {
                w.ent("HATCH", &ms, p.layer);
                // what comes down and what is new have the colour of their layer
                if class != "masonry" && !works(p) {
                    let colour = match kin(class) {
                        "concrete" => 252,
                        "timber" | "stud" => 31,
                        "wool" | "eps" | "xps" => 51,
                        _ => 254,
                    };
                    w.p(62, colour);
                }
                w.p(100, "AcDbHatch");
                w.xy(10, Point2::new(0.0, 0.0));
                w.f(210, 0.0);
                w.f(220, 0.0);
                w.f(230, 1.0);
                let solid = class != "masonry";
                w.p(2, if solid { "SOLID" } else { "ANSI31" });
                w.p(70, u8::from(solid));
                w.p(71, 0);
                w.p(91, 1);
                w.p(92, 3);
                w.p(72, 0);
                w.p(73, 1);
                w.p(93, v.len());
                for q in v {
                    w.f(10, q.x);
                    w.f(20, q.y);
                }
                w.p(97, 0);
                w.p(75, 0);
                w.p(76, 1);
                if !solid {
                    // ANSI31: 45° lines 3.175 apart, scaled to 1.2 mm on paper
                    let s = 1.2 * n;
                    w.f(52, 0.0);
                    w.f(41, s / 3.175);
                    w.p(77, 0);
                    w.p(78, 1);
                    w.f(53, 45.0);
                    w.f(43, 0.0);
                    w.f(44, 0.0);
                    w.f(45, -s * std::f64::consts::FRAC_1_SQRT_2);
                    w.f(46, s * std::f64::consts::FRAC_1_SQRT_2);
                    w.p(79, 0);
                }
                w.p(98, 0);
            }
            Shape::Circle(c, r) => {
                w.ent("CIRCLE", &ms, p.layer);
                w.p(100, "AcDbCircle");
                w.xy(10, *c);
                w.f(40, *r);
            }
            Shape::Arc(c, r, a0, a1) => {
                w.ent("ARC", &ms, p.layer);
                w.p(100, "AcDbCircle");
                w.xy(10, *c);
                w.f(40, *r);
                w.p(100, "AcDbArc");
                w.f(50, *a0);
                w.f(51, *a1);
            }
            Shape::Text(c, h, s) => {
                text(&mut w, &ms, p.layer, *c, text_size(*h, n) * n, 0.0, s);
            }
            Shape::Dim(a, b, off, moved) => {
                // zero-length dimensions have no block (same filter as `dims`)
                if dim_geom(*a, *b, *off, *moved, n).is_none() {
                    continue;
                }
                let g = &dims[k];
                let block = brecs[k + 2].0.clone();
                k += 1;
                w.ent("DIMENSION", &ms, p.layer);
                w.p(100, "AcDbDimension");
                w.p(2, block);
                w.xy(10, g.p2);
                w.xy(11, g.text_at);
                // 128: the text was moved from its place, and stays there
                let own = if moved.x != 0.0 || moved.y != 0.0 {
                    128
                } else {
                    0
                };
                w.p(70, 33 + own);
                w.p(71, 5);
                w.f(42, (sub(*b, *a).x.powi(2) + sub(*b, *a).y.powi(2)).sqrt());
                w.p(3, "bimowl");
                w.p(100, "AcDbAlignedDimension");
                w.xy(13, *a);
                w.xy(14, *b);
            }
        }
        w.xdata(id);
    }
    for m in marks {
        match m {
            Mark::Frame((x, y), (wide, high)) => {
                w.ent("LWPOLYLINE", &ms, BLOCK);
                w.p(100, "AcDbPolyline");
                w.p(90, 4);
                w.p(70, 1);
                let (x1, y1) = (x + wide, y + high);
                for q in [(*x, *y), (x1, *y), (x1, y1), (*x, y1)].map(&at) {
                    w.f(10, q.x);
                    w.f(20, q.y);
                }
            }
            Mark::Cloud(all) => {
                w.ent("LWPOLYLINE", &ms, CLOUDS);
                w.p(100, "AcDbPolyline");
                w.p(90, all.len());
                w.p(70, 1);
                for q in all {
                    let q = at(*q);
                    w.f(10, q.x);
                    w.f(20, q.y);
                    // clockwise, as the cloud goes: outwards
                    w.p(42, format!("{:.6}", -bulge()));
                }
            }
            Mark::Rule(a, b) => line(&mut w, &ms, BLOCK, at(*a), at(*b)),
            Mark::Text {
                at: q,
                size,
                left: false,
                text: t,
            } => text(&mut w, &ms, BLOCK, at(*q), size * n, 0.0, t),
            Mark::Text {
                at: q, size, text, ..
            } => {
                w.ent("TEXT", &ms, BLOCK);
                w.p(100, "AcDbText");
                w.xy(10, at(*q));
                w.f(40, size * n);
                w.t(1, text);
                w.f(41, CHAR_WIDTH);
                w.p(7, "Standard");
                w.xy(11, at(*q));
                w.p(100, "AcDbText");
                w.p(73, 2);
            }
        }
    }
    w.p(0, "ENDSEC");

    // OBJECTS: root dictionary, groups, layouts
    w.p(0, "SECTION");
    w.p(2, "OBJECTS");
    let dict = |w: &mut W, h: &str, owner: &str, items: &[(&str, &str)]| {
        w.p(0, "DICTIONARY");
        w.p(5, h);
        w.p(330, owner);
        w.p(100, "AcDbDictionary");
        w.p(281, 1);
        for (k, v) in items {
            w.p(3, k);
            w.p(350, v);
        }
    };
    dict(
        &mut w,
        root,
        "0",
        &[
            ("ACAD_GROUP", groups),
            ("ACAD_LAYOUT", layouts),
            ("ACAD_MLINESTYLE", mlines),
            ("ACAD_PLOTSTYLENAME", plot_styles),
        ],
    );
    dict(&mut w, groups, root, &[]);
    dict(
        &mut w,
        layouts,
        root,
        &[("Model", lay_model), ("Layout1", lay_paper)],
    );
    dict(&mut w, mlines, root, &[("Standard", mline)]);
    w.p(0, "ACDBDICTIONARYWDFLT");
    w.p(5, plot_styles);
    w.p(330, root);
    w.p(100, "AcDbDictionary");
    w.p(281, 1);
    w.p(3, "Normal");
    w.p(350, plot_normal);
    w.p(100, "AcDbDictionaryWithDefault");
    w.p(340, plot_normal);
    w.p(0, "ACDBPLACEHOLDER");
    w.p(5, plot_normal);
    w.p(330, plot_styles);
    w.p(0, "MLINESTYLE");
    w.p(5, mline);
    w.p(330, mlines);
    w.p(100, "AcDbMlineStyle");
    w.p(2, "Standard");
    w.p(70, 0);
    w.p(3, "");
    w.p(62, 256);
    w.f(51, 90.0);
    w.f(52, 90.0);
    w.p(71, 2);
    for off in [0.5, -0.5] {
        w.f(49, off);
        w.p(62, 256);
        w.p(6, "BYLAYER");
    }
    for (h, name, tab, rec) in [
        (lay_model, "Model", 0, brecs[0].1.clone()),
        (lay_paper, "Layout1", 1, brecs[1].1.clone()),
    ] {
        w.p(0, "LAYOUT");
        w.p(5, h);
        w.p(330, layouts);
        w.p(100, "AcDbPlotSettings");
        w.p(1, "");
        w.p(4, "ISO_A3_(420.00_x_297.00_MM)");
        w.p(6, "");
        for (c, v) in [
            (40, 7.5),
            (41, 20.0),
            (42, 7.5),
            (43, 20.0),
            (44, 420.0),
            (45, 297.0),
        ] {
            w.f(c, v);
        }
        for c in [46, 47, 48, 49, 140, 141] {
            w.f(c, 0.0);
        }
        w.f(142, 1.0);
        w.f(143, n);
        w.p(70, if tab == 0 { 1024 } else { 0 });
        for (c, v) in [(72, 1), (73, 0), (74, 5)] {
            w.p(c, v);
        }
        w.p(7, "");
        for (c, v) in [(75, 16), (76, 0), (77, 2), (78, 300)] {
            w.p(c, v);
        }
        w.f(147, 1.0);
        w.f(148, 0.0);
        w.f(149, 0.0);
        w.p(100, "AcDbLayout");
        w.p(1, name);
        w.p(70, 1);
        w.p(71, tab);
        for (c, v) in [(10, 0.0), (20, 0.0), (11, 420.0), (21, 297.0)] {
            w.f(c, v);
        }
        w.xy(12, Point2::new(0.0, 0.0));
        for c in [14, 24, 34] {
            w.f(c, x0.min(y0).min(0.0));
        }
        for c in [15, 25, 35] {
            w.f(c, x1.max(y1));
        }
        w.f(146, 0.0);
        w.xy(13, Point2::new(0.0, 0.0));
        w.xy(16, Point2::new(1.0, 0.0));
        w.xy(17, Point2::new(0.0, 1.0));
        w.p(76, 0);
        w.p(330, rec);
    }
    w.p(0, "ENDSEC");
    w.p(0, "EOF");

    // HEADER last: it needs the next free handle
    let mut hd = W::new(0);
    hd.t(999, &format!("bimowl {} - {}", d.title, subtitle));
    hd.p(0, "SECTION");
    hd.p(2, "HEADER");
    hd.p(9, "$ACADVER");
    hd.p(1, "AC1015");
    hd.p(9, "$DWGCODEPAGE");
    hd.p(3, "ANSI_1252");
    hd.p(9, "$HANDSEED");
    hd.p(5, format!("{:X}", w.next));
    hd.p(9, "$INSUNITS");
    hd.p(70, 4);
    hd.p(9, "$MEASUREMENT");
    hd.p(70, 1);
    hd.p(9, "$LTSCALE");
    hd.f(40, n);
    hd.p(9, "$DIMSCALE");
    hd.f(40, n);
    hd.p(9, "$DIMSTYLE");
    hd.p(2, "bimowl");
    hd.p(9, "$CLAYER");
    hd.p(8, "0");
    hd.p(9, "$TEXTSTYLE");
    hd.p(7, "Standard");
    hd.p(9, "$CMLSTYLE");
    hd.p(2, "Standard");
    for (name, v) in [("$ATTMODE", 1), ("$PSTYLEMODE", 1), ("$TILEMODE", 1)] {
        hd.p(9, name);
        // PSTYLEMODE is the one flag among them
        hd.p(if name == "$PSTYLEMODE" { 290 } else { 70 }, v);
    }
    hd.p(9, "$EXTMIN");
    hd.xy(10, Point2::new(x0, y0));
    hd.p(9, "$EXTMAX");
    hd.xy(10, Point2::new(x1, y1));
    hd.p(0, "ENDSEC");
    hd.p(0, "SECTION");
    hd.p(2, "CLASSES");
    for (name, class) in [
        ("ACDBDICTIONARYWDFLT", "AcDbDictionaryWithDefault"),
        ("ACDBPLACEHOLDER", "AcDbPlaceHolder"),
        ("LAYOUT", "AcDbLayout"),
    ] {
        hd.p(0, "CLASS");
        hd.p(1, name);
        hd.p(2, class);
        hd.p(3, "ObjectDBX Classes");
        for c in [90, 280, 281] {
            hd.p(c, 0);
        }
    }
    hd.p(0, "ENDSEC");
    hd.s + &w.s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_are_plain_ascii() {
        assert_eq!(
            plain("Yatak Odası 12 m²"),
            "Yatak Odas\\U+0131 12 m\\U+00B2"
        );
        assert_eq!(plain("a\nb"), "a b");
        assert_eq!(plain("\u{1F3E0}"), "\\U+D83C\\U+DFE0");
    }
}
