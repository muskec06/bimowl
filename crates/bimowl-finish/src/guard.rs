// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! What an image model changed that it was not asked to: things moved, recoloured, of another
//! material, or new. Light and fine texture may change; that is what it is for.
// a verdict with wide limits, not an output: the last digit does not matter
#![allow(clippy::disallowed_methods)]

use bimowl_render::Things;
use std::fmt;

/// Things smaller than this share of the picture are left alone: nobody sees them either.
const SMALL: f64 = 0.004;
/// Colour distance (Lab, lightness counted half) at which a thing has another colour.
const COLOUR: f64 = 10.0;
/// Of the edges of a thing, how much must still be there.
const KEPT: f64 = 0.5;
/// A step in lightness that is an outline.
const STEP: f64 = 4.0;
/// Another material: this much more pattern than before, little of the old one in it, and what is
/// new runs in straight lines.
const PATTERN: (f64, f64, f64) = (1.4, 0.65, 0.65);
/// Something new: a square of this many points whose colour is off by so much more than its thing.
const PATCH: (usize, f64) = (20, 28.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum What {
    Moved,
    Colour,
    Material,
    New,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub thing: String,
    pub what: What,
    /// How much, against the limit.
    pub value: f64,
}

impl fmt::Display for Change {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (t, v) = (&self.thing, self.value);
        match self.what {
            What::Moved => write!(f, "{t} moved: {:.0} % of an edge is left", v * 100.0),
            What::Colour => write!(f, "{t} has another colour: {v:.0} off, at most {COLOUR}"),
            What::Material => write!(
                f,
                "{t} looks like another material: straight lines, {v:.1} times the pattern"
            ),
            What::New => write!(
                f,
                "something new or gone on {t}: {v:.0} off, at most {}",
                PATCH.1
            ),
        }
    }
}

type Lab = [f64; 3];

fn lab(rgb: &[u8]) -> Lab {
    let [r, g, b] = [rgb[0], rgb[1], rgb[2]].map(|v| {
        let v = f64::from(v) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    });
    let f = |v: f64| {
        if v > 0.008856 {
            v.cbrt()
        } else {
            7.787 * v + 16.0 / 116.0
        }
    };
    let x = f((0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.9505);
    let y = f(0.2126 * r + 0.7152 * g + 0.0722 * b);
    let z = f((0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.089);
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

fn off(d: Lab) -> f64 {
    (d[0] * d[0] / 4.0 + d[1] * d[1] + d[2] * d[2]).sqrt()
}

/// How strong the outline is at every point.
fn steps(l: &[f64], w: usize, h: usize) -> Vec<f64> {
    let at = |x: usize, y: usize| l[y.min(h - 1) * w + x.min(w - 1)];
    let mut out = vec![0.0; w * h];
    for y in 0..h {
        for x in 0..w {
            let (a, b, c, d) = (x.saturating_sub(1), x + 1, y.saturating_sub(1), y + 1);
            // Sobel, in lightness from one point to the next
            let gx = at(b, c) + 2.0 * at(b, y) + at(b, d) - at(a, c) - 2.0 * at(a, y) - at(a, d);
            let gy = at(a, d) + 2.0 * at(x, d) + at(b, d) - at(a, c) - 2.0 * at(x, c) - at(b, c);
            out[y * w + x] = gx.hypot(gy) / 8.0;
        }
    }
    out
}

/// The points of a thing and the box round them.
struct Spot {
    points: Vec<usize>,
    x: (usize, usize),
    y: (usize, usize),
}

/// What is left of `l` on the thing when its slow changes are taken out.
fn pattern(l: &[f64], s: &Spot, on: &[bool], w: usize) -> Vec<f64> {
    const R: usize = 7;
    let (bw, bh) = (s.x.1 - s.x.0 + 1, s.y.1 - s.y.0 + 1);
    // sums of value and number from the corner of the box
    let mut sum = vec![(0.0, 0.0); (bw + 1) * (bh + 1)];
    for y in 0..bh {
        let mut line = (0.0, 0.0);
        for x in 0..bw {
            let i = (y + s.y.0) * w + x + s.x.0;
            if on[i] {
                line = (line.0 + l[i], line.1 + 1.0);
            }
            let up = sum[y * (bw + 1) + x + 1];
            sum[(y + 1) * (bw + 1) + x + 1] = (up.0 + line.0, up.1 + line.1);
        }
    }
    let mean = |i: usize| {
        let (x, y) = (i % w - s.x.0, i / w - s.y.0);
        let (a, b) = (x.saturating_sub(R), (x + R + 1).min(bw));
        let (c, d) = (
            y.saturating_sub(R) * (bw + 1),
            (y + R + 1).min(bh) * (bw + 1),
        );
        let part = |k: fn((f64, f64)) -> f64| {
            k(sum[d + b]) - k(sum[d + a]) - k(sum[c + b]) + k(sum[c + a])
        };
        part(|v| v.0) / part(|v| v.1).max(1.0)
    };
    s.points.iter().map(|&i| l[i] - mean(i)).collect()
}

/// Whether the pattern that came new runs in straight lines, 0 to 1: slats, boards and tiles do,
/// creases and grain do not.
fn lines(pa: &[f64], pb: &[f64], s: &Spot, on: &[bool], w: usize) -> f64 {
    const FAR: i32 = 12;
    let sum = |v: &mut dyn Iterator<Item = f64>| v.sum::<f64>();
    let of_ours = sum(&mut pa.iter().zip(pb).map(|(a, b)| a * b))
        / sum(&mut pa.iter().map(|a| a * a)).max(1e-9);
    let mut new = vec![0.0; on.len()];
    for (k, &i) in s.points.iter().enumerate() {
        new[i] = pb[k] - of_ours * pa[k];
    }
    // one fold is a line too; slats are everywhere
    let mut much: Vec<f64> = s.points.iter().map(|&i| new[i].abs()).collect();
    let mean = (much.iter().map(|v| v * v).sum::<f64>() / much.len() as f64).sqrt();
    let half = much.len() / 2;
    if *much.select_nth_unstable_by(half, f64::total_cmp).1 < 0.5 * mean {
        return 0.0;
    }
    // every way out of the middle of a square, half of them: the others are the same lines
    let ways = (-FAR..=FAR).flat_map(|k| [(k, FAR), (FAR, k)]);
    let same = ways.map(|(dx, dy)| {
        let (mut both, mut one, mut two, mut n) = (0.0, 0.0, 0.0, 0);
        for &i in &s.points {
            let (x, y) = ((i % w) as i32 + dx, (i / w) as i32 + dy);
            if x < 0 || x >= w as i32 || y as usize >= on.len() / w {
                continue;
            }
            let j = y as usize * w + x as usize;
            if on[j] {
                both += new[i] * new[j];
                one += new[i] * new[i];
                two += new[j] * new[j];
                n += 1;
            }
        }
        match n * 4 > s.points.len() {
            true => both / (one * two).sqrt().max(1e-9),
            false => 0.0,
        }
    });
    same.fold(0.0, f64::max)
}

/// Whether a thing keeps its hue and only gets greyer: white stone in blue light made white again.
/// That is half a change of colour.
fn fades(a: &[Lab], b: &[Lab], s: &Spot) -> bool {
    let mean = |p: &[Lab], k: usize| {
        s.points.iter().map(|&i| p[i][k]).sum::<f64>() / s.points.len() as f64
    };
    let [ours, theirs] = [a, b].map(|p| (mean(p, 1), mean(p, 2)));
    let long = ours.0.hypot(ours.1).max(1e-6);
    let along = (ours.0 * theirs.0 + ours.1 * theirs.1) / long;
    let beside = (ours.0 * theirs.1 - ours.1 * theirs.0) / long;
    // neither has a colour to speak of
    if long < 8.0 && theirs.0.hypot(theirs.1) < 8.0 {
        return true;
    }
    (-4.0..long).contains(&along) && beside.abs() < 4.0
}

/// Mean distance of two lots of values sorted: another colour somewhere counts, not only on average.
fn spread(mut a: Vec<f64>, mut b: Vec<f64>) -> f64 {
    a.sort_by(f64::total_cmp);
    b.sort_by(f64::total_cmp);
    let n = a.len();
    let cut = n / 50..n - n / 50;
    let count = cut.len() as f64;
    cut.map(|i| (a[i] - b[i]).abs()).sum::<f64>() / count
}

/// Six chairs of a table are too small one by one: small things that differ in their number only are
/// one thing.
fn together(things: &Things) -> (Vec<String>, Vec<u16>) {
    let mut count = vec![0usize; things.names.len()];
    things.ids.iter().for_each(|i| count[usize::from(*i)] += 1);
    let least = SMALL * things.ids.len() as f64;
    let mut names: Vec<String> = Vec::new();
    let to: Vec<u16> = (things.names.iter().zip(&count))
        .map(|(name, n)| {
            let (thing, of) = name.split_once(" (").unwrap_or((name.as_str(), ""));
            let all = match thing.rsplit_once('.') {
                Some((all, k)) if (*n as f64) < least && k.parse::<u32>().is_ok() => {
                    format!("{all}.*{}{of}", if of.is_empty() { "" } else { " (" })
                }
                _ => name.clone(),
            };
            let there = names.iter().position(|x| *x == all);
            there.unwrap_or_else(|| {
                names.push(all);
                names.len() - 1
            }) as u16
        })
        .collect();
    let ids = things.ids.iter().map(|i| to[usize::from(*i)]).collect();
    (names, ids)
}

/// Compares two raw pictures (three bytes a point) of the size of `things`; the worst first.
pub fn changes(ours: &[u8], theirs: &[u8], things: &Things) -> Vec<Change> {
    let (w, h) = (things.width, things.height);
    if w < 3 || h < 3 || ours.len() != w * h * 3 || theirs.len() != ours.len() {
        return vec![Change {
            thing: "the picture".into(),
            what: What::Moved,
            value: 0.0,
        }];
    }
    let [a, b] = [ours, theirs].map(|p| p.chunks(3).map(lab).collect::<Vec<Lab>>());
    // the whole may be a little lighter or warmer
    let shift: Lab = std::array::from_fn(|k| {
        let mut d: Vec<f64> = a.iter().zip(&b).map(|(a, b)| b[k] - a[k]).collect();
        *d.select_nth_unstable_by(w * h / 2, f64::total_cmp).1
    });
    let a: Vec<Lab> = (a.iter())
        .map(|v| std::array::from_fn(|k| v[k] + shift[k]))
        .collect();
    let [la, lb] = [&a, &b].map(|p| p.iter().map(|v| v[0]).collect::<Vec<f64>>());
    let (sa, sb) = (steps(&la, w, h), steps(&lb, w, h));
    let (names, id) = together(things);
    // where one thing ends and another begins
    let rim: Vec<bool> = (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            (x + 1 < w && id[i] != id[i + 1])
                || (x > 0 && id[i] != id[i - 1])
                || (y + 1 < h && id[i] != id[i + w])
                || (y > 0 && id[i] != id[i - w])
        })
        .collect();
    let mut spots: Vec<Option<Spot>> = names.iter().map(|_| None).collect();
    for (i, k) in id.iter().enumerate() {
        let (x, y) = (i % w, i / w);
        let s = spots[usize::from(*k)].get_or_insert(Spot {
            points: Vec::new(),
            x: (x, x),
            y: (y, y),
        });
        s.points.push(i);
        s.x = (s.x.0.min(x), s.x.1.max(x));
        s.y = (s.y.0.min(y), s.y.1.max(y));
    }
    let mut out = Vec::new();
    for (name, s) in names.iter().zip(&spots) {
        // the first is what is no thing
        let Some(s) = s.as_ref().filter(|_| !name.is_empty()) else {
            continue;
        };
        if (s.points.len() as f64) < SMALL * (w * h) as f64 {
            continue;
        }
        let mut found = |what, value| {
            out.push(Change {
                thing: name.clone(),
                what,
                value,
            })
        };
        let near = |i: usize| {
            let (x, y) = (i % w, i / w);
            let ys = y.saturating_sub(2)..(y + 3).min(h);
            ys.flat_map(|y| (x.saturating_sub(2)..(x + 3).min(w)).map(move |x| y * w + x))
                .map(|j| sb[j])
                .fold(0.0, f64::max)
        };
        // the sides and the top one by one: what moves along an edge keeps that edge
        let across = |i: usize| {
            let x = i % w;
            (la[i + usize::from(x + 1 < w)] - la[i - usize::from(x > 0)]).abs()
        };
        let edge = |i: &usize| rim[*i] && sa[*i] > STEP;
        let (sides, tops): (Vec<usize>, Vec<usize>) = (s.points.iter().copied())
            .filter(edge)
            .partition(|&i| across(i) > sa[i]);
        let left = [sides, tops]
            .into_iter()
            .filter(|e| e.len() >= 20)
            .map(|e| {
                let kept = e.iter().filter(|&&i| near(i) > 0.4 * sa[i]).count();
                kept as f64 / e.len() as f64
            });
        let left = left.fold(1.0, f64::min);
        if left < KEPT {
            found(What::Moved, left);
        }
        // a window shows what lies outside, which is not ours
        if name.split('/').nth(1) == Some("window") {
            continue;
        }
        let mut on = vec![false; w * h];
        let points: Vec<usize> = s.points.iter().copied().filter(|&i| !rim[i]).collect();
        if (points.len() as f64) < SMALL / 2.0 * (w * h) as f64 {
            continue;
        }
        points.iter().for_each(|&i| on[i] = true);
        let inner = Spot {
            points,
            x: s.x,
            y: s.y,
        };
        let of = |p: &[Lab], k: usize| inner.points.iter().map(|&i| p[i][k]).collect::<Vec<f64>>();
        let mut by: Lab = std::array::from_fn(|k| spread(of(&a, k), of(&b, k)));
        if fades(&a, &b, &inner) {
            (by[1], by[2]) = (by[1] / 2.0, by[2] / 2.0);
        }
        let colour = off(by);
        if colour > COLOUR {
            found(What::Colour, colour);
            continue;
        }
        if let Some(v) = patch(&a, &b, &inner, w) {
            found(What::New, v);
            continue;
        }
        let (pa, pb) = (pattern(&la, &inner, &on, w), pattern(&lb, &inner, &on, w));
        let much = |p: &[f64]| (p.iter().map(|v| v * v).sum::<f64>() / p.len() as f64).sqrt();
        let (ma, mb) = (much(&pa), much(&pb));
        let same = pa.iter().zip(&pb).map(|(a, b)| a * b).sum::<f64>() / pa.len() as f64;
        // below a step nobody sees it as a pattern
        let another = mb > PATTERN.0 * ma && mb - ma > STEP / 2.0 && same < PATTERN.1 * ma * mb;
        if another && lines(&pa, &pb, &inner, &on, w) > PATTERN.2 {
            found(What::Material, mb / ma.max(0.1));
        }
    }
    let worst = |c: &Change| match c.what {
        What::Moved => 1.0 + KEPT - c.value,
        What::Colour => c.value / COLOUR,
        What::Material => c.value / PATTERN.0,
        What::New => c.value / PATCH.1,
    };
    out.sort_by(|a, b| worst(b).total_cmp(&worst(a)));
    out
}

/// The square that differs most from ours, if by too much.
fn patch(a: &[Lab], b: &[Lab], s: &Spot, w: usize) -> Option<f64> {
    let wide = w / PATCH.0 + 1;
    let mut all = std::collections::BTreeMap::<usize, (f64, Lab)>::new();
    let mut mean: Lab = [0.0; 3];
    for &i in &s.points {
        let e = all
            .entry(i / w / PATCH.0 * wide + i % w / PATCH.0)
            .or_default();
        e.0 += 1.0;
        for k in 0..3 {
            e.1[k] += b[i][k] - a[i][k];
            mean[k] += (b[i][k] - a[i][k]) / s.points.len() as f64;
        }
    }
    let half = (PATCH.0 * PATCH.0 / 2) as f64;
    let full = all.values().filter(|(n, _)| *n >= half);
    let worst = full
        .map(|(n, d)| off(std::array::from_fn(|k| d[k] / n - mean[k])))
        .fold(0.0, f64::max);
    (worst > PATCH.1).then_some(worst)
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: usize = 200;
    const H: usize = 120;

    /// A wall, a curtain with slow folds on it, a table before both, and a window.
    fn scene(change: impl Fn(usize, usize, &mut [u8; 3], &str)) -> (Vec<u8>, Things) {
        let names = [
            "",
            "L/wall/w",
            "L/piece/curtain",
            "L/piece/table",
            "L/window/w",
        ];
        let (mut rgb, mut ids) = (Vec::new(), Vec::new());
        for y in 0..H {
            for x in 0..W {
                let k = match (x, y) {
                    (60..110, 80..110) => 3,
                    (20..70, 10..100) => 2,
                    (130..180, 20..70) => 4,
                    _ => 1,
                };
                let fold = 190 + (4.0 * (x as f64 / 6.0).sin()) as u8;
                let mut c = [
                    [0; 3],
                    [230; 3],
                    [fold, fold - 8, fold - 20],
                    [90, 60, 40],
                    [150, 180, 220],
                ][k];
                change(x, y, &mut c, names[k]);
                rgb.extend(c);
                ids.push(k as u16);
            }
        }
        let names = names.map(String::from).to_vec();
        (
            rgb,
            Things {
                width: W,
                height: H,
                names,
                ids,
            },
        )
    }

    fn found(change: impl Fn(usize, usize, &mut [u8; 3], &str)) -> Vec<String> {
        let (ours, things) = scene(|_, _, _, _| ());
        let (theirs, _) = scene(change);
        changes(&ours, &theirs, &things)
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    #[test]
    fn light_and_fine_texture_are_welcome() {
        assert!(found(|_, _, _, _| ()).is_empty());
        // lighter and warmer all over, a weave on the curtain, the sea in the window
        let v = found(|x, y, c, name| {
            *c = [c[0] + 12, c[1] + 8, c[2]];
            match name {
                "L/piece/curtain" => c.iter_mut().for_each(|v| *v -= ((x + y) % 2 * 5) as u8),
                "L/window/w" if y > 45 => *c = [40, 90, 120],
                _ => (),
            }
        });
        assert!(v.is_empty(), "{v:?}");
    }

    #[test]
    fn a_curtain_of_wood_is_no_curtain() {
        let v = found(|x, _, c, name| {
            if name.ends_with("curtain") && x % 6 < 2 {
                c.iter_mut().for_each(|v| *v -= 45);
            }
        });
        assert!(
            v[0].starts_with("L/piece/curtain looks like another material"),
            "{v:?}"
        );
    }

    #[test]
    fn another_colour_place_or_thing_is_seen() {
        let v = found(|_, _, c, name| {
            if name.ends_with("table") {
                *c = [40, 70, 110];
            }
        });
        assert!(
            v[0].starts_with("L/piece/table has another colour"),
            "{v:?}"
        );
        // six small chairs, all of another wood
        let chairs = |to: [u8; 3]| {
            let (mut rgb, mut things) = scene(|_, _, _, _| ());
            for k in 0..6 {
                things.names.push(format!("L/piece/chair.{} (oak)", k + 1));
                for i in 0..80 {
                    let at = (90 + i / 10) * W + 120 + k * 12 + i % 10;
                    things.ids[at] = 5 + k as u16;
                    rgb[at * 3..at * 3 + 3].copy_from_slice(&to);
                }
            }
            (rgb, things)
        };
        let ((ours, things), (theirs, _)) = (chairs([200, 180, 140]), chairs([130, 70, 30]));
        let v = changes(&ours, &theirs, &things);
        assert!(
            v[0].to_string().starts_with("L/piece/chair.* (oak) has"),
            "{v:?}"
        );
        // brown made grey is seen too, a blue shine on white stone may go
        let table = |from: [u8; 3], to: [u8; 3]| {
            let (ours, things) = scene(|_, _, c, name| {
                if name.ends_with("table") {
                    *c = from;
                }
            });
            let (theirs, _) = scene(|_, _, c, name| {
                if name.ends_with("table") {
                    *c = to;
                }
            });
            changes(&ours, &theirs, &things).len()
        };
        assert_eq!(table([110, 60, 20], [72, 72, 72]), 1);
        assert_eq!(table([205, 208, 235], [214, 214, 214]), 0);
        // the table a hand to the right
        let (ours, things) = scene(|_, _, _, _| ());
        let theirs: Vec<u8> = (0..W * H)
            .flat_map(|i| {
                let (x, y) = (i % W, i / W);
                let from = match (x, y) {
                    (60..72, 80..110) => 71 + W * 5,
                    (72..122, 80..110) => i - 12,
                    _ => i,
                };
                ours[from * 3..from * 3 + 3].to_vec()
            })
            .collect();
        let v = changes(&ours, &theirs, &things);
        assert!(v.iter().any(|c| c.thing == "L/piece/table"), "{v:?}");
        // a picture on the bare wall
        let v = found(|x, y, c, _| {
            if (75..125).contains(&x) && (15..60).contains(&y) {
                *c = [30, 60, 50];
            }
        });
        assert!(
            v[0].starts_with("something new or gone on L/wall/w"),
            "{v:?}"
        );
    }
}
