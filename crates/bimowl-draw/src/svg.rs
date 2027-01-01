// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! A [`Drawing`] on an A3 landscape sheet as SVG (D-041): the smallest standard scale that
//! fits, paper millimetres as user units, one `<g>` per layer with CSS line weights, hatch
//! patterns per material, a border and a title block. Text keeps its paper size at any scale.

use crate::revised::Cloud;
use crate::room::JOINTS;
use crate::{Drawing, LAYERS, Shape, labels, say};
use bimowl_core::math::Exact;
use bimowl_core::model::Point2;
use bimowl_core::model::kin;
use std::fmt::Write;

/// Sheet size (mm), margin and title block.
pub(crate) const SHEET: (f64, f64) = (420.0, 297.0);
pub(crate) const MARGIN: f64 = 10.0;
pub(crate) const TITLE_H: f64 = 24.0;
pub(crate) const TITLE_W: f64 = 150.0;
/// Scales tried in order (1:N).
pub const SCALES: [f64; 7] = [50.0, 100.0, 200.0, 250.0, 500.0, 1000.0, 2000.0];

/// The smallest scale at which a sheet shows the lines between the layers of walls and slabs.
pub(crate) const LAYERED: f64 = 50.0;

const STYLE: &str = "\
line,polyline,polygon,circle,path{fill:none;stroke:#000;stroke-linecap:round;stroke-linejoin:round}
text{font-family:Helvetica,Arial,sans-serif;text-anchor:middle;dominant-baseline:central;fill:#000}
.S-GRID *{stroke:#b03030;stroke-width:.13;stroke-dasharray:6 1.5 1 1.5}
.S-GRID circle{stroke-dasharray:none}.S-GRID text{fill:#b03030;stroke:none}
.A-BGND *{stroke:#9a9a9a;stroke-width:.18}.A-BGND text{fill:#8a8a8a;stroke:none}
.S-SLAB-EDGE *{stroke:#777;stroke-width:.18;stroke-dasharray:2 1}
.A-WALL *{stroke-width:.5}.S-COLS *{stroke-width:.5}.S-SLAB *{stroke-width:.5}.S-FNDN *{stroke-width:.5}
.A-LEVEL line{stroke:#555;stroke-width:.13;stroke-dasharray:4 1}
.A-WALL-PRJ *{stroke:#555;stroke-width:.18}
.A-WALL-LAYR *{stroke-width:.1}.A-CLNG *{stroke-width:.25}
.A-DOOR *{stroke-width:.18}.A-GLAZ *{stroke-width:.13}.A-STAIR *,.A-LIFT *,.A-HRAL *{stroke-width:.18}
.A-PRKG *{stroke:#555;stroke-width:.18}
.M-DUCT *{stroke:#1c5fae;stroke-width:.25}.P-PIPE *{stroke:#1a7f45;stroke-width:.25}.E-TRAY *{stroke:#b35a00;stroke-width:.25}.P-STRM *{stroke:#1a6f8f;stroke-width:.25}
.M-HOTW-SUPP *{stroke:#c0392b;stroke-width:.25}.M-HOTW-RETN *{stroke:#1c5fae;stroke-width:.25;stroke-dasharray:1.6 .8}
.M-HOTW-SUPP text{fill:#c0392b;stroke:none}.P-DOMW-COLD *{stroke:#1a7f45;stroke-width:.25}.P-DOMW-COLD text{fill:#1a7f45;stroke:none}.P-DOMW-HOTW *{stroke:#c77700;stroke-width:.25}.P-DOMW-HOTW text{fill:#c77700;stroke:none}.P-SANR-PIPE *{stroke:#7a4a12;stroke-width:.35}.P-SANR-PIPE text{fill:#7a4a12;stroke:none}.M-HVAC-EXHS *{stroke:#2f7f8d;stroke-width:.25;fill:none}.M-HVAC-EXHS text{fill:#2f7f8d;stroke:none}.M-HVAC-SPLY *{stroke:#3b5fc0;stroke-width:.25;fill:none}.M-HVAC-SPLY text{fill:#3b5fc0;stroke:none}.M-HVAC-RETN *{stroke:#b07a1e;stroke-width:.25;fill:none}.M-HVAC-RETN text{fill:#b07a1e;stroke:none}.M-DUCT text{fill:#1c5fae;stroke:none}.P-PIPE text{fill:#1a7f45;stroke:none}.E-TRAY text{fill:#b35a00;stroke:none}.P-STRM text{fill:#1a6f8f;stroke:none}
.A-PRKG text,.A-STAIR text,.A-AREA text,.A-ANNO text,.A-DIMS text,.A-LEVEL text{stroke:none}
.A-DIMS *{stroke-width:.1}
.A-WALL-HATCH *,.S-COLS-HATCH *,.S-SLAB-HATCH *,.S-FNDN-HATCH *{stroke:none}
.f-concrete{fill:#bdbdbd}.f-masonry{fill:url(#masonry)}.f-soft{fill:#f0e2a8}.f-other{fill:#d8d8d8}
.frame{stroke-width:.5}.tb text{text-anchor:start}";

/// The same for work on a building that stands.
const WORKS: &str = "\n.A-DEMO *{stroke:#7a6400;stroke-width:.35;stroke-dasharray:1.6 1}.A-NEWW *{stroke:#a3140f;stroke-width:.35}
.A-DEMO-HATCH *{stroke:none;fill:#ffe04d}.A-NEWW-HATCH *{stroke:none;fill:#f0564a}
.P-PIPE-EXST *{stroke:#8a8a8a;stroke-width:.25}";

/// The same for furniture, in drawings that have some.
const FURNITURE: &str =
    "\n.A-FURN *{stroke:#555;stroke-width:.13}.P-FIXT *{stroke:#1c5fae;stroke-width:.13}";

/// The same for points of water, waste, power, light and data.
const FITTERS: &str = "\n.P-DOMW *{stroke:#1457b8;stroke-width:.2}.P-SANR *{stroke:#7a4a12;stroke-width:.2}.E-POWR *{stroke:#c0271a;stroke-width:.2}
.E-LITE *{stroke:#a06a00;stroke-width:.2}.E-DATA *{stroke:#6b2fa0;stroke-width:.2}
.P-DOMW text{fill:#1457b8;stroke:none}.P-SANR text{fill:#7a4a12;stroke:none}.E-POWR text{fill:#c0271a;stroke:none}.E-LITE text{fill:#a06a00;stroke:none}.E-DATA text{fill:#6b2fa0;stroke:none}";

/// The same for what lies outside the building.
const OUTSIDE: &str = "\n.C-PROP *{stroke:#555;stroke-width:.25;stroke-dasharray:8 1.5 1 1.5 1 1.5}
.C-ROAD *{stroke:#777;stroke-width:.25}.C-BLDG *{stroke:#777;stroke-width:.25}
.L-PVMT *{stroke:#999;stroke-width:.13}.L-WALL *{stroke:#333;stroke-width:.25}.L-POOL *{stroke:#1c7fa8;stroke-width:.18}
.L-TREE *{stroke:#4d8a4a;stroke-width:.13}.L-FURN *{stroke:#777;stroke-width:.13}.L-LITE *{stroke:#b3730a;stroke-width:.18}.A-OVHD *{stroke-width:.18;stroke-dasharray:2 1}.C-SETB *{stroke:#b03030;stroke-width:.18;stroke-dasharray:3 1.5}
.A-ANNO line{stroke-width:.25}";

/// The same for how doors and windows open, and for the rules of a list.
const LIST: &str =
    "\n.A-OPNG *{stroke:#555;stroke-width:.13;stroke-dasharray:2 1}.A-ANNO line{stroke-width:.18}";

/// A landscape sheet, and the scale (1:N) of what is on it if that is given.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paper {
    pub name: &'static str,
    pub size: (f64, f64),
    pub scale: Option<f64>,
}

impl Paper {
    /// From the smallest to the largest.
    pub const ALL: [Paper; 3] = [
        Paper::new("A3", SHEET),
        Paper::new("A2", (594.0, 420.0)),
        Paper::new("A1", (841.0, 594.0)),
    ];

    const fn new(name: &'static str, size: (f64, f64)) -> Paper {
        Paper {
            name,
            size,
            scale: None,
        }
    }

    /// Room for a drawing between border and title.
    pub(crate) fn room(&self) -> (f64, f64) {
        let (w, h) = self.size;
        (w - 2.0 * MARGIN - 10.0, h - 2.0 * MARGIN - TITLE_H - 10.0)
    }

    /// The given scale, else the first in [`SCALES`] at which a `w` × `h` mm drawing fits.
    pub fn fit(&self, w: f64, h: f64) -> f64 {
        let room = self.room();
        let mut all = SCALES.iter().copied();
        let last = SCALES[SCALES.len() - 1];
        (self.scale)
            .or_else(|| all.find(|n| w / n <= room.0 && h / n <= room.1))
            .unwrap_or(last)
    }
}

impl Default for Paper {
    fn default() -> Paper {
        Paper::ALL[0]
    }
}

/// What the title block says beside the name of the drawing: its number, and words with their texts.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stamp {
    pub number: String,
    pub words: Vec<(&'static str, String)>,
    /// Round what is not as it was: see [`crate::revised`].
    pub clouds: Vec<Cloud>,
}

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

pub(crate) fn f(v: f64) -> String {
    let r = (v * 100.0).round() / 100.0;
    let s = format!("{:.2}", if r == 0.0 { 0.0 } else { r });
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

pub(crate) fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// The scale and placement that fit the drawing in the sheet's drawing area.
fn place(d: &Drawing) -> Place {
    let (x0, y0, x1, y1) = d.bounds();
    let (area_w, area_h) = d.paper.room();
    let n = d.paper.fit(x1 - x0, y1 - y0);
    let cx = MARGIN + 5.0 + area_w / 2.0;
    let cy = MARGIN + 5.0 + area_h / 2.0;
    Place {
        n,
        ox: cx - (x0 + x1) / 2.0 / n,
        oy: cy + (y0 + y1) / 2.0 / n,
    }
}

/// What of the model a sheet shows above its title block and beside it: x0, y0, x1, y1.
pub(crate) fn windows(d: &Drawing) -> [[f64; 4]; 2] {
    let pl = place(d);
    let (w, h) = d.paper.size;
    let x = |v: f64| (v - pl.ox) * pl.n;
    let y = |v: f64| (pl.oy - v) * pl.n;
    let title = y(h - MARGIN - TITLE_H);
    [
        [x(MARGIN), title, x(w - MARGIN), y(MARGIN)],
        [x(MARGIN), y(h - MARGIN), x(w - MARGIN - TITLE_W), title],
    ]
}

/// A dimension in paper units: extension lines, dimension line, 45° ticks and the
/// length text above the line, turned to read from the bottom or the right.
fn dim(
    s: &mut String,
    pl: &Place,
    (a, b, off, shift): (Point2, Point2, f64, Point2),
    id: &str,
) -> std::fmt::Result {
    let (pa, pb) = (pl.xy(&a), pl.xy(&b));
    let (dx, dy) = (pb.0 - pa.0, pb.1 - pa.1);
    let l = (dx * dx + dy * dy).sqrt();
    if l < 1e-9 {
        return Ok(());
    }
    let (ux, uy) = (dx / l, dy / l);
    // left normal in the model is (-dy, dx); on paper y flips, so it is (dy, -dx) of the
    // paper direction
    let (nx, ny) = (uy, -ux);
    let o = off / pl.n;
    let (a2, b2) = (
        (pa.0 + nx * o, pa.1 + ny * o),
        (pb.0 + nx * o, pb.1 + ny * o),
    );
    let gap = 0.8 * o.signum();
    let over = 1.0 * o.signum();
    let ext = |p: (f64, f64), q: (f64, f64)| {
        format!(
            "M{},{} L{},{}",
            f(p.0 + nx * gap),
            f(p.1 + ny * gap),
            f(q.0 + nx * over),
            f(q.1 + ny * over)
        )
    };
    let t = 0.8;
    let tick = |p: (f64, f64)| {
        let (tx, ty) = ((ux + nx) * t / 2.0, (uy + ny) * t / 2.0);
        format!(
            "M{},{} L{},{}",
            f(p.0 - tx),
            f(p.1 - ty),
            f(p.0 + tx),
            f(p.1 + ty)
        )
    };
    let (at, ang) = labels::dim_text_at(a, b, off, shift, pl.n);
    let tp = pl.xy(&at);
    writeln!(
        s,
        "<path d=\"{} {} M{},{} L{},{} {} {}\"{id}/><text x=\"{x}\" y=\"{y}\" font-size=\"{}\" transform=\"rotate({r} {x} {y})\">{}</text>",
        ext(pa, a2),
        ext(pb, b2),
        f(a2.0),
        f(a2.1),
        f(b2.0),
        f(b2.1),
        tick(a2),
        tick(b2),
        f(labels::DIM_TEXT),
        crate::dim_text(a, b),
        x = f(tp.0),
        y = f(tp.1),
        r = f(-ang),
    )
}

/// The drawing on paper of a colour without frame and title: the sheet, the place it takes on it
/// (left, top, width, height in mm) and its scale.
pub(crate) fn bare(d: &Drawing, paper: &str) -> (String, [f64; 4], f64) {
    let s = svg(d, "");
    let end = s.find("<g class=\"tb\">").unwrap_or(s.len());
    let s = format!("{}</svg>\n", &s[..end]);
    let s = s.replacen("fill=\"#fff\"/>", &format!("fill=\"#{paper}\"/>"), 1);
    let (pl, (x0, y0, x1, y1)) = (place(d), d.bounds());
    let (a, b) = (pl.xy(&Point2::new(x0, y1)), pl.xy(&Point2::new(x1, y0)));
    let place = [a.0 - 1.0, a.1 - 1.0, b.0 - a.0 + 2.0, b.1 - a.1 + 2.0];
    (s, place, pl.n)
}

/// SVG text of the sheet; `subtitle` goes into the title block (e.g. the model file).
pub fn svg(d: &Drawing, subtitle: &str) -> String {
    stamped(d, subtitle, &Stamp::default())
}

/// As [`svg`], with a number and more words in the title block.
pub fn stamped(d: &Drawing, subtitle: &str, stamp: &Stamp) -> String {
    let pl = place(d);
    let mut s = String::new();
    let furnished = |x: &crate::Prim| ["A-FURN", "P-FIXT"].contains(&x.layer);
    let more = match d.prims.iter().any(furnished) {
        true => FURNITURE,
        false => "",
    };
    let outside = |x: &crate::Prim| crate::outside::LAYERS.contains(&x.layer);
    let site = match d.prims.iter().any(outside) {
        true => OUTSIDE,
        false => "",
    };
    let worked = d
        .prims
        .iter()
        .any(|x| crate::works::LAYERS.contains(&x.layer));
    let mut site = format!("{site}{}", if worked { WORKS } else { "" });
    if d.prims.iter().any(|x| x.layer == JOINTS) {
        site += "\n.A-WALL-PATT *{stroke:#aaa;stroke-width:.1}";
    }
    if d.prims
        .iter()
        .any(|x| crate::fitters::LAYERS.contains(&x.layer))
    {
        site += FITTERS;
    }
    if d.prims.iter().any(|x| x.layer == crate::power::SWITCHED) {
        site += "\n.E-LITE-SWCH *{stroke:#a06a00;stroke-width:.18;stroke-dasharray:1.4 .9}";
    }
    if d.prims.iter().any(|x| x.layer == crate::lux::DAYS) {
        site += "\n.A-LITE-DAYL *{stroke:#b06a00;stroke-width:.18}.A-LITE-DAYL text{fill:#b06a00;stroke:none}";
    }
    if d.prims.iter().any(|x| x.layer == crate::lux::CURVES) {
        site += "\n.E-LITE-LUXX *{stroke:#1457b8;stroke-width:.18}.E-LITE-LUXX text{fill:#1457b8;stroke:none}";
    }
    let fires = ["#3f8f3a", "#c79200", "#d2691e", "#7b3fa0", "#d3122a"];
    let sounds = ["#8a6d3b", "#c79200", "#2a7fb8", "#3f8f3a", "#d3122a"];
    let both =
        (crate::fire::LAYERS.iter().zip(fires)).chain(crate::sound::LAYERS.iter().zip(sounds));
    for (l, c) in both {
        if d.prims.iter().any(|x| x.layer == *l) {
            site +=
                &format!("\n.{l} *{{stroke:{c};stroke-width:.9}}.{l} text{{fill:{c};stroke:none}}");
        }
    }
    if d.prims.iter().any(|x| x.layer == crate::flow::LAYERS[1]) {
        site += "\n.A-EGRS-WAYS *{stroke:#0a7d3c;stroke-width:.3;stroke-dasharray:1.6 .8}.A-EGRS-EXIT *{stroke:#0a7d3c;stroke-width:.5}.A-EGRS-WAYS text,.A-EGRS-EXIT text{fill:#0a7d3c;stroke:none}";
    }
    if d.prims.iter().any(|x| x.layer.starts_with("A-PRKG-")) {
        site += "\n.A-PRKG-WAYS *{stroke:#1b5fb4;stroke-width:.25;fill:none}.A-PRKG-NONE *{stroke:#c02020;stroke-width:.5}";
    }
    if d.prims.iter().any(|x| x.layer.starts_with("A-ACCS")) {
        site += "\n.A-ACCS-WAYS *{stroke:#1b5fb4;stroke-width:.35;fill:none}.A-ACCS-TURN *{stroke:#1b5fb4;stroke-width:.25;fill:none;stroke-dasharray:1.5 1}.A-ACCS-NONE *{stroke:#c02020;stroke-width:.5;fill:none}";
    }
    // the marks of views
    let round = |x: &crate::Prim| x.layer == "A-ANNO" && matches!(x.shape, Shape::Circle(..));
    if !d.prims.iter().any(outside) && d.prims.iter().any(round) {
        site += "\n.A-ANNO circle,.A-ANNO line{stroke-width:.25}";
    }
    // timber with its grain, where there is some
    let grain = d.prims.iter().any(|x| match &x.shape {
        Shape::Hatch(_, m) => ["timber", "stud"].contains(&kin(m)),
        _ => false,
    });
    let grain = match grain {
        true => {
            site += "\n.f-timber{fill:url(#timber)}";
            "<pattern id=\"timber\" width=\"1\" height=\"1\" patternUnits=\"userSpaceOnUse\" patternTransform=\"rotate(-45)\">\
             <rect width=\"1\" height=\"1\" fill=\"#ecd0a0\"/><line x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\" stroke=\"#a06a28\" stroke-width=\".12\"/></pattern>"
        }
        false => "",
    };
    let on_list = [
        "A-ANNO",
        "A-DIMS",
        "A-DOOR",
        "A-GLAZ",
        "A-OPNG",
        "A-WALL-PRJ",
        "A-AREA",
    ];
    // parts of a storey on the sheet of areas
    let part = |x: &crate::Prim| x.layer == "A-AREA" && matches!(x.shape, Shape::Polygon(..));
    if d.prims.iter().any(part) {
        site += "\n.A-AREA polygon{stroke:#1457b8;stroke-width:.3}";
    }
    let list = match d.prims.iter().all(|x| on_list.contains(&x.layer)) {
        true => LIST,
        false => "",
    };
    let _ = write!(
        s,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}mm\" height=\"{h}mm\" viewBox=\"0 0 {w} {h}\">\n\
         <title>{t}</title>\n<style>\n{STYLE}{more}{site}{list}\n</style>\n\
         <defs><pattern id=\"masonry\" width=\"1.2\" height=\"1.2\" patternUnits=\"userSpaceOnUse\" patternTransform=\"rotate(45)\">\
         <rect width=\"1.2\" height=\"1.2\" fill=\"#efe3d8\"/><line x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1.2\" stroke=\"#8a5a3c\" stroke-width=\".15\"/></pattern>{grain}</defs>\n\
         <rect width=\"{w}\" height=\"{h}\" fill=\"#fff\"/>\n",
        w = d.paper.size.0,
        h = d.paper.size.1,
        t = esc(&d.title)
    );
    if d.within {
        let (r, b) = (d.paper.size.0 - MARGIN, d.paper.size.1 - MARGIN);
        let _ = writeln!(
            s,
            "<clipPath id=\"sheet\"><path d=\"M{MARGIN},{MARGIN}H{r}V{}H{}V{b}H{MARGIN}Z\"/></clipPath>",
            b - TITLE_H,
            r - TITLE_W
        );
    }
    let first = crate::works::LAYERS.into_iter().chain([JOINTS]);
    for layer in first.chain(LAYERS).chain(crate::fitters::LAYERS) {
        // lines a tenth of a millimetre apart on paper are a blot
        if layer == "A-WALL-LAYR" && pl.n > LAYERED {
            continue;
        }
        let prims: Vec<_> = d.prims.iter().filter(|p| p.layer == layer).collect();
        if prims.is_empty() {
            continue;
        }
        // cut off at the edge of the sheet and round the title
        let cut = d.within && crate::outside::LAYERS.contains(&layer);
        let clip = match cut {
            true => " clip-path=\"url(#sheet)\"",
            false => "",
        };
        let _ = writeln!(s, "<g class=\"{layer}\"{clip}>");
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
                    let c = match kin(class) {
                        "concrete" | "masonry" => class.as_str(),
                        "timber" | "stud" => "timber",
                        "wool" | "eps" | "xps" => "soft",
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
                        pl.xy(&Point2::new(c.x + r * t.cosine(), c.y + r * t.sine()))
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
                Shape::Dim(a, b, off, t) => dim(&mut s, &pl, (*a, *b, *off, *t), &id),
                Shape::Text(c, h, t) => {
                    let (x, y) = pl.xy(c);
                    // paper size of the text: model height at 1:100, never larger than a
                    // grid bubble at small scales
                    let size = text_size(*h, pl.n);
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
    s += &drawn(&title_block(d, subtitle, stamp));
    s.push_str("</svg>\n");
    s
}

/// A line or text of the border, the title block or the cover, in mm on paper from its upper left corner.
#[derive(Debug, Clone, PartialEq)]
pub enum Mark {
    /// Upper left corner and size.
    Frame((f64, f64), (f64, f64)),
    Rule((f64, f64), (f64, f64)),
    Text {
        at: (f64, f64),
        size: f64,
        /// The text starts there; else it stands around it. Its middle is at that height.
        left: bool,
        text: String,
    },
    Cloud(Cloud),
}

/// Radius of the bulges of a cloud, for each mm of their chord.
const ROUND: f64 = 0.6;

/// The same as DXF has it: the tangent of a quarter of the angle of the arc.
pub fn bulge() -> f64 {
    // the half chord over the radius is the sine of half that angle
    let sine: f64 = 0.5 / ROUND;
    let half = sine.arctangent2((1.0 - sine * sine).sqrt());
    (half / 2.0).tangent()
}

/// Border and title block of a drawing.
pub fn title_block(d: &Drawing, subtitle: &str, stamp: &Stamp) -> Vec<Mark> {
    // a table has no scale, nor has a diagram
    let scale = match d.free || d.prims.iter().all(|x| x.layer == "A-ANNO") {
        true => String::new(),
        false => {
            let n = scale(d).to_string();
            say::say(&d.language, "Scale 1:{0} ({1})", &[&n, d.paper.name]) + " · "
        }
    };
    let below = format!("{scale}{subtitle}");
    let mut all = block(d.paper.size, &d.title, &below, stamp, &d.language);
    all.extend(stamp.clouds.iter().cloned().map(Mark::Cloud));
    all
}

/// Border and title block of a sheet of size `w` × `h`.
pub(crate) fn block(
    (w, h): (f64, f64),
    title: &str,
    below: &str,
    stamp: &Stamp,
    language: &str,
) -> Vec<Mark> {
    let (tx, ty) = (w - MARGIN - TITLE_W, h - MARGIN - TITLE_H);
    // columns of the words and of the number
    let last = if stamp.number.is_empty() { 0.0 } else { 20.0 };
    let more = if stamp.words.is_empty() { 0.0 } else { 52.0 };
    let wide = TITLE_W - last - more;
    let fit = |t: &str, most: f64, room: f64| {
        let long = t.chars().count().max(1) as f64 * 0.55;
        (room / long).min(most)
    };
    let line = |x: f64, y: f64, size: f64, t: &str| Mark::Text {
        at: (x, y),
        size,
        left: true,
        text: t.to_string(),
    };
    let from = "bimowl · generated from the model, do not edit";
    let mut out = vec![
        Mark::Frame((MARGIN, MARGIN), (w - 2.0 * MARGIN, h - 2.0 * MARGIN)),
        Mark::Frame((tx, ty), (TITLE_W, TITLE_H)),
        line(tx + 4.0, ty + 7.0, fit(title, 4.0, wide - 6.0), title),
        line(tx + 4.0, ty + 14.0, fit(below, 2.5, wide - 6.0), below),
        line(tx + 4.0, ty + 20.0, 2.0, say::word(language, from)),
    ];
    let at = tx + wide;
    let rule = |x: f64| Mark::Rule((x, ty), (x, ty + TITLE_H));
    if more > 0.0 {
        out.push(rule(at));
    }
    if last > 0.0 {
        out.push(rule(at + more));
    }
    let row = TITLE_H / stamp.words.len().max(3) as f64;
    for (i, (w, t)) in stamp.words.iter().enumerate() {
        let y = ty + row * (i as f64 + 0.5);
        out.push(line(at + 2.0, y, 1.8, say::word(language, w)));
        out.push(line(at + 11.0, y, fit(t, 2.5, more - 13.0), t));
    }
    if last > 0.0 {
        out.push(Mark::Text {
            at: (at + more + last / 2.0, ty + TITLE_H / 2.0),
            size: 8.0,
            left: false,
            text: stamp.number.clone(),
        });
    }
    out
}

/// One mark as SVG.
pub(crate) fn mark(m: &Mark, line: &str) -> String {
    match m {
        Mark::Frame((x, y), (w, h)) => format!(
            "<rect class=\"frame\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"#000\"/>",
            f(*x),
            f(*y),
            f(*w),
            f(*h)
        ),
        Mark::Rule(a, b) => format!(
            "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"{line}/>",
            f(a.0),
            f(a.1),
            f(b.0),
            f(b.1)
        ),
        Mark::Text { at, size, text, .. } => format!(
            "<text x=\"{}\" y=\"{}\" font-size=\"{}\">{}</text>",
            f(at.0),
            f(at.1),
            f(*size),
            esc(text)
        ),
        Mark::Cloud(all) => {
            let mut s = String::from("<path d=\"");
            for (i, a) in all.iter().enumerate() {
                let b = all[(i + 1) % all.len()];
                if i == 0 {
                    let _ = write!(s, "M{},{}", f(a.0), f(a.1));
                }
                let r = ROUND * (b.0 - a.0).hypotenuse(b.1 - a.1);
                let _ = write!(s, " A{r},{r} 0 0 1 {},{}", f(b.0), f(b.1), r = f(r));
            }
            s + " Z\"/>"
        }
    }
}

/// Border and title block as SVG: texts that start at their point in one group, the number after it.
pub(crate) fn drawn(all: &[Mark]) -> String {
    let mut s = String::from("<g class=\"tb\">\n");
    let middle = |m: &&Mark| matches!(m, Mark::Text { left: false, .. });
    let cloud = |m: &&Mark| matches!(m, Mark::Cloud(_));
    for m in all.iter().filter(|m| !middle(m) && !cloud(m)) {
        s += &mark(m, " stroke-width=\".25\"");
        s.push('\n');
    }
    s.push_str("</g>\n");
    for m in all.iter().filter(middle) {
        let _ = writeln!(s, "<g>{}</g>", mark(m, ""));
    }
    if all.iter().any(|m| cloud(&m)) {
        s.push_str(
            "<style>.cloud path{stroke:#c0282d;stroke-width:.4}</style>\n<g class=\"cloud\">\n",
        );
        for m in all.iter().filter(cloud) {
            s += &mark(m, "");
            s.push('\n');
        }
        s.push_str("</g>\n");
    }
    s
}

/// A point of the drawing on the sheet, in mm from its upper left corner.
pub(crate) fn onto_sheet(d: &Drawing) -> impl Fn(&Point2) -> (f64, f64) {
    let pl = place(d);
    move |q| pl.xy(q)
}

/// A point of the sheet (mm from its upper left corner) in the drawing, for writers that keep the
/// true size of the building.
pub fn from_sheet(d: &Drawing) -> impl Fn((f64, f64)) -> Point2 {
    let pl = place(d);
    move |(x, y)| Point2::new((x - pl.ox) * pl.n, (pl.oy - y) * pl.n)
}

/// The scale `svg` chooses for a drawing (1:N).
/// Paper size (mm) of model text `h` at 1:`n`: model height at 1:100, never larger than a
/// grid bubble at small scales, never below 1.2 mm.
pub fn text_size(h: f64, n: f64) -> f64 {
    (h / 100.0).min(h / n * 2.0).max(1.2)
}

pub fn scale(d: &Drawing) -> f64 {
    place(d).n
}
