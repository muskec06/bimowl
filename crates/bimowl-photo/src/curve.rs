// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The light of a lamp by angle as a picture (SVG): straight down is down, the farther from the middle the
//! more candela; along the lamp a full line, across it a dashed one.

use crate::Photo;
use bimowl_math::Exact;
use std::fmt::Write;

/// The outermost ring, px.
const OUT: f64 = 180.0;
const MID: f64 = 240.0;
/// Degrees from one point of the line to the next.
const EVERY: u32 = 2;

/// A round number of candela for one ring, so that 3 to 5 of them hold all.
fn ring(most: f64) -> f64 {
    let mut ten = 1.0;
    while ten * 50.0 < most {
        ten *= 10.0;
    }
    let steps = [1.0, 2.0, 2.5, 5.0, 10.0];
    let one = steps.into_iter().map(|s| s * ten);
    one.into_iter().find(|s| s * 5.0 >= most).unwrap_or(ten)
}

fn escaped(s: &str) -> String {
    let plain = s.chars().filter(|c| !c.is_control());
    let plain: String = plain.take(60).collect();
    plain
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Its picture, 480 px wide.
pub fn svg(x: &Photo) -> String {
    let one = ring(x.brightest().max(1.0));
    let rings = (x.brightest() / one).ceil().max(1.0);
    let place = |turn: f64, r: f64| {
        let (s, c) = turn.to_radians().sine_cosine();
        (MID + r * s, MID + r * c)
    };
    let mut out = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"480\" height=\"520\" viewBox=\"0 0 480 520\" font-family=\"sans-serif\" font-size=\"11\">\n<rect width=\"480\" height=\"520\" fill=\"#fff\"/>\n<g fill=\"none\" stroke=\"#d5d8dc\">\n",
    );
    for k in 1..=rings as u32 {
        let r = OUT * f64::from(k) / rings;
        let _ = writeln!(out, "<circle cx=\"{MID}\" cy=\"{MID}\" r=\"{r:.1}\"/>");
    }
    for turn in (0..360).step_by(30) {
        let (px, py) = place(f64::from(turn), OUT);
        let _ = writeln!(out, "<path d=\"M{MID} {MID}L{px:.1} {py:.1}\"/>");
    }
    out.push_str("</g>\n<g fill=\"#4b5563\" text-anchor=\"middle\">\n");
    for turn in (0..360).step_by(30) {
        let (px, py) = place(f64::from(turn), OUT + 16.0);
        let up = turn.min(360 - turn);
        let _ = writeln!(
            out,
            "<text x=\"{px:.1}\" y=\"{:.1}\">{up}°</text>",
            py + 4.0
        );
    }
    for k in 1..=rings as u32 {
        // beside the line of 90 degrees, on white
        let r = OUT * f64::from(k) / rings;
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" stroke=\"#fff\" stroke-width=\"3\" paint-order=\"stroke\">{}</text>",
            MID + r,
            MID - 5.0,
            f64::from(k) * one
        );
    }
    out.push_str("</g>\n");
    let line = |around: f64| {
        let turns = (0..360).step_by(EVERY as usize).map(f64::from);
        let all = turns.map(|t| {
            let (side, up) = if t <= 180.0 {
                (around, t)
            } else {
                (around + 180.0, 360.0 - t)
            };
            let (px, py) = place(t, OUT * x.candela(side, up) / (rings * one));
            format!("{px:.1} {py:.1}")
        });
        format!("M{}Z", all.collect::<Vec<_>>().join("L"))
    };
    let style = "fill=\"none\" stroke-width=\"2\" stroke-linejoin=\"round\"";
    if !x.even() {
        let _ = writeln!(
            out,
            "<path d=\"{}\" {style} stroke=\"#b45309\" stroke-dasharray=\"6 4\"/>",
            line(90.0)
        );
    }
    let _ = writeln!(
        out,
        "<path d=\"{}\" {style} stroke=\"#1d4ed8\"/>",
        line(0.0)
    );
    let what = if x.even() {
        "the same all round"
    } else {
        "full line along the lamp, dashed across it"
    };
    let name = if x.name.is_empty() { "lamp" } else { &x.name };
    let _ = writeln!(
        out,
        "<text x=\"24\" y=\"486\" font-size=\"13\">{}</text>\n<text x=\"24\" y=\"504\" fill=\"#4b5563\">{:.0} lm, candela by angle, {what}</text>\n</svg>",
        escaped(name),
        x.lumens
    );
    out
}
