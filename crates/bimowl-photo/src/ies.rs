// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! IES LM-63: lines of words, then numbers one after another whatever line they stand on.

use super::{ANGLES, BRIGHTEST, Format, Found, LONGEST, Opening, Photo, Res};
use super::{bad, between, count, grow, number, short};

/// Numbers with the line of each, taken one by one.
struct Numbers<'a> {
    all: Vec<(&'a str, usize)>,
    next: usize,
}

impl Numbers<'_> {
    fn take(&mut self, what: &str) -> Res<(f64, usize)> {
        let Some((s, line)) = self.all.get(self.next) else {
            let line = self.all.last().map_or(1, |x| x.1);
            return bad(line, format!("the file ends before {what}"));
        };
        self.next += 1;
        Ok((number(s, *line, what)?, *line))
    }

    fn many(&mut self, n: usize, what: &str) -> Res<Vec<(f64, usize)>> {
        let left = self.all.len() - self.next;
        if n > left {
            let line = self.all.last().map_or(1, |x| x.1);
            return bad(
                line,
                format!("the file ends before {what}: {n} are due, {left} are there"),
            );
        }
        (0..n).map(|_| self.take(what)).collect()
    }
}

pub(super) fn read(lines: &[&str]) -> Res<Photo> {
    let Some(tilt) = lines.iter().position(|l| l.starts_with("TILT=")) else {
        return bad(lines.len(), "no line TILT=");
    };
    let head = &lines[..tilt];
    let word = |key: &str| {
        let line = head.iter().find_map(|l| l.strip_prefix(key));
        line.map(short).filter(|v| !v.is_empty())
    };
    let name = word("[LUMINAIRE]")
        .or_else(|| word("[LUMCAT]"))
        .unwrap_or_default();
    let how = lines[tilt]["TILT=".len()..].trim();
    if !["NONE", "INCLUDE"].contains(&how) {
        let what = "TILT names another file; only NONE and INCLUDE are read";
        return bad(tilt + 1, what);
    }
    let mut all = Vec::new();
    for (k, l) in lines.iter().enumerate().skip(tilt + 1) {
        let words = l.split(|c: char| c.is_whitespace() || c == ',');
        all.extend(words.filter(|w| !w.is_empty()).map(|w| (w, k + 1)));
    }
    let mut n = Numbers { all, next: 0 };
    if how == "INCLUDE" {
        // how a lamp gives less when it is tilted; a room hangs it as it was measured
        n.take("the geometry of the tilt")?;
        let (pairs, line) = n.take("the number of tilts")?;
        let pairs = count(pairs, ANGLES, line, "the number of tilts")?;
        n.many(2 * pairs, "the tilts")?;
    }
    let (lamps, line) = n.take("the number of lamps")?;
    let lamps = count(lamps, 1000, line, "the number of lamps")?;
    let (each, _) = n.take("the lumens of a lamp")?;
    let (times, line) = n.take("the factor of the candela")?;
    between(times, (0.0, BRIGHTEST), line, "the factor of the candela")?;
    let (up, line) = n.take("the number of vertical angles")?;
    let ups = count(up, ANGLES, line, "the number of vertical angles")?;
    let (around, line) = n.take("the number of horizontal angles")?;
    let arounds = count(around, ANGLES, line, "the number of horizontal angles")?;
    let (kind, line) = n.take("the type of the angles")?;
    match kind {
        1.0 => {}
        2.0 | 3.0 => {
            let kind = if kind == 2.0 { "B" } else { "A" };
            return bad(
                line,
                format!("its angles are of type {kind}; only type C is read"),
            );
        }
        _ => {
            return bad(
                line,
                format!("the type of the angles is {kind}; 1 is type C"),
            );
        }
    }
    let (unit, line) = n.take("the unit")?;
    let mm = match unit {
        1.0 => 304.8,
        2.0 => 1000.0,
        _ => return bad(line, format!("the unit is {unit}; 1 is feet, 2 metres")),
    };
    let mut size = [0.0; 3];
    for (s, what) in size
        .iter_mut()
        .zip(["the width", "the length", "the height"])
    {
        let (v, line) = n.take(what)?;
        *s = between(v * mm, (-LONGEST, LONGEST), line, what)?;
    }
    let (ballast, line) = n.take("the factor of the ballast")?;
    between(ballast, (0.0, 100.0), line, "the factor of the ballast")?;
    let (other, line) = n.take("the number after the factor of the ballast")?;
    // since 2019 that says how the file was made
    let factor = match head.first().is_some_and(|l| l.contains("2019")) {
        true => 1.0,
        false => between(
            other,
            (0.0, 100.0),
            line,
            "the number after the factor of the ballast",
        )?,
    };
    let (watts, line) = n.take("the watts")?;
    between(watts, (0.0, BRIGHTEST), line, "the watts")?;
    let up = n.many(ups, "the vertical angles")?;
    let (least, most) = (up[0], up[ups - 1]);
    between(least.0, (0.0, 180.0), least.1, "a vertical angle")?;
    between(most.0, (0.0, 180.0), most.1, "a vertical angle")?;
    grow(&up, "the vertical angles grow")?;
    let around = n.many(arounds, "the horizontal angles")?;
    grow(&around, "the horizontal angles grow")?;
    let (from, to) = (around[0], around[arounds - 1]);
    let mirror: &[fn(f64) -> f64] = match (from.0, to.0) {
        (0.0, 0.0) => &[],
        (0.0, 90.0) => &[|a| 180.0 - a, |a| 180.0 + a, |a| 360.0 - a],
        (0.0, 180.0) => &[|a| 360.0 - a],
        (90.0, 270.0) => &[|a| 540.0 - a],
        (0.0, b) if b > 180.0 && b <= 360.0 => &[],
        (a, b) => {
            let what = format!(
                "the horizontal angles go from {a} to {b}; 0 to 0, 90, 180 or 360 are known"
            );
            return bad(to.1, what);
        }
    };
    let mut candela = Vec::with_capacity(arounds);
    for _ in 0..arounds {
        let row = n.many(ups, "the candela")?;
        let row = row.into_iter().map(|(v, line)| {
            between(
                v * times * ballast * factor,
                (0.0, BRIGHTEST),
                line,
                "candela",
            )
        });
        candela.push(row.collect::<Res<Vec<f64>>>()?);
    }
    let own = around.iter().enumerate().map(|(k, a)| (a.0, k));
    let more = mirror
        .iter()
        .flat_map(|f| around.iter().enumerate().map(|(k, a)| (f(a.0), k)));
    let around = own.chain(more).collect();
    // 0 lies along the length in both. Less than 0 is round
    let [wide, long, high] = size;
    let opening = match wide < 0.0 || long < 0.0 {
        true => Opening {
            long: wide.abs().max(long.abs()),
            wide: 0.0,
            high: high.abs(),
        },
        false => Opening {
            long,
            wide,
            high: high.abs(),
        },
    };
    let found = Found {
        format: Format::Ies,
        name,
        lumens: None,
        // -1: measured as a whole
        bare: (each > 0.0 && each < BRIGHTEST).then_some(each * lamps as f64),
        watts: (watts > 0.0).then_some(watts),
        opening,
        around,
        up: up.iter().map(|x| x.0).collect(),
        candela,
    };
    Ok(found.done())
}
