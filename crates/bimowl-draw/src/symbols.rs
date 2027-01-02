// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Furniture seen from above, drawn by hand: one drawing in the measures of the piece, used
//! wherever such a piece stands. `x` runs to the right of its middle, `y` from its back to its
//! front, both in mm.

use bimowl_core::math::Exact;
use bimowl_core::model::Mm;
use std::fmt::Write;

/// The colours of a piece by what is made of them, as `rrggbb`.
pub(crate) struct Colours<'a>(pub &'a dyn Fn(&str) -> String);

/// A colour `k` nearer to white (or, below 0, to black).
pub(crate) fn tone(c: &str, k: f64) -> String {
    let to = if k < 0.0 { 0.0 } else { 255.0 };
    let part = |i: usize| {
        let v = c.get(i..i + 2).and_then(|x| u8::from_str_radix(x, 16).ok());
        let v = f64::from(v.unwrap_or(0));
        (v + (to - v) * k.abs()).round() as u8
    };
    format!("{:02x}{:02x}{:02x}", part(0), part(2), part(4))
}

/// Whole mm are fine enough.
fn i(v: Mm) -> i64 {
    v.round() as i64
}

struct Pen {
    s: String,
}

type Span = (Mm, Mm);

/// A box with round corners.
fn rounded(x: Span, y: Span, r: Mm) -> String {
    let r = r.min((x.1 - x.0) / 2.0).min((y.1 - y.0) / 2.0).max(0.0);
    let (a, b, c, d, r) = (i(x.0), i(x.1), i(y.0), i(y.1), i(r));
    if r == 0 {
        return format!("M{a},{c}H{b}V{d}H{a}Z");
    }
    format!(
        "M{},{c}H{}Q{b},{c} {b},{}V{}Q{b},{d} {},{d}H{}Q{a},{d} {a},{}V{}Q{a},{c} {},{c}Z",
        a + r,
        b - r,
        c + r,
        d - r,
        b - r,
        a + r,
        d - r,
        c + r,
        a + r
    )
}

fn circle((x, y): (Mm, Mm), r: Mm) -> String {
    oval((x, y), r, r)
}

fn oval((x, y): (Mm, Mm), a: Mm, b: Mm) -> String {
    let (x, y, a, b) = (i(x), i(y), i(a), i(b));
    format!(
        "M{},{y}A{a},{b} 0 1 1 {},{y}A{a},{b} 0 1 1 {},{y}Z",
        x - a,
        x + a,
        x - a
    )
}

/// A cushion: sides that bow in a little between full corners.
fn pillow(c: (Mm, Mm), w: Mm, h: Mm, turn: f64) -> String {
    let (s, k) = turn.to_radians().sine_cosine();
    let at = |u: f64, v: f64| {
        let (u, v) = (u * w / 2.0, v * h / 2.0);
        format!("{},{}", i(c.0 + u * k - v * s), i(c.1 + u * s + v * k))
    };
    format!(
        "M{}Q{} {}Q{} {}Q{} {}Q{} {}Z",
        at(-1.0, -1.0),
        at(0.0, -0.92),
        at(1.0, -1.0),
        at(0.94, 0.0),
        at(1.0, 1.0),
        at(0.0, 0.92),
        at(-1.0, 1.0),
        at(-0.94, 0.0),
        at(-1.0, -1.0)
    )
}

impl Pen {
    fn fill(&mut self, colour: &str, d: &str) {
        let _ = write!(self.s, "<path fill=\"#{colour}\" d=\"{d}\"/>");
    }

    /// Filled, without an edge.
    fn flat(&mut self, colour: &str, d: &str) {
        let _ = write!(
            self.s,
            "<path fill=\"#{colour}\" stroke=\"none\" d=\"{d}\"/>"
        );
    }

    fn line(&mut self, colour: &str, width: Mm, d: &str) {
        let _ = write!(
            self.s,
            "<path fill=\"none\" stroke=\"#{colour}\" stroke-width=\"{}\" d=\"{d}\"/>",
            i(width)
        );
    }

    /// Wood: a few long lines along the longer side.
    fn grain(&mut self, colour: &str, x: Span, y: Span) {
        let (w, d) = (x.1 - x.0, y.1 - y.0);
        let mut all = String::new();
        let along = w >= d;
        let (long, wide) = if along { (w, d) } else { (d, w) };
        let n = ((wide / 90.0) as usize).clamp(2, 9);
        for k in 1..n {
            let at = wide * k as f64 / n as f64;
            // none starts or bends quite like the next
            let from = long * (0.04 + 0.21 * f64::from((k * 7 % 5) as u32) / 5.0);
            let to = long * (0.97 - 0.25 * f64::from((k * 3 % 4) as u32) / 4.0);
            let bow = wide / n as f64 * (0.25 - 0.5 * f64::from((k % 2) as u32));
            let p = |u: Mm, v: Mm| match along {
                true => format!("{},{}", i(x.0 + u), i(y.0 + v)),
                false => format!("{},{}", i(x.0 + v), i(y.0 + u)),
            };
            let _ = write!(
                all,
                "M{}Q{} {}",
                p(from, at),
                p((from + to) / 2.0, at + bow),
                p(to, at)
            );
        }
        self.line(&tone(colour, -0.13), 5.0, &all);
    }

    /// Leaves from a middle, long and short, light and dark.
    fn leaves(&mut self, colour: &str, c: (Mm, Mm), r: Mm, n: usize) {
        for k in 0..n {
            let t = 137.5 * k as f64;
            let (s, u) = t.to_radians().sine_cosine();
            let out = r * [1.0, 0.82, 0.93, 0.7][k % 4] * (1.0 - 0.35 * k as f64 / n as f64);
            let at =
                |a: Mm, b: Mm| format!("{},{}", i(c.0 + a * u - b * s), i(c.1 + a * s + b * u));
            let b = out * 0.21;
            let d = format!(
                "M{}Q{} {}Q{} {}Z",
                at(r * 0.06, 0.0),
                at(out * 0.5, b * 1.7),
                at(out, 0.0),
                at(out * 0.5, -b * 1.7),
                at(r * 0.06, 0.0)
            );
            let light = [0.0, 0.16, -0.12, 0.08][k % 4] + 0.12 * k as f64 / n as f64;
            self.fill(&tone(colour, light), &d);
            let rib = format!("M{}L{}", at(r * 0.08, 0.0), at(out * 0.86, 0.0));
            self.line(&tone(colour, 0.38), 5.0, &rib);
        }
    }

    /// A coat hanger with something on it, across a rail that runs along `x`.
    fn hangers(&mut self, c: &Colours, x: Span, y: Span) {
        let mid = (y.0 + y.1) / 2.0;
        let steel = (c.0)("steel");
        let half = (y.1 - y.0) / 2.0 - 20.0;
        let clothes = [
            "linen", "accent", "fabric", "steel", "carpet", "leaf", "clay",
        ];
        let mut at = x.0 + 60.0;
        let mut k = 0;
        while at < x.1 - 40.0 {
            // one hangs askew now and then
            let lean = [0.0, 9.0, -7.0, 3.0, -12.0][k % 5];
            let wide = [38.0, 30.0, 44.0, 26.0][k % 4];
            let col = tone(&(c.0)(clothes[k * 3 % 7]), 0.12);
            let h = half * [1.0, 0.9, 0.96][k % 3];
            let d = format!(
                "M{},{}Q{},{} {},{}L{},{}Q{},{} {},{}Z",
                i(at + lean - wide / 3.0),
                i(mid - h),
                i(at + lean),
                i(mid - h - 14.0),
                i(at + lean + wide / 3.0),
                i(mid - h),
                i(at - lean + wide / 2.0),
                i(mid + h),
                i(at - lean),
                i(mid + h + 12.0),
                i(at - lean - wide / 2.0),
                i(mid + h)
            );
            self.fill(&col, &d);
            at += [70.0, 58.0, 82.0, 64.0, 95.0][k % 5];
            k += 1;
        }
        let d = format!("M{},{}H{}", i(x.0 + 20.0), i(mid), i(x.1 - 20.0));
        self.line(&tone(&steel, -0.25), 16.0, &d);
    }

    /// A tap at a wall that reaches forward.
    fn tap(&mut self, colour: &str, (x, y): (Mm, Mm), reach: Mm) {
        self.fill(colour, &rounded((x - 12.0, x + 12.0), (y, y + reach), 12.0));
        self.fill(colour, &circle((x, y + 8.0), 24.0));
    }

    /// Folds of cloth: soft lines across a box.
    fn folds(&mut self, colour: &str, x: Span, y: Span) {
        let (w, d) = (x.1 - x.0, y.1 - y.0);
        let p = |u: f64, v: f64| format!("{},{}", i(x.0 + u * w), i(y.0 + v * d));
        let all = [
            [(0.06, 0.30), (0.20, 0.42), (0.34, 0.34)],
            [(0.62, 0.22), (0.78, 0.36), (0.94, 0.28)],
            [(0.12, 0.78), (0.26, 0.62), (0.44, 0.70)],
            [(0.56, 0.86), (0.72, 0.66), (0.90, 0.74)],
            [(0.44, 0.40), (0.52, 0.55), (0.49, 0.72)],
        ];
        let mut s = String::new();
        for [a, b, c] in all {
            let _ = write!(s, "M{}Q{} {}", p(a.0, a.1), p(b.0, b.1), p(c.0, c.1));
        }
        self.line(colour, 9.0, &s);
    }
}

/// The drawing of a piece (`None`: its parts tell more than a drawing of its own would) and the
/// outline that throws its shadow.
/// `side`: 1 where the short arm of a corner piece is at the right hand, else -1.
pub(crate) fn symbol(
    shape: &str,
    (w, d, h): (Mm, Mm, Mm),
    side: f64,
    c: &Colours,
) -> Option<(String, String)> {
    let half = w / 2.0;
    let all = (-half, half);
    let mut p = Pen { s: String::new() };
    let of = |w: &str| (c.0)(w);
    let mut shadow = rounded(all, (0.0, d), 40.0);
    match shape {
        "sofa" => sofa(&mut p, c, w, d),
        "corner-sofa" => shadow = corner_sofa(&mut p, c, w, d, side),
        "corner-kitchen" => shadow = corner_kitchen(&mut p, c, w, d, side),
        "office-chair" => {
            let (m, s) = (of("fabric"), of("steel"));
            let (mid, r) = ((0.0, d / 2.0), half.min(d / 2.0));
            let mut star = String::new();
            for k in 0..5 {
                let (s, c) = (72.0 * f64::from(k) + 18.0).to_radians().sine_cosine();
                let _ = write!(star, "M0,{}L{},{}", i(mid.1), i(r * c), i(mid.1 + r * s));
            }
            p.line(&s, 38.0, &star);
            let seat = rounded((65.0 - half, half - 65.0), (100.0, d - 20.0), 110.0);
            p.fill(&m, &seat);
            let back = rounded((80.0 - half, half - 80.0), (25.0, 105.0), 45.0);
            p.fill(&tone(&m, -0.18), &back);
            for s in [-1.0, 1.0] {
                let x = s * (half - 55.0);
                p.fill(
                    "3a3a3c",
                    &rounded((x - 25.0, x + 25.0), (d * 0.36, d * 0.76), 25.0),
                );
            }
            shadow = seat;
        }
        "open-wardrobe" => {
            let m = of("wood");
            p.fill(&tone(&m, 0.6), &rounded(all, (0.0, d), 0.0));
            for x in [(-half, 25.0 - half), (half - 25.0, half)] {
                p.fill(&m, &rounded(x, (0.0, d), 0.0));
            }
            p.hangers(c, (25.0 - half, half - 25.0), (12.0, d));
            p.fill(&m, &rounded(all, (0.0, 14.0), 0.0));
            shadow = rounded(all, (0.0, d), 0.0);
        }
        "washer" => {
            let m = of("ceramic");
            p.fill(&m, &rounded(all, (0.0, d), 25.0));
            p.fill(
                &tone(&m, -0.06),
                &rounded((20.0 - half, half - 20.0), (d - 105.0, d - 25.0), 8.0),
            );
            p.fill(&of("steel"), &circle((half - 90.0, d - 65.0), 24.0));
            let mid = (0.0, (d - 105.0) / 2.0);
            p.fill(&tone(&m, -0.04), &circle(mid, 190.0));
            p.fill(&tone(&of("glass"), -0.12), &circle(mid, 145.0));
            p.line(
                "ffffff",
                12.0,
                &format!(
                    "M-95,{y}A95,95 0 0 1 -20,{z}",
                    y = i(mid.1 - 20.0),
                    z = i(mid.1 - 93.0)
                ),
            );
        }
        "lounger" => {
            let m = of("linen");
            p.fill(&of("wood"), &rounded(all, (0.0, d), 30.0));
            let inner = (45.0 - half, half - 45.0);
            p.fill(&m, &rounded(inner, (20.0, d * 0.36), 30.0));
            p.fill(&tone(&m, 0.2), &rounded(inner, (d * 0.36, d - 20.0), 30.0));
        }
        "parasol" => {
            // one wants to see what stands under it
            let (r, mid) = (half.min(d / 2.0), (0.0, d / 2.0));
            let m = tone(&of("linen"), -0.35);
            p.line(&m, 12.0, &circle(mid, r));
            p.line(&m, 12.0, &circle(mid, 30.0));
            shadow = String::new();
        }
        "bench" => {
            let m = of("wood");
            for k in 0..5 {
                let y = d * 0.1 + d * 0.9 * f64::from(k) / 5.0;
                p.fill(&m, &rounded(all, (y, y + d * 0.16), 0.0));
            }
            p.fill(&tone(&m, -0.15), &rounded(all, (0.0, 28.0), 0.0));
        }
        "balcony-set" => {
            let m = of("wood");
            shadow = String::new();
            for s in [-1.0, 1.0] {
                let span = |a: Mm, b: Mm| ((s * a).min(s * b), (s * a).max(s * b));
                let y = (d / 2.0 - 215.0, d / 2.0 + 215.0);
                let seat = rounded(span(half - 420.0, half), y, 60.0);
                p.fill(&m, &seat);
                let mut slats = String::new();
                for k in 1..6 {
                    let x = i(s * (half - 420.0 + 66.0 * f64::from(k)));
                    let _ = write!(slats, "M{x},{}V{}", i(y.0 + 20.0), i(y.1 - 20.0));
                }
                p.line(&tone(&m, -0.25), 9.0, &slats);
                p.fill(&tone(&m, -0.2), &rounded(span(half - 45.0, half), y, 22.0));
                shadow += &seat;
            }
            let (mid, r) = ((0.0, d / 2.0), (d / 2.0).min(half * 0.4));
            p.fill(&tone(&m, 0.15), &circle(mid, r));
            p.line(&tone(&m, -0.1), 9.0, &circle(mid, r - 25.0));
            vase(&mut p, c, mid, r * 0.45);
            shadow += &circle(mid, r);
        }
        "radiator" => {
            let m = of("steel");
            p.fill(&m, &rounded(all, (d * 0.3, d), 0.0));
            let mid = d * 0.65;
            p.line(
                &tone(&m, -0.35),
                9.0,
                &format!("M{},{y}H{}", i(20.0 - half), i(half - 20.0), y = i(mid)),
            );
        }
        "meter" => {
            let m = of("steel");
            p.fill(&m, &rounded(all, (d * 0.3, d * 0.7), 0.0));
            p.fill(&tone(&m, -0.3), &circle((0.0, d / 2.0), d * 0.45));
        }
        "manifold" => {
            let m = of("steel");
            p.fill(&m, &rounded(all, (0.0, d), 0.0));
            // a stub for each way out
            let n = ((w - 100.0) / 100.0).max(1.0) as i32;
            for k in 0..n {
                let x = f64::from(2 * k + 1 - n) * 50.0;
                p.fill(&tone(&m, -0.4), &circle((x, d / 2.0), 18.0));
            }
        }
        "fuseboard" => {
            let m = of("steel");
            p.fill(&m, &rounded(all, (0.0, d), 0.0));
            p.fill(&tone(&m, -0.5), &rounded(all, (d * 0.6, d), 0.0));
        }
        "cooler" => {
            let m = of("ceramic");
            p.fill(&m, &rounded(all, (0.0, d), 25.0));
            let y = i(d * 0.75);
            let slot = format!("M{},{y}H{}", i(40.0 - half), i(half - 40.0));
            p.line(&tone(&m, -0.35), 9.0, &slot);
        }
        "air-unit" => {
            let m = of("steel");
            p.fill(&m, &rounded(all, (0.0, d), 0.0));
            // two ways of air that cross
            let (l, r) = (i(60.0 - half), i(half - 60.0));
            let (a, b) = (i(60.0), i(d - 60.0));
            p.line(
                &tone(&m, -0.5),
                9.0,
                &format!("M{l},{a}L{r},{b}M{l},{b}L{r},{a}"),
            );
        }
        "boiler" | "tank" => {
            let m = of("ceramic");
            p.fill(&m, &rounded(all, (0.0, d), 25.0));
            p.line(
                &tone(&m, -0.35),
                9.0,
                &circle((0.0, d / 2.0), d.min(w) * 0.22),
            );
        }
        "planter" => {
            let m = of("clay");
            p.fill(&m, &rounded(all, (0.0, d), 20.0));
            p.fill(
                &tone(&m, -0.45),
                &rounded((25.0 - half, half - 25.0), (25.0, d - 25.0), 10.0),
            );
            let n = (w / (d * 0.6)).round().max(1.0);
            for k in 0..n as usize {
                let x = -half + w * (k as f64 + 0.5) / n;
                let y = d * [0.45, 0.58, 0.5][k % 3];
                let size = d * [0.52, 0.44, 0.48][k % 3];
                p.leaves(
                    &tone(&of("leaf"), [0.0, 0.12, -0.08][k % 3]),
                    (x, y),
                    size,
                    9,
                );
            }
        }
        "armchair" => {
            let m = of("fabric");
            let arm = (w * 0.17).min(150.0);
            // a shell round the back and both sides
            let shell = format!(
                "M{a},{f}V{r}Q{a},0 {l},0H{k}Q{b},0 {b},{r}V{f}Q{b},{d} {e},{d}H{g}Q{a},{d} {a},{f}Z",
                a = i(-half),
                b = i(half),
                f = i(d - 60.0),
                r = i(d * 0.42),
                l = i(-half * 0.45),
                k = i(half * 0.45),
                d = i(d),
                e = i(half - 60.0),
                g = i(60.0 - half),
            );
            p.fill(&tone(&m, -0.1), &shell);
            let inner = (arm - half, half - arm);
            p.fill(&m, &rounded(inner, (d * 0.2, d + 0.0), 70.0));
            p.line(
                &tone(&m, -0.14),
                8.0,
                &rounded(
                    (inner.0 + 35.0, inner.1 - 35.0),
                    (d * 0.2 + 35.0, d - 35.0),
                    50.0,
                ),
            );
            let size = (w * 0.44).min(400.0);
            let col = of("accent");
            p.fill(&col, &pillow((0.0, d * 0.3), size, size * 0.5, 4.0));
            shadow = shell;
        }
        "chair" => {
            let m = of("fabric");
            let seat = format!(
                "M{a},{t}Q{a},{y} {k},{y}H{l}Q{b},{y} {b},{t}L{q},{r}Q{q},{d} {n},{d}H{o}Q{s},{d} {s},{r}Z",
                a = i(-half * 0.86),
                b = i(half * 0.86),
                t = i(d * 0.3),
                y = i(d * 0.1),
                k = i(-half * 0.5),
                l = i(half * 0.5),
                q = i(half),
                s = i(-half),
                r = i(d * 0.86),
                n = i(half * 0.72),
                o = i(-half * 0.72),
                d = i(d)
            );
            p.fill(&m, &seat);
            // a round back
            let back = format!(
                "M{a},{t}Q{e},0 0,0Q{f},0 {b},{t}L{g},{u}Q{h},{v} 0,{v}Q{j},{v} {k},{u}Z",
                a = i(-half),
                b = i(half),
                t = i(d * 0.32),
                e = i(-half * 0.95),
                f = i(half * 0.95),
                g = i(half * 0.92),
                k = i(-half * 0.92),
                u = i(d * 0.37),
                v = i(d * 0.13),
                h = i(half * 0.8),
                j = i(-half * 0.8),
            );
            p.fill(&tone(&m, -0.18), &back);
            shadow = format!("{seat}{back}");
        }
        "coffee-table" => {
            let m = of("wood");
            p.fill(&m, &rounded(all, (0.0, d), 30.0));
            p.grain(&m, all, (0.0, d));
            books(&mut p, c, (half * 0.45, d * 0.42));
            bowl(&mut p, &of("clay"), (-half * 0.45, d * 0.55), 90.0);
        }
        "table" => {
            let m = of("wood");
            p.fill(&m, &rounded(all, (0.0, d), 25.0));
            p.grain(&m, all, (0.0, d));
            vase(&mut p, c, (0.0, d / 2.0), (d * 0.24).min(210.0));
        }
        "round-table" => {
            let r = half.min(d / 2.0);
            let mid = (0.0, d / 2.0);
            let m = of(if h < 600.0 { "stone" } else { "wood" });
            p.fill(&m, &circle(mid, r));
            p.line(&tone(&m, 0.35), 10.0, &circle(mid, r - 30.0));
            if h < 600.0 {
                books(&mut p, c, (r * 0.3, d / 2.0 - r * 0.25));
                bowl(
                    &mut p,
                    &of("clay"),
                    (-r * 0.35, d / 2.0 + r * 0.25),
                    r * 0.2,
                );
            } else {
                vase(&mut p, c, mid, (r * 0.28).min(150.0));
            }
            shadow = circle(mid, r);
        }
        "bed" => bed(&mut p, c, w, d),
        "nightstand" => {
            let m = of("wood");
            p.fill(&m, &rounded(all, (0.0, d), 15.0));
            let at = (half * 0.1, d * 0.45);
            let r = half.min(d / 2.0) * 0.62;
            p.fill(&tone(&of("shade"), 0.1), &circle(at, r));
            p.flat(&tone(&of("shade"), 0.65), &circle(at, r * 0.55));
        }
        "wardrobe" => {
            let m = of("wood");
            p.fill(&m, &rounded(all, (0.0, d), 0.0));
            p.fill(
                &tone(&m, 0.55),
                &rounded((25.0 - half, half - 25.0), (20.0, d - 45.0), 0.0),
            );
            p.hangers(c, (25.0 - half, half - 25.0), (20.0, d - 45.0));
            let n = (w / 500.0).round().max(1.0);
            let mut doors = String::new();
            for k in 1..n as usize {
                let x = i(-half + w * k as f64 / n);
                let _ = write!(doors, "M{x},{}V{}", i(d - 45.0), i(d));
            }
            p.line(&tone(&m, -0.4), 8.0, &doors);
            shadow = rounded(all, (0.0, d), 0.0);
        }
        "shelf" => {
            let m = of("wood");
            p.fill(&m, &rounded(all, (0.0, d), 0.0));
            p.flat(
                &tone(&m, -0.25),
                &rounded((20.0 - half, half - 20.0), (12.0, d - 12.0), 0.0),
            );
            // books stand with their backs to the front
            let looks = ["accent", "linen", "steel", "clay", "fabric", "leaf"];
            let (mut x, mut k) = (28.0 - half, 0usize);
            while x < half - 60.0 {
                let t = [32.0, 22.0, 45.0, 28.0, 38.0][k % 5];
                let deep = d * [0.72, 0.6, 0.78, 0.66][k % 4];
                if k % 11 < 8 {
                    let col = tone(&of(looks[k * 5 % 6]), 0.1);
                    p.fill(&col, &rounded((x, x + t), (d - 20.0 - deep, d - 20.0), 0.0));
                }
                x += t + 2.0;
                k += 1;
            }
            shadow = rounded(all, (0.0, d), 0.0);
        }
        "lowboard" => {
            let m = of("wood");
            p.fill(&m, &rounded(all, (0.0, d), 8.0));
            p.grain(&m, all, (0.0, d));
            if w > 1300.0 {
                let screen = (w * 0.62).min(1450.0) / 2.0;
                p.fill("2b2b2d", &rounded((-screen, screen), (50.0, 95.0), 10.0));
            }
            vase(&mut p, c, (half - 160.0, d / 2.0), 130.0);
        }
        "kitchen" => {
            top(&mut p, c, all, d);
            // where the model has them: hob and sink a third from either end
            if w >= 900.0 {
                hob(&mut p, -half / 2.0, d);
                sink(&mut p, c, half / 2.0, d);
            }
            if w >= 2000.0 {
                board(&mut p, c, (0.0, d * 0.52));
            }
            shadow = rounded(all, (0.0, d), 0.0);
        }
        "desk" => {
            let m = of("wood");
            p.fill(&m, &rounded(all, (0.0, d), 12.0));
            p.grain(&m, all, (0.0, d));
            // a screen, keys, a lamp and a note book
            let s = of("steel");
            p.fill(
                "2b2b2d",
                &rounded((-270.0, 270.0), (d * 0.16, d * 0.16 + 35.0), 8.0),
            );
            p.fill(
                &tone(&s, 0.55),
                &rounded((-210.0, 170.0), (d * 0.58, d * 0.58 + 125.0), 14.0),
            );
            p.fill(
                &tone(&s, 0.55),
                &rounded((215.0, 275.0), (d * 0.58, d * 0.58 + 105.0), 30.0),
            );
            if w >= 1200.0 {
                let at = (180.0 - half, d * 0.3);
                p.fill(&of("shade"), &circle(at, 85.0));
                p.flat(&tone(&of("shade"), 0.6), &circle(at, 45.0));
                let x = half - 230.0;
                p.fill(
                    &of("accent"),
                    &rounded((x, x + 150.0), (d * 0.4, d * 0.4 + 210.0), 8.0),
                );
            }
        }
        "toilet" => {
            let m = of("ceramic");
            let r = half.min(d / 3.0);
            p.fill(&m, &rounded((30.0 - half, half - 30.0), (0.0, 170.0), 35.0));
            p.flat(
                &tone(&m, -0.22),
                &rounded((-35.0, 35.0), (70.0, 100.0), 14.0),
            );
            let bowl = |r: Mm, from: Mm, to: Mm| {
                let (r, a, b) = (i(r), i(from), i(to));
                let (k, m) = (i(from + (to - from) * 0.42), i(from + (to - from) * 1.02));
                let q = i(r as f64 * 0.8);
                format!(
                    "M-{q},{a}H{q}Q{r},{a} {r},{k}Q{r},{m} 0,{b}Q-{r},{m} -{r},{k}Q-{r},{a} -{q},{a}Z"
                )
            };
            let outer = bowl(r, 165.0, d);
            p.fill(&m, &outer);
            p.fill(&tone(&m, -0.07), &bowl(r - 48.0, 235.0, d - 50.0));
            shadow = format!(
                "{}{outer}",
                rounded((30.0 - half, half - 30.0), (0.0, 170.0), 35.0)
            );
        }
        "basin" => {
            let (m, s) = (of("ceramic"), of("steel"));
            p.fill(&tone(&of("wood"), 0.1), &rounded(all, (0.0, d), 12.0));
            let (a, b) = ((w * 0.42).min(330.0), d * 0.38);
            let mid = (0.0, d * 0.56);
            p.fill(&m, &oval(mid, a, b));
            p.fill(&tone(&m, -0.08), &oval(mid, a - 32.0, b - 32.0));
            p.fill(&s, &circle((0.0, d * 0.62), 20.0));
            p.tap(&s, (0.0, 20.0), d * 0.36);
        }
        "bath" => {
            let (m, s) = (of("ceramic"), of("steel"));
            p.fill(&m, &rounded(all, (0.0, d), 45.0));
            let r = i(d / 2.0 - 75.0);
            let tub = |k: Mm| {
                let r = r as f64 - k;
                format!(
                    "M{a},{t}H{e}A{r},{r} 0 0 1 {e},{b}H{a}Q{l},{b} {l},{n}V{v}Q{l},{t} {a},{t}Z",
                    a = i(70.0 + k + 90.0 - half),
                    l = i(70.0 + k - half),
                    e = i(half - 75.0 - r - k),
                    t = i(d / 2.0 - r),
                    b = i(d / 2.0 + r),
                    n = i(d / 2.0 + r - 90.0),
                    v = i(d / 2.0 - r + 90.0),
                    r = i(r)
                )
            };
            p.fill(&tone(&m, -0.05), &tub(0.0));
            p.fill(&tone(&of("glass"), 0.35), &tub(55.0));
            p.fill(&s, &circle((230.0 - half, d / 2.0), 22.0));
            // the tap at the foot
            let y = d / 2.0;
            p.fill(
                &s,
                &rounded((18.0 - half, 150.0 - half), (y - 12.0, y + 12.0), 12.0),
            );
            p.fill(&s, &circle((35.0 - half, y - 60.0), 20.0));
            p.fill(&s, &circle((35.0 - half, y + 60.0), 20.0));
        }
        "shower" => {
            let (m, s) = (of("ceramic"), of("steel"));
            p.fill(&m, &rounded(all, (0.0, d), 20.0));
            p.fill(
                &tone(&m, -0.05),
                &rounded((45.0 - half, half - 45.0), (45.0, d - 45.0), 30.0),
            );
            let mid = (0.0, d / 2.0);
            // falls to the drain
            let mut falls = String::new();
            for (x, y) in [(-1.0, 45.0), (1.0, 45.0), (-1.0, d - 45.0), (1.0, d - 45.0)] {
                let _ = write!(falls, "M{},{}L0,{}", i(x * (half - 45.0)), i(y), i(mid.1));
            }
            p.line(&tone(&m, -0.16), 6.0, &falls);
            p.fill(&s, &circle(mid, 42.0));
            p.fill(&tone(&s, 0.3), &circle((0.0, 190.0), 115.0));
            p.line(&s, 8.0, "M0,20V75");
            p.line(
                &tone(&of("glass"), -0.35),
                22.0,
                &format!("M{},{}H{}", i(-half), i(d - 8.0), i(half)),
            );
        }
        "rug" => {
            let m = of("carpet");
            let fringe = if w > 900.0 { 45.0 } else { 0.0 };
            let mut ends = String::new();
            let mut y = 25.0;
            while fringe > 0.0 && y < d - 10.0 {
                let _ = write!(
                    ends,
                    "M{},{}h{}M{},{}h{}",
                    i(-half),
                    i(y),
                    i(fringe),
                    i(half),
                    i(y),
                    -i(fringe)
                );
                y += 40.0;
            }
            p.line(&tone(&m, -0.06), 10.0, &ends);
            let x = (fringe - half, half - fringe);
            p.fill(&m, &rounded(x, (0.0, d), 0.0));
            let step = (w.min(d) * 0.06).clamp(50.0, 120.0);
            for (k, wide) in [(1.0, 22.0), (1.6, 8.0)] {
                let e = step * k;
                p.line(
                    &tone(&m, -0.13),
                    wide,
                    &rounded((x.0 + e, x.1 - e), (e, d - e), 0.0),
                );
            }
            // a loose net of lozenges
            let (inner, e) = (x.1 - 2.4 * step, 2.4 * step);
            let (nx, ny) = (
                ((2.0 * inner) / 380.0).round().max(1.0),
                ((d - 2.0 * e) / 380.0).round().max(1.0),
            );
            let (sx, sy) = (2.0 * inner / nx, (d - 2.0 * e) / ny);
            let mut net = String::new();
            for a in 0..nx as usize {
                for b in 0..ny as usize {
                    let (x, y) = (-inner + (a as f64 + 0.5) * sx, e + (b as f64 + 0.5) * sy);
                    let (u, v) = (sx * 0.4, sy * 0.4);
                    let _ = write!(
                        net,
                        "M{},{}L{},{} {},{} {},{}Z",
                        i(x - u),
                        i(y),
                        i(x),
                        i(y - v),
                        i(x + u),
                        i(y),
                        i(x),
                        i(y + v)
                    );
                }
            }
            p.line(&tone(&m, -0.09), 9.0, &net);
            shadow = String::new();
        }
        "floor-lamp" => {
            let (r, mid) = (half.min(d / 2.0), (0.0, d / 2.0));
            let m = of("shade");
            p.fill(&m, &circle(mid, r));
            p.flat(&tone(&m, 0.45), &circle(mid, r * 0.62));
            p.fill(&of("steel"), &circle(mid, r * 0.12));
            shadow = circle(mid, r);
        }
        "pendant" => {
            // hangs over what one wants to see
            let (r, mid) = (half.min(d / 2.0), (0.0, d / 2.0));
            let m = tone(&of("shade"), -0.35);
            p.line(&m, 10.0, &circle(mid, r));
            p.line(&m, 10.0, &circle(mid, r * 0.2));
            shadow = String::new();
        }
        "plant" => {
            let (r, mid) = (half.min(d / 2.0), (0.0, d / 2.0));
            p.fill(&of("clay"), &circle(mid, r * 0.5));
            p.leaves(&of("leaf"), mid, r, 13);
            shadow = circle(mid, r * 0.72);
        }
        _ => return None,
    }
    Some((p.s, shadow))
}

fn sofa(p: &mut Pen, c: &Colours, w: Mm, d: Mm) {
    let m = (c.0)("fabric");
    let half = w / 2.0;
    let arm = 170.0_f64.min(w / 6.0);
    let back = (d * 0.24).min(230.0);
    p.fill(
        &tone(&m, -0.12),
        &rounded((-half, half), (0.0, back + 40.0), 60.0),
    );
    let inner = (arm - half, half - arm);
    let n = ((inner.1 - inner.0) / 800.0).round().max(1.0);
    let step = (inner.1 - inner.0) / n;
    for k in 0..n as usize {
        let x = inner.0 + step * k as f64;
        let x = (x + 4.0, x + step - 4.0);
        p.fill(&m, &rounded(x, (back * 0.8, d), 55.0));
        let seam = rounded((x.0 + 32.0, x.1 - 32.0), (back + 120.0, d - 32.0), 40.0);
        p.line(&tone(&m, -0.12), 7.0, &seam);
        // a loose cushion at the back
        p.fill(
            &tone(&m, 0.18),
            &rounded(x, (back * 0.45, back + 95.0), 65.0),
        );
    }
    for s in [-1.0, 1.0] {
        let (a, b) = (s * half, s * (half - arm));
        p.fill(
            &tone(&m, -0.06),
            &rounded((a.min(b), a.max(b)), (20.0, d - 15.0), 60.0),
        );
    }
    if w > 1500.0 {
        let (y, e) = (back + 90.0, inner.1);
        let (a, b) = ((c.0)("accent"), (c.0)("linen"));
        p.fill(&b, &pillow((-e + 190.0, y + 20.0), 390.0, 190.0, 14.0));
        p.fill(&a, &pillow((e - 210.0, y + 10.0), 400.0, 200.0, -17.0));
        p.fill(
            &tone(&a, 0.45),
            &pillow((e - 480.0, y + 45.0), 330.0, 170.0, 8.0),
        );
        // a throw over one end, with its fringe
        let t = tone(&a, 0.25);
        let x = (-half * 0.52, -half * 0.52 + 330.0);
        p.fill(&t, &rounded(x, (back + 130.0, d + 12.0), 14.0));
        p.folds(&tone(&t, -0.18), x, (back + 140.0, d));
    }
}

/// A box of a corner piece whose short arm is at `side`.
fn sided(side: f64, a: Mm, b: Mm) -> Span {
    ((side * a).min(side * b), (side * a).max(side * b))
}

/// The outline of a corner piece whose arms are `a` deep.
fn ell(half: Mm, d: Mm, a: Mm, side: f64, r: Mm) -> String {
    let v = [
        (-half, 0.0),
        (half, 0.0),
        (half, d),
        (half - a, d),
        (half - a, a),
        (-half, a),
    ];
    let mut s = String::new();
    for (k, q) in v.iter().enumerate() {
        let (before, after) = (v[(k + 5) % 6], v[(k + 1) % 6]);
        let near = |o: (Mm, Mm)| {
            let l = (o.0 - q.0).hypotenuse(o.1 - q.1);
            let k = (r / l).min(0.5);
            format!(
                "{},{}",
                i(side * (q.0 + (o.0 - q.0) * k)),
                i(q.1 + (o.1 - q.1) * k)
            )
        };
        let letter = if k == 0 { "M" } else { "L" };
        let _ = write!(
            s,
            "{letter}{}Q{},{} {}",
            near(before),
            i(side * q.0),
            i(q.1),
            near(after)
        );
    }
    s + "Z"
}

fn corner_sofa(p: &mut Pen, c: &Colours, w: Mm, d: Mm, side: f64) -> String {
    let m = (c.0)("fabric");
    let (half, a) = (w / 2.0, 950.0_f64.min(d).min(w));
    let (back, arm) = (a * 0.24, 170.0);
    let span = |a: Mm, b: Mm| sided(side, a, b);
    let whole = ell(half, d, a, side, 60.0);
    p.fill(&tone(&m, -0.12), &whole);
    // the seat of the short arm, then those of the long one
    let dark = tone(&m, -0.12);
    let wing = span(half - a + 4.0, half - back * 0.8);
    p.fill(&m, &rounded(wing, (back * 0.8, d - 8.0), 55.0));
    p.line(
        &dark,
        7.0,
        &rounded(
            (wing.0 + 32.0, wing.1 - 32.0),
            (back + 120.0, d - 40.0),
            40.0,
        ),
    );
    let long = 2.0 * half - a - arm;
    let n = (long / 800.0).round().max(1.0);
    let step = long / n;
    for k in 0..n as usize {
        let x = arm - half + step * k as f64;
        let x = span(x + 4.0, x + step - 4.0);
        p.fill(&m, &rounded(x, (back * 0.8, a), 55.0));
        p.line(
            &dark,
            7.0,
            &rounded((x.0 + 32.0, x.1 - 32.0), (back + 120.0, a - 32.0), 40.0),
        );
        p.fill(
            &tone(&m, 0.18),
            &rounded(x, (back * 0.45, back + 95.0), 65.0),
        );
    }
    p.fill(
        &tone(&m, 0.18),
        &rounded(
            span(half - back - 95.0, half - back * 0.45),
            (back + 60.0, d * 0.62),
            65.0,
        ),
    );
    p.fill(
        &tone(&m, -0.06),
        &rounded(span(-half, arm - half), (20.0, a - 15.0), 60.0),
    );
    let (x, l) = ((c.0)("accent"), (c.0)("linen"));
    let at = |x: Mm, y: Mm| (side * x, y);
    p.fill(
        &l,
        &pillow(
            at(half - back - 190.0, back + 130.0),
            400.0,
            230.0,
            40.0 * side,
        ),
    );
    p.fill(
        &x,
        &pillow(
            at(half - back - 420.0, back + 105.0),
            380.0,
            190.0,
            12.0 * side,
        ),
    );
    p.fill(
        &tone(&x, 0.45),
        &pillow(
            at(arm - half + 210.0, back + 105.0),
            380.0,
            190.0,
            -14.0 * side,
        ),
    );
    let t = tone(&x, 0.25);
    let y = (d - 420.0, d - 120.0);
    let q = span(half - a - 8.0, half - back - 60.0);
    p.fill(&t, &rounded(q, y, 14.0));
    p.folds(&tone(&t, -0.18), q, y);
    whole
}

fn corner_kitchen(p: &mut Pen, c: &Colours, w: Mm, d: Mm, side: f64) -> String {
    let (half, a) = (w / 2.0, 600.0_f64.min(d).min(w));
    let whole = ell(half, d, a, side, 1.0);
    let m = (c.0)("stone");
    p.fill(&m, &whole);
    let span = |a: Mm, b: Mm| sided(side, a, b);
    let wood = (c.0)("wood");
    p.flat(&wood, &rounded(span(-half, half - a), (a - 22.0, a), 0.0));
    p.flat(
        &wood,
        &rounded(span(half - a, half - a + 22.0), (a - 22.0, d), 0.0),
    );
    sink(p, c, -side * a / 2.0, a);
    if d - a >= 600.0 {
        // the hob lies in the short arm, its front to the room
        let (x, y) = (side * (half - a / 2.0), (a + d) / 2.0);
        p.fill(
            "2f3032",
            &rounded(
                (x - a / 2.0 + 60.0, x + a / 2.0 - 60.0),
                (y - 290.0, y + 290.0),
                14.0,
            ),
        );
        for (u, v, r) in [
            (-110.0, -140.0, 78.0),
            (110.0, -140.0, 100.0),
            (-110.0, 130.0, 95.0),
            (110.0, 130.0, 72.0),
        ] {
            p.line("9a9ca0", 7.0, &circle((x + u, y + v), r));
            p.line("77797d", 6.0, &circle((x + u, y + v), r * 0.55));
        }
    }
    if half - a > 900.0 {
        board(p, c, (side * (half - a - 250.0), a * 0.5));
    }
    whole
}

fn bed(p: &mut Pen, c: &Colours, w: Mm, d: Mm) {
    let (m, l) = ((c.0)("fabric"), (c.0)("linen"));
    let half = w / 2.0;
    p.fill(&tone(&m, -0.1), &rounded((-half, half), (0.0, d), 35.0));
    p.fill(&tone(&m, -0.2), &rounded((-half, half), (0.0, 85.0), 35.0));
    p.fill(
        &l,
        &rounded((25.0 - half, half - 25.0), (85.0, d - 20.0), 45.0),
    );
    let n = if w > 1100.0 { 2 } else { 1 };
    let step = w / f64::from(n);
    for k in 0..n {
        let x = -half + step * (f64::from(k) + 0.5);
        let tilt = if k == 0 { -2.0 } else { 3.0 };
        let wide = (step - 110.0).min(720.0);
        p.fill(&tone(&l, -0.03), &pillow((x, 320.0), wide, 430.0, tilt));
        let s = format!(
            "M{},300Q{},345 {},305M{},400Q{},370 {},395",
            i(x - wide * 0.24),
            i(x),
            i(x + wide * 0.22),
            i(x - wide * 0.12),
            i(x),
            i(x + wide * 0.1)
        );
        p.line(&tone(&l, -0.13), 8.0, &s);
    }
    // the cover, turned back at the head
    let x = (4.0 - half, half - 4.0);
    let y = d * 0.31;
    p.fill(&tone(&m, 0.1), &rounded(x, (y, d - 4.0), 40.0));
    let edge = format!(
        "M{a},{t}Q0,{u} {b},{t}V{v}Q0,{q} {a},{v}Z",
        a = i(x.0),
        b = i(x.1),
        t = i(y),
        u = i(y - 26.0),
        v = i(y + 210.0),
        q = i(y + 245.0)
    );
    p.fill(&l, &edge);
    p.folds(&tone(&m, -0.1), x, (y + 240.0, d - 420.0));
    // a throw across the foot
    let a = (c.0)("accent");
    let t = (d - 520.0, d - 130.0);
    p.fill(&a, &rounded((x.0 - 6.0, x.1 + 6.0), t, 12.0));
    p.folds(&tone(&a, -0.18), x, t);
    p.line(
        &tone(&a, 0.35),
        9.0,
        &format!(
            "M{},{}H{}M{},{}H{}",
            i(x.0),
            i(t.0 + 45.0),
            i(x.1),
            i(x.0),
            i(t.1 - 45.0),
            i(x.1)
        ),
    );
}

fn books(p: &mut Pen, c: &Colours, (x, y): (Mm, Mm)) {
    let col = [(c.0)("accent"), (c.0)("linen")];
    p.fill(
        &col[0],
        &rounded((x - 150.0, x + 150.0), (y - 110.0, y + 110.0), 6.0),
    );
    p.fill(&col[1], &pillowed((x + 8.0, y - 4.0), 230.0, 170.0, 11.0));
}

/// A plain box, turned.
fn pillowed(c: (Mm, Mm), w: Mm, h: Mm, turn: f64) -> String {
    let (s, k) = turn.to_radians().sine_cosine();
    let at = |u: f64, v: f64| {
        let (u, v) = (u * w / 2.0, v * h / 2.0);
        format!("{},{}", i(c.0 + u * k - v * s), i(c.1 + u * s + v * k))
    };
    format!(
        "M{}L{} {} {}Z",
        at(-1.0, -1.0),
        at(1.0, -1.0),
        at(1.0, 1.0),
        at(-1.0, 1.0)
    )
}

fn bowl(p: &mut Pen, colour: &str, at: (Mm, Mm), r: Mm) {
    p.fill(colour, &circle(at, r));
    p.flat(&tone(colour, -0.25), &circle(at, r * 0.72));
}

fn vase(p: &mut Pen, c: &Colours, at: (Mm, Mm), r: Mm) {
    p.fill(&(c.0)("clay"), &circle(at, r * 0.5));
    p.leaves(&(c.0)("leaf"), at, r, 8);
}

/// The top of a counter, and the doors under its edge.
fn top(p: &mut Pen, c: &Colours, x: Span, d: Mm) {
    let m = (c.0)("stone");
    p.fill(&m, &rounded(x, (0.0, d), 0.0));
    p.flat(&tone(&(c.0)("wood"), 0.0), &rounded(x, (d - 22.0, d), 0.0));
    let n = ((x.1 - x.0) / 600.0).round().max(1.0);
    let mut s = String::new();
    for k in 1..n as usize {
        let at = i(x.0 + (x.1 - x.0) * k as f64 / n);
        let _ = write!(s, "M{at},{}V{}", i(d - 22.0), i(d));
    }
    p.line(&tone(&m, -0.45), 6.0, &s);
}

fn hob(p: &mut Pen, x: Mm, d: Mm) {
    p.fill(
        "2f3032",
        &rounded((x - 290.0, x + 290.0), (60.0, d - 60.0), 14.0),
    );
    let (a, b) = (60.0 + (d - 120.0) * 0.28, 60.0 + (d - 120.0) * 0.72);
    for (u, v, r) in [
        (-140.0, a, 78.0),
        (-140.0, b, 100.0),
        (130.0, a, 95.0),
        (130.0, b, 72.0),
    ] {
        let r = r * (d / 600.0).min(1.0);
        p.line("9a9ca0", 7.0, &circle((x + u, v), r));
        p.line("77797d", 6.0, &circle((x + u, v), r * 0.55));
    }
}

fn sink(p: &mut Pen, c: &Colours, x: Mm, d: Mm) {
    let s = (c.0)("steel");
    p.fill(
        &tone(&s, 0.35),
        &rounded((x - 260.0, x + 260.0), (95.0, d - 80.0), 30.0),
    );
    p.fill(
        &tone(&s, 0.1),
        &rounded((x - 235.0, x + 40.0), (120.0, d - 105.0), 45.0),
    );
    // the drainer
    let mut lines = String::new();
    for k in 0..5 {
        let at = i(x + 80.0 + 36.0 * f64::from(k));
        let _ = write!(lines, "M{at},140V{}", i(d - 125.0));
    }
    p.line(&tone(&s, -0.1), 6.0, &lines);
    p.fill(&tone(&s, -0.3), &circle((x - 97.0, d * 0.5), 24.0));
    p.tap(&tone(&s, -0.15), (x - 97.0, 40.0), 190.0);
}

/// A chopping board with something on it.
fn board(p: &mut Pen, c: &Colours, (x, y): (Mm, Mm)) {
    let m = tone(&(c.0)("wood"), 0.15);
    p.fill(
        &m,
        &rounded((x - 170.0, x + 170.0), (y - 110.0, y + 110.0), 25.0),
    );
    for (u, v, r) in [(-70.0, 20.0, 42.0), (15.0, -25.0, 38.0), (30.0, 50.0, 34.0)] {
        p.fill(&(c.0)("accent"), &circle((x + u, y + v), r));
    }
    p.leaves(&(c.0)("leaf"), (x + 105.0, y), 55.0, 6);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bimowl_core::model::PIECES;

    #[test]
    fn every_piece_has_a_drawing_or_is_known_to_have_none() {
        let colours = |_: &str| "a08060".to_string();
        let mut none = Vec::new();
        for (shape, [w, d, h]) in PIECES {
            // small, usual and large ones
            for k in [0.6, 1.0, 1.7] {
                for side in [-1.0, 1.0] {
                    let size = (w * k, d * k, h);
                    let Some((s, shadow)) = symbol(shape, size, side, &Colours(&colours)) else {
                        none.push(shape);
                        continue;
                    };
                    let all = s + &shadow;
                    assert!(
                        !all.contains("NaN") && !all.contains("inf"),
                        "{shape}: {all}"
                    );
                    assert!(!all.contains('.'), "whole mm: {shape}");
                }
            }
        }
        none.dedup();
        // a box is drawn as its outline
        assert_eq!(none, ["art", "mirror", "panel", "curtain", "box"]);
    }

    #[test]
    fn tones_go_to_white_and_black() {
        assert_eq!(tone("804020", 1.0), "ffffff");
        assert_eq!(tone("804020", -0.5), "402010");
        assert_eq!(tone("804020", 0.0), "804020");
    }
}
