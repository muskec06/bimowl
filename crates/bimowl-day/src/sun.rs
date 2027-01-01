// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Hours of sun of every room with a window, of paving and of pools, as `bimowl_homes::sun` looks at the
//! living rooms of homes.

use crate::looking;
use bimowl_core::diag::Diagnostic;
use bimowl_core::model::{ElementData, Kind, MARCH, Mm, Point2, Project, Rule};
use bimowl_geom::Geometry;
use bimowl_homes::sun::{Shade, Sun, looks};

/// Places on paving and water are no farther apart than this, and over them by so much.
const APART: Mm = 1000.0;
const OVER: Mm = 50.0;
/// No more of them than this each way.
const MOST: f64 = 24.0;

/// The sun of each room with a window to the open air `wanted` picks, on each of the days; `None` without
/// a `site latitude … longitude …`.
pub fn rooms(
    p: &Project,
    g: &Geometry,
    days: &[(u32, u32)],
    wanted: impl Fn(usize) -> bool,
) -> Option<Vec<(usize, Vec<Sun>)>> {
    let days: Vec<_> = days.iter().map(|d| looks(p, *d)).collect::<Option<_>>()?;
    let sizes = looking(p, g, wanted);
    if sizes.is_empty() {
        return Some(Vec::new());
    }
    let shade = Shade::new(p, g);
    let one = |(i, s): &(usize, bimowl_homes::Size)| {
        let eyes = shade.eyes(p, s.lights.iter().filter(|l| l.glass));
        (!eyes.is_empty()).then(|| (*i, days.iter().map(|d| shade.sun(p, &eyes, d)).collect()))
    };
    Some(sizes.iter().filter_map(one).collect())
}

/// Paving or a pool: its name, and of each day the hours half of its places have, and who shades most.
pub struct Ground {
    pub name: String,
    pub days: Vec<(f64, Option<String>)>,
}

pub fn grounds(p: &Project, g: &Geometry, days: &[(u32, u32)]) -> Option<Vec<Ground>> {
    let days: Vec<_> = days.iter().map(|d| looks(p, *d)).collect::<Option<_>>()?;
    if p.site.patches.is_empty() {
        return Some(Vec::new());
    }
    let shade = Shade::new(p, g);
    let one = |(k, x): (usize, &bimowl_core::model::Patch)| {
        let (a, b) = p.patch(x)?;
        let z = p.patch_top(x)? + OVER;
        let count = |long: Mm| (long / APART).ceil().clamp(1.0, MOST) as usize;
        let (n, m) = (count(b.x - a.x), count(b.y - a.y));
        let part = |k: usize, n: usize| (k as f64 + 0.5) / n as f64;
        let eyes: Vec<_> = (0..n * m)
            .map(|k| {
                let (u, v) = (part(k % n, n), part(k / n, m));
                let q = Point2::new(a.x + (b.x - a.x) * u, a.y + (b.y - a.y) * v);
                shade.open([q.x, q.y, z])
            })
            .collect();
        let kind = if x.rim.is_some() { "pool" } else { "paving" };
        let days = days.iter().map(|d| {
            let mut all: Vec<Sun> = eyes
                .iter()
                .map(|e| shade.sun(p, std::slice::from_ref(e), d))
                .collect();
            all.sort_by(|a, b| a.hours.total_cmp(&b.hours));
            let mid = all.swap_remove(all.len() / 2);
            (mid.hours, mid.by)
        });
        Some(Ground {
            name: format!("{kind} {} ({})", k + 1, x.side.name()),
            days: days.collect(),
        })
    };
    Some(p.site.patches.iter().enumerate().filter_map(one).collect())
}

/// W0633: a room has less sun than `rule room sun min` asks on its day; once for each use, the darkest room.
pub fn warnings(p: &Project, g: &Geometry, origins: &[(String, u32, u32)]) -> Vec<Diagnostic> {
    let asked = |r: &&Rule| r.kind == Kind::Space && r.measure == "sun";
    let usage = |i: usize| match &p.elements[i].data {
        ElementData::Space(s) if !s.massing => s.usage.as_str(),
        _ => "",
    };
    let mut out = Vec::new();
    for r in p.rules.iter().filter(asked) {
        let day = r.on.unwrap_or(MARCH);
        let on = format!("{:02}-{:02}", day.0, day.1);
        let least = r.min.unwrap_or(0.0);
        // a rule for a use goes before the one for all
        let here = |i: usize| {
            let u = usage(i);
            !u.is_empty()
                && p.least("sun", u) == r.min
                && if r.types.is_empty() {
                    !p.rules
                        .iter()
                        .filter(asked)
                        .any(|o| o.types.iter().any(|t| t == u))
                } else {
                    r.types.iter().any(|t| t == u)
                }
        };
        let wanted: Vec<usize> = (0..p.elements.len()).filter(|i| here(*i)).collect();
        let Some(first) = wanted.first() else {
            continue;
        };
        let Some(lit) = rooms(p, g, &[day], here) else {
            if let Some((file, line, col)) = origins.get(*first) {
                let msg =
                    "`rule room sun` is not looked at: the model does not say where it stands";
                let d = Diagnostic::warning(file, *line, *col, "W0633", msg.to_string());
                out.push(d.with_hint("site latitude 41.0 longitude 29.0 zone 3"));
            }
            return out;
        };
        let sun = |i: usize| lit.iter().find(|x| x.0 == i).and_then(|x| x.1.first());
        let mut dark: Vec<(usize, f64, usize)> = Vec::new();
        for i in wanted {
            let got = sun(i).map_or(0.0, |s| s.hours);
            if got >= least - 1e-9 {
                continue;
            }
            match dark.iter_mut().find(|w| usage(w.0) == usage(i)) {
                Some(w) => {
                    w.2 += 1;
                    if got < w.1 {
                        (w.0, w.1) = (i, got);
                    }
                }
                None => dark.push((i, got, 1)),
            }
        }
        for (i, got, n) in dark {
            let more = match n {
                1 => String::new(),
                n => format!(" (and {} more of {})", n - 1, usage(i)),
            };
            let id = p.elements[i].id();
            let by = p.by("room sun", usage(i));
            let msg = format!("{id} has {got:.1} h of sun on {on}, min {least}{by}{more}");
            let hint = match sun(i) {
                None => "it has no window to the open air".to_string(),
                Some(s) if s.faces < least => format!(
                    "its windows face the sun for {:.1} h that day; one in another wall would see more",
                    s.faces
                ),
                Some(s) => match &s.by {
                    Some(by) => format!("most of the time {by} is in the way"),
                    None => "a window in another wall would see more".to_string(),
                },
            };
            if let Some((file, line, col)) = origins.get(i) {
                out.push(Diagnostic::warning(file, *line, *col, "W0633", msg).with_hint(&hint));
            }
        }
    }
    out
}
