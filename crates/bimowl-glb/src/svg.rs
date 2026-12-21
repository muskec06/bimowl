// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Axonometric SVG preview: an isometric view from the south-west, painter's order by face,
//! faces hidden behind nearer faces dropped with a coverage raster so the file stays small.
//! Consecutive faces of one element share a `<g data-id="<element id>">` (an element can
//! appear in several groups, so `data-id`, not `id`). Coordinates are whole pixels.

use super::{Shape, colour};
use bimowl_core::model::{Point2, Project};
use std::fmt::Write;

/// Width of the drawing in pixels (height follows the model).
pub const WIDTH: f64 = 1200.0;
const MARGIN: f64 = 20.0;
/// Fewest new pixels a face must add to be drawn.
const MIN_PIXELS: usize = 10;

/// Result of [`write`].
pub struct Preview {
    pub svg: String,
    pub elements: usize,
    pub faces: usize,
}

struct Face {
    /// Rings in screen units before scaling (outer first).
    rings: Vec<Vec<(f64, f64)>>,
    depth: f64,
    shade: f64,
}

const S2: f64 = std::f64::consts::SQRT_2;

fn screen(p: Point2, z: f64) -> (f64, f64) {
    ((p.x - p.y) / S2, -(p.x + p.y + 2.0 * z) / 6f64.sqrt())
}

fn depth(p: Point2, z: f64) -> f64 {
    p.x + p.y - z
}

fn faces(s: &Shape) -> Vec<Face> {
    let mut out = Vec::new();
    for so in &s.solids {
        let cap: Vec<Vec<(f64, f64)>> = std::iter::once(&so.outer)
            .chain(&so.holes)
            .map(|r| r.iter().map(|&p| screen(p, so.z1)).collect())
            .collect();
        let n = so.outer.len().max(1) as f64;
        let c = so.outer.iter().fold(Point2::default(), |a, p| {
            Point2::new(a.x + p.x / n, a.y + p.y / n)
        });
        out.push(Face {
            rings: cap,
            depth: depth(c, so.z1),
            shade: 1.0,
        });
        for (ring, outward) in
            std::iter::once((&so.outer, true)).chain(so.holes.iter().map(|h| (h, false)))
        {
            let k = ring.len();
            for i in 0..k {
                let (a, b) = (ring[i], ring[(i + 1) % k]);
                let (dx, dy) = (b.x - a.x, b.y - a.y);
                let len = (dx * dx + dy * dy).sqrt();
                if len < 1e-9 {
                    continue;
                }
                let (nx, ny) = if outward {
                    (dy / len, -dx / len)
                } else {
                    (-dy / len, dx / len)
                };
                if nx + ny >= -1e-9 {
                    continue; // faces away from the viewer
                }
                let quad = vec![
                    screen(a, so.z0),
                    screen(b, so.z0),
                    screen(b, so.z1),
                    screen(a, so.z1),
                ];
                let m = Point2::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
                out.push(Face {
                    rings: vec![quad],
                    depth: depth(m, (so.z0 + so.z1) / 2.0),
                    shade: 0.72 * nx * nx + 0.86 * ny * ny,
                });
            }
        }
    }
    out
}

/// Coverage raster: marks the pixel centres a face covers; true if any was still free.
struct Raster {
    w: usize,
    h: usize,
    px: Vec<bool>,
}

impl Raster {
    fn cover(&mut self, rings: &[Vec<(f64, f64)>]) -> usize {
        let ys = rings.iter().flatten().map(|p| p.1);
        let (y0, y1) = ys.fold((f64::MAX, f64::MIN), |(a, b), y| (a.min(y), b.max(y)));
        let mut fresh = 0;
        let (r0, r1) = (
            (y0 - 0.5).ceil().max(0.0) as usize,
            ((y1 - 0.5).floor().max(-1.0) + 1.0).min(self.h as f64) as usize,
        );
        let mut xs = Vec::new();
        for row in r0..r1 {
            let y = row as f64 + 0.5;
            xs.clear();
            for r in rings {
                for i in 0..r.len() {
                    let (a, b) = (r[i], r[(i + 1) % r.len()]);
                    if (a.1 <= y) != (b.1 <= y) {
                        xs.push(a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0));
                    }
                }
            }
            xs.sort_by(f64::total_cmp);
            for pair in xs.chunks(2) {
                if let [xa, xb] = pair {
                    let c0 = (xa - 0.5).ceil().max(0.0) as usize;
                    let c1 = (((xb - 0.5).floor() + 1.0).max(0.0) as usize).min(self.w);
                    for col in c0..c1 {
                        let p = &mut self.px[row * self.w + col];
                        if !*p {
                            *p = true;
                            fresh += 1;
                        }
                    }
                }
            }
        }
        fresh
    }
}

fn hex(c: [u8; 3], f: f64) -> String {
    let k = |v: u8| ((f64::from(v) * f).round().clamp(0.0, 255.0)) as u8;
    format!("#{:02x}{:02x}{:02x}", k(c[0]), k(c[1]), k(c[2]))
}

/// Preview of `p` (or one level of it).
pub fn write(p: &Project, level: Option<&str>) -> Preview {
    write_geometry(p, &bimowl_geom::build(p), level)
}

/// Like [`write`], with the geometry given (an imported file brings its own).
pub fn write_geometry(p: &Project, g: &bimowl_geom::Geometry, level: Option<&str>) -> Preview {
    let shapes = super::shapes(g, level);
    let mut elems: Vec<(usize, Vec<Face>, f64)> = shapes
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let f = faces(s);
            let d = if f.is_empty() {
                0.0
            } else {
                f.iter().map(|x| x.depth).sum::<f64>() / f.len() as f64
            };
            (i, f, d)
        })
        .collect();
    // bounds in screen units
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for (_, fs, _) in &elems {
        for pt in fs.iter().flat_map(|f| f.rings.iter().flatten()) {
            x0 = x0.min(pt.0);
            x1 = x1.max(pt.0);
            y0 = y0.min(pt.1);
            y1 = y1.max(pt.1);
        }
    }
    if x0 > x1 {
        (x0, y0, x1, y1) = (0.0, 0.0, 1.0, 1.0);
    }
    let scale = (WIDTH - 2.0 * MARGIN) / (x1 - x0).max(1e-9);
    let height = ((y1 - y0) * scale + 2.0 * MARGIN).ceil();
    let to_px = |q: (f64, f64)| ((q.0 - x0) * scale + MARGIN, (q.1 - y0) * scale + MARGIN);
    for (_, fs, _) in &mut elems {
        for f in fs.iter_mut() {
            for r in &mut f.rings {
                for q in r.iter_mut() {
                    *q = to_px(*q);
                }
            }
            f.rings.iter_mut().for_each(|r| r.dedup());
        }
    }
    // all faces near → far; keep the ones that still show something
    let mut all: Vec<(usize, Face)> = Vec::new();
    for (i, fs, _) in elems {
        all.extend(fs.into_iter().map(|f| (i, f)));
    }
    all.sort_by(|a, b| a.1.depth.total_cmp(&b.1.depth).then(a.0.cmp(&b.0)));
    let mut raster = Raster {
        w: WIDTH as usize,
        h: height as usize,
        px: vec![false; WIDTH as usize * height as usize],
    };
    // a face that adds fewer than MIN_PIXELS new pixels is noise at this size
    all.retain(|(_, f)| raster.cover(&f.rings) >= MIN_PIXELS);
    let mut fills: Vec<String> = Vec::new();
    let mut body = String::new();
    let mut drawn = std::collections::BTreeSet::new();
    let mut open: Option<usize> = None;
    for (i, f) in all.iter().rev() {
        let s = &shapes[*i];
        if open != Some(*i) {
            if open.is_some() {
                body += "</g>\n";
            }
            let _ = write!(body, "<g data-id=\"{}\">", s.id.as_str());
            open = Some(*i);
            drawn.insert(*i);
        }
        let fill = hex(colour(&s.material), f.shade);
        let c = fills.iter().position(|x| *x == fill).unwrap_or_else(|| {
            fills.push(fill);
            fills.len() - 1
        });
        let _ = write!(body, "<path class=\"f{c}\" d=\"");
        for r in &f.rings {
            let mut last = (i64::MIN, i64::MIN);
            let mut k = 0;
            for q in r {
                let q = (q.0.round() as i64, q.1.round() as i64);
                if q == last {
                    continue;
                }
                if k == 0 {
                    let _ = write!(body, "M{} {}l", q.0, q.1);
                } else {
                    // relative steps: short numbers, sign doubles as separator
                    let (dx, dy) = (q.0 - last.0, q.1 - last.1);
                    let sep = if k > 1 && dx >= 0 { " " } else { "" };
                    let _ = write!(body, "{sep}{dx}{}{dy}", if dy >= 0 { " " } else { "" });
                }
                last = q;
                k += 1;
            }
            body.push('z');
        }
        body += "\"/>";
    }
    if open.is_some() {
        body += "</g>\n";
    }
    let (n_el, n_f) = (drawn.len(), all.len());
    let mut style = String::new();
    for (k, f) in fills.iter().enumerate() {
        let _ = write!(style, ".f{k}{{fill:{f}}}");
    }
    let title = p.name.replace(['<', '>', '&'], "");
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {height}\" width=\"{w}\" height=\"{height}\">\n<title>{title}{}</title>\n<style>{style}</style>\n<rect width=\"100%\" height=\"100%\" fill=\"#ffffff\"/>\n<g stroke=\"#3a3a3a\" stroke-width=\"0.4\" stroke-linejoin=\"round\" fill-rule=\"evenodd\">\n{body}</g>\n</svg>\n",
        level.map_or(String::new(), |l| format!(" {l}")),
        w = WIDTH,
    );
    Preview {
        svg,
        elements: n_el,
        faces: n_f,
    }
}
