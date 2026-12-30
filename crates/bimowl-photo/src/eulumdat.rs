// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! EULUMDAT: one value on each line, in a fixed order; candela for 1000 lm of what is in the lamp.

use super::{ANGLES, BRIGHTEST, Format, Found, LONGEST, Opening, Photo, Res};
use super::{bad, between, count, grow, number, short};

struct Lines<'a> {
    all: &'a [&'a str],
}

impl<'a> Lines<'a> {
    /// The text of line `n` (from 1).
    fn text(&self, n: usize, what: &str) -> Res<&'a str> {
        match self.all.get(n - 1) {
            Some(l) => Ok(l),
            None => bad(
                self.all.len(),
                format!("the file ends before {what} (line {n})"),
            ),
        }
    }

    fn number(&self, n: usize, what: &str) -> Res<f64> {
        number(self.text(n, what)?, n, what)
    }

    fn count(&self, n: usize, what: &str) -> Res<usize> {
        count(self.number(n, what)?, ANGLES, n, what)
    }

    fn within(&self, n: usize, range: (f64, f64), what: &str) -> Res<f64> {
        between(self.number(n, what)?, range, n, what)
    }
}

pub(super) fn read(lines: &[&str]) -> Res<Photo> {
    let l = Lines { all: lines };
    // a file of another kind ends here, so that this names both
    let kind = l.text(2, "the type of the lamp")?;
    if !kind.parse::<u8>().is_ok_and(|k| k <= 3) {
        return bad(
            2,
            "neither IES (no line TILT=) nor EULUMDAT (its line 2 is a number from 0 to 3)",
        );
    }
    let same = l.within(3, (0.0, 4.0), "the symmetry")?;
    let arounds = l.count(4, "the number of planes")?;
    let ups = l.count(6, "the number of angles in a plane")?;
    let mut size = [0.0; 4];
    for (k, s) in size.iter_mut().enumerate() {
        let n = [13, 14, 16, 17][k];
        *s = l.within(n, (0.0, LONGEST), "a size of the lamp")?;
    }
    let mut high: f64 = 0.0;
    for n in 18..=21 {
        high = high.max(l.within(n, (0.0, LONGEST), "the height of what shines")?);
    }
    let share = l.within(23, (0.0, 200.0), "the share of light that leaves the lamp")?;
    let factor = l.within(24, (0.0, BRIGHTEST), "the factor of the candela")?;
    let sets = count(
        l.number(26, "the sets of lamps")?,
        20,
        26,
        "the sets of lamps",
    )?;
    // of several sets the first; each has its six lines
    let lamps = l.number(27, "the number of lamps")?;
    let lumens = l.within(29, (0.0, BRIGHTEST), "the lumens")?;
    let watts = l.within(32, (0.0, BRIGHTEST), "the watts").unwrap_or(0.0);
    // ten shares for rooms of ten sizes follow
    let first = 27 + 6 * sets + 10;
    let angles = |from: usize, n: usize, what: &str, most: f64| -> Res<Vec<(f64, usize)>> {
        let all = (from..from + n).map(|k| Ok((l.within(k, (0.0, most), what)?, k)));
        let all = all.collect::<Res<Vec<_>>>()?;
        grow(&all, what)?;
        Ok(all)
    };
    let around = angles(first, arounds, "the angles of the planes", 360.0)?;
    let up = angles(first + arounds, ups, "the angles in a plane", 180.0)?;
    // which of the planes are there, and where the light of the others is found
    let parts = |k: usize| match arounds % k == 0 {
        true => Ok(arounds / k),
        false => bad(
            4,
            format!("{arounds} planes are not to be parted in {k} for symmetry {same}"),
        ),
    };
    let half: Vec<usize> = match same as u8 {
        0 => (0..arounds).collect(),
        1 => vec![0],
        2 => (0..=parts(2)?).collect(),
        // from 270 over 0 to 90
        3 => {
            let q = parts(4)?;
            (0..=2 * q).map(|k| (3 * q + k) % arounds).collect()
        }
        _ => (0..=parts(4)?).collect(),
    };
    let mirror: &[fn(f64) -> f64] = match same as u8 {
        0 | 1 => &[],
        2 => &[|a| 360.0 - a],
        3 => &[|a| 540.0 - a],
        _ => &[|a| 180.0 - a, |a| 180.0 + a, |a| 360.0 - a],
    };
    let from = first + arounds + ups;
    if from + half.len() * ups - 1 > lines.len() {
        let due = half.len() * ups;
        let left = (lines.len() + 1).saturating_sub(from);
        return bad(
            lines.len(),
            format!("the file ends before the candela: {due} are due, {left} are there"),
        );
    }
    let mut candela = Vec::with_capacity(half.len());
    for k in 0..half.len() {
        let row = (0..ups).map(|i| {
            let n = from + k * ups + i;
            let v = l.number(n, "candela")? * lumens / 1000.0 * factor;
            between(v, (0.0, BRIGHTEST), n, "candela")
        });
        candela.push(row.collect::<Res<Vec<f64>>>()?);
    }
    // its planes count from across the lamp, those of the table from along it
    let at = |k: usize| around.get(k).map_or(0.0, |a| a.0);
    let own = half.iter().enumerate().map(|(i, k)| (at(*k), i));
    let more = mirror
        .iter()
        .flat_map(|f| half.iter().enumerate().map(|(i, k)| (f(at(*k)), i)));
    let around = own.chain(more).map(|(a, i)| (a + 90.0, i)).collect();
    // what shines, else the whole lamp
    let (long, wide) = match size[2] > 0.0 {
        true => (size[2], size[3]),
        false => (size[0], size[1]),
    };
    let found = Found {
        format: Format::Eulumdat,
        name: short(l.text(9, "its name")?),
        // fewer than none: measured as a whole
        lumens: Some(lumens * if lamps < 0.0 { 1.0 } else { share / 100.0 }),
        bare: (lamps > 0.0).then_some(lumens),
        watts: (watts > 0.0).then_some(watts),
        opening: Opening { long, wide, high },
        around,
        up: up.iter().map(|x| x.0).collect(),
        candela,
    };
    Ok(found.done())
}
