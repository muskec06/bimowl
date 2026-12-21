// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A [`Drawing`] on an A3 landscape sheet as SVG (D-041): the smallest standard scale that
//! fits, paper millimetres as user units, one `<g>` per layer with CSS line weights, hatch
//! patterns per material, a border and a title block. Text keeps its paper size at any scale.

use crate::{Drawing, LAYERS, Shape};
use bimowl_core::model::Point2;
use std::fmt::Write;

/// Sheet size (mm), margin and title block.
const SHEET: (f64, f64) = (420.0, 297.0);
const MARGIN: f64 = 10.0;
const TITLE_H: f64 = 24.0;
const TITLE_W: f64 = 150.0;
/// Scales tried in order (1:N).
pub const SCALES: [f64; 7] = [50.0, 100.0, 200.0, 250.0, 500.0, 1000.0, 2000.0];

const STYLE: &str = "\
line,polyline,polygon,circle,path{fill:none;stroke:#000;stroke-linecap:round;stroke-linejoin:round}
text{font-family:Helvetica,Arial,sans-serif;text-anchor:middle;dominant-baseline:central;fill:#000}
.S-GRID *{stroke:#b03030;stroke-width:.13;stroke-dasharray:6 1.5 1 1.5}
.S-GRID circle{stroke-dasharray:none}.S-GRID text{fill:#b03030;stroke:none}
.S-SLAB-EDGE *{stroke:#777;stroke-width:.18;stroke-dasharray:2 1}
.A-WALL *{stroke-width:.5}.S-COLS *{stroke-width:.5}
.A-WALL-PRJ *{stroke:#555;stroke-width:.18}
.A-DOOR *{stroke-width:.18}.A-GLAZ *{stroke-width:.13}.A-STAIR *{stroke-width:.18}
.A-STAIR text,.A-AREA text{stroke:none}
.A-WALL-HATCH *,.S-COLS-HATCH *{stroke:none}
.f-concrete{fill:#bdbdbd}.f-masonry{fill:url(#masonry)}.f-other{fill:#d8d8d8}
.frame{stroke-width:.5}.tb text{text-anchor:start}";

/// Paper placement of the drawing: 1:N and the transform from model mm to paper mm.
struct Place {
    n: f64,
    ox: f64,
    oy: f64,
}

impl Place {
    fn xy(&self, p: &Point2) -> (f64, f64) {
        (self.ox + p.x / self.n, self.oy - p.y / self.n)
    }
}

fn f(v: f64) -> String {
    let r = (v * 100.0).round() / 100.0;
    let s = format!("{:.2}", if r == 0.0 { 0.0 } else { r });
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// The scale and placement that fit the drawing in the sheet's drawing area.
fn place(d: &Drawing) -> Place {
    let (x0, y0, x1, y1) = d.bounds();
    let area_w = SHEET.0 - 2.0 * MARGIN - 10.0;
    let area_h = SHEET.1 - 2.0 * MARGIN - TITLE_H - 10.0;
    let n = SCALES
        .iter()
        .copied()
        .find(|n| (x1 - x0) / n <= area_w && (y1 - y0) / n <= area_h)
        .unwrap_or(SCALES[SCALES.len() - 1]);
    let cx = MARGIN + 5.0 + area_w / 2.0;
    let cy = MARGIN + 5.0 + area_h / 2.0;
    Place {
        n,
        ox: cx - (x0 + x1) / 2.0 / n,
        oy: cy + (y0 + y1) / 2.0 / n,
    }
}

/// SVG text of the sheet; `subtitle` goes into the title block (e.g. the model file).
pub fn svg(d: &Drawing, subtitle: &str) -> String {
    let pl = place(d);
    let mut s = String::new();
    let _ = write!(
        s,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}mm\" height=\"{h}mm\" viewBox=\"0 0 {w} {h}\">\n\
         <title>{t}</title>\n<style>\n{STYLE}\n</style>\n\
         <defs><pattern id=\"masonry\" width=\"1.2\" height=\"1.2\" patternUnits=\"userSpaceOnUse\" patternTransform=\"rotate(45)\">\
         <rect width=\"1.2\" height=\"1.2\" fill=\"#efe3d8\"/><line x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1.2\" stroke=\"#8a5a3c\" stroke-width=\".15\"/></pattern></defs>\n\
         <rect width=\"{w}\" height=\"{h}\" fill=\"#fff\"/>\n",
        w = SHEET.0,
        h = SHEET.1,
        t = esc(&d.title)
    );
    for layer in LAYERS {
        let prims: Vec<_> = d.prims.iter().filter(|p| p.layer == layer).collect();
        if prims.is_empty() {
            continue;
        }
        let _ = writeln!(s, "<g class=\"{layer}\">");
        for p in prims {
            let id =
                p.id.as_deref()
                    .map_or(String::new(), |i| format!(" data-id=\"{}\"", esc(i)));
            let pts = |v: &[Point2]| {
                v.iter()
                    .map(|q| {
                        let (x, y) = pl.xy(q);
                        format!("{},{}", f(x), f(y))
                    })
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            let _ = match &p.shape {
                Shape::Line(a, b) => {
                    let ((x1, y1), (x2, y2)) = (pl.xy(a), pl.xy(b));
                    writeln!(
                        s,
                        "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"{id}/>",
                        f(x1),
                        f(y1),
                        f(x2),
                        f(y2)
                    )
                }
                Shape::Polygon(v) => writeln!(s, "<polygon points=\"{}\"{id}/>", pts(v)),
                Shape::Hatch(v, class) => {
                    let c = match class.as_str() {
                        "concrete" | "masonry" => class.as_str(),
                        _ => "other",
                    };
                    writeln!(s, "<polygon class=\"f-{c}\" points=\"{}\"{id}/>", pts(v))
                }
                Shape::Circle(c, r) => {
                    let (x, y) = pl.xy(c);
                    writeln!(
                        s,
                        "<circle cx=\"{}\" cy=\"{}\" r=\"{}\"{id}/>",
                        f(x),
                        f(y),
                        f(r / pl.n)
                    )
                }
                Shape::Arc(c, r, a0, a1) => {
                    let at = |a: f64| {
                        let t = a.to_radians();
                        pl.xy(&Point2::new(c.x + r * t.cos(), c.y + r * t.sin()))
                    };
                    let ((x0, y0), (x1, y1)) = (at(*a0), at(*a1));
                    let large = u8::from(a1 - a0 > 180.0);
                    // counter-clockwise in the model is clockwise on paper (y flips)
                    writeln!(
                        s,
                        "<path d=\"M{},{} A{r},{r} 0 {large} 0 {},{}\"{id}/>",
                        f(x0),
                        f(y0),
                        f(x1),
                        f(y1),
                        r = f(r / pl.n)
                    )
                }
                Shape::Text(c, h, t) => {
                    let (x, y) = pl.xy(c);
                    // paper size of the text: model height at 1:100, never larger than a
                    // grid bubble at small scales
                    let size = (h / 100.0).min(h / pl.n * 2.0).max(1.2);
                    writeln!(
                        s,
                        "<text x=\"{}\" y=\"{}\" font-size=\"{}\"{id}>{}</text>",
                        f(x),
                        f(y),
                        f(size),
                        esc(t)
                    )
                }
            };
        }
        s.push_str("</g>\n");
    }
    // border and title block
    let (w, h) = SHEET;
    let (tx, ty) = (w - MARGIN - TITLE_W, h - MARGIN - TITLE_H);
    let _ = write!(
        s,
        "<g class=\"tb\">\n<rect class=\"frame\" x=\"{m}\" y=\"{m}\" width=\"{iw}\" height=\"{ih}\" fill=\"none\" stroke=\"#000\"/>\n\
         <rect class=\"frame\" x=\"{tx}\" y=\"{ty}\" width=\"{TITLE_W}\" height=\"{TITLE_H}\" fill=\"none\" stroke=\"#000\"/>\n\
         <text x=\"{x}\" y=\"{y1}\" font-size=\"4\">{title}</text>\n\
         <text x=\"{x}\" y=\"{y2}\" font-size=\"2.5\">Scale 1:{n} (A3) · {sub}</text>\n\
         <text x=\"{x}\" y=\"{y3}\" font-size=\"2\">bimowl · generated from the model, do not edit</text>\n</g>\n</svg>\n",
        m = MARGIN,
        iw = w - 2.0 * MARGIN,
        ih = h - 2.0 * MARGIN,
        x = tx + 4.0,
        y1 = f(ty + 7.0),
        y2 = f(ty + 14.0),
        y3 = f(ty + 20.0),
        title = esc(&d.title),
        n = pl.n,
        sub = esc(subtitle)
    );
    s
}

/// The scale `svg` chooses for a drawing (1:N).
pub fn scale(d: &Drawing) -> f64 {
    place(d).n
}
