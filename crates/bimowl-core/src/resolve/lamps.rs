// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! `type lamp SPOT file "lamps/spot.ies"`: what lamps give, from the line and the file of their maker.

use super::{Ctx, FileStmt, Loc, join};
use crate::lang::ast::{LampLine, Name, StmtKind};
use crate::model::{LAMPS, Lamp, Mm};
use bimowl_photo::Photo;

/// What a lamp looks like by the size of what shines in its file.
fn looks(x: &Photo) -> Option<(&'static str, Mm)> {
    let (long, wide) = (
        x.opening.long.max(x.opening.wide),
        x.opening.long.min(x.opening.wide),
    );
    let shape = match (wide > 0.0, long) {
        _ if long < 1.0 => return None,
        (false, d) if d <= SPOT => "spot",
        (false, _) => "ring",
        (true, _) if long >= LINE * wide => "line",
        (true, d) if d <= SPOT => "spot",
        _ => "panel",
    };
    Some((shape, long.round().clamp(30.0, 3000.0)))
}

/// Up to that wide a lamp is a spot, and from so many times its width on a line.
const SPOT: Mm = 200.0;
const LINE: f64 = 3.0;

/// For a line with an error, so that the lines that name it are not wrong too.
fn stands_in() -> Lamp {
    Lamp {
        lumens: 1.0,
        watts: 0.0,
        shape: LAMPS[0].0,
        size: LAMPS[0].1,
    }
}

impl Ctx<'_> {
    /// What lamps give; of two lines for one the second is an error.
    pub(super) fn lamps(&mut self, stmts: &[FileStmt]) {
        for s in stmts {
            let StmtKind::Lamp { name, lamp } = &s.kind else {
                continue;
            };
            let loc = Loc {
                file: s.file,
                span: name.span,
            };
            let lamp = self.lamp(loc, name, lamp);
            if self.types.lamps.insert(name.text.clone(), lamp).is_some() {
                let msg = format!("type lamp {name} is given twice");
                self.error(loc, "E0102", msg, Some("write one line".into()));
            }
        }
    }

    /// What a line says and what its file does: the line wins.
    fn lamp(&mut self, loc: Loc, name: &Name, line: &LampLine) -> Lamp {
        let mut photo = None;
        if let Some(rel) = &line.file {
            let path = join(&self.files[loc.file], rel);
            let read = self.photos.get(&path).cloned();
            match read.unwrap_or_else(|| Err(format!("\"{path}\" was not read"))) {
                Ok(x) => photo = Some(x),
                Err(e) => {
                    let msg = format!("type lamp {name}: {e}");
                    let hint =
                        "`file` is an IES or EULUMDAT (.ldt) file, its path beside this file";
                    self.error(loc, "E0150", msg, Some(hint.into()));
                    return stands_in();
                }
            }
        }
        let has = photo.as_ref();
        let lumens = line.lumens.or(has.map(|x| x.lumens.round()));
        let tenth = |w: f64| (w * 10.0).round() / 10.0;
        let watts = line.watts.or(has.and_then(|x| x.watts).map(tenth));
        let path = line.file.as_deref().unwrap_or_default();
        let (Some(lumens), Some(watts)) = (lumens.filter(|v| *v > 0.0), watts) else {
            let what = match lumens.is_some_and(|v| v > 0.0) {
                true => "watts",
                false => "lumens",
            };
            let msg = format!("type lamp {name}: \"{path}\" does not say its {what}");
            self.error(
                loc,
                "E0150",
                msg,
                Some(format!("write them: `{what} <n>` in this line")),
            );
            return stands_in();
        };
        let seen = photo.as_ref().and_then(|x| looks(x));
        let (shape, usual) = match (line.shape, seen) {
            (Some(w), _) => LAMPS.into_iter().find(|x| x.0 == w).unwrap_or(LAMPS[0]),
            (None, Some(x)) => x,
            (None, None) => LAMPS[0],
        };
        // as large as its file says, whatever it is called
        let usual = seen.map_or(usual, |x| x.1);
        if let Some(x) = &photo {
            self.check_photo(loc, name, line, x);
            self.types.photos.insert(name.text.clone(), x.clone());
        }
        Lamp {
            lumens,
            watts,
            shape,
            size: line.size.unwrap_or(usual),
        }
    }

    /// W0606: a line and its file say different things, or a file does not agree with itself.
    fn check_photo(&mut self, loc: Loc, name: &Name, line: &LampLine, x: &Photo) {
        let path = line.file.as_deref().unwrap_or_default();
        let far = |a: f64, b: f64, part: f64| (a - b).abs() > part * b.abs();
        let both = [
            ("lm", line.lumens, Some(x.lumens)),
            ("W", line.watts, x.watts),
        ];
        for (unit, says, has) in both {
            if let (Some(says), Some(has)) = (says, has)
                && far(says, has, 0.1)
            {
                let msg =
                    format!("type lamp {name} has {says} {unit}, its file \"{path}\" {has:.0}");
                let hint = "without the number the file says it; what the line says counts";
                self.warning(loc, "W0606", msg, Some(hint.into()));
            }
        }
        if far(x.summed, x.lumens, 0.05) {
            let msg = format!(
                "\"{path}\" of type lamp {name} says {:.0} lm, its candela make {:.0}",
                x.lumens, x.summed
            );
            let hint = "the file may be damaged; ask its maker, or write `lumens`";
            self.warning(loc, "W0606", msg, Some(hint.into()));
        }
        if let Some(bare) = x.bare.filter(|b| x.summed > 1.05 * b) {
            let msg = format!(
                "\"{path}\" of type lamp {name} gives {:.0} lm out of {bare:.0} lm inside",
                x.summed
            );
            self.warning(loc, "W0606", msg, Some("the file may be damaged".into()));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::resolve::{FsLoader, Loader, MemLoader, load};

    const BASE: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/lamps/lamps/"
    );

    /// A model with one line for a lamp and the file `lamps/x` beside it.
    fn with(line: &str, file: &str) -> Vec<String> {
        let src = format!("building \"T\"\nlevel L00 at 0\n{line}\n");
        let files = [
            ("a/m.bimowl".to_string(), src),
            ("a/lamps/x".to_string(), file.to_string()),
        ];
        let (_, d) = load("a/m.bimowl", &MemLoader(files.into()));
        let of_lamps = d.iter().filter(|d| ["E0150", "W0606"].contains(&d.code));
        of_lamps
            .map(|d| format!("{} {}", d.line, d.message))
            .collect()
    }

    #[test]
    fn a_file_gives_what_its_line_leaves_out() {
        let (p, d) = load(&format!("{BASE}../main.bimowl"), &FsLoader);
        let p = p.unwrap_or_else(|| panic!("{d:?}"));
        let of = |n: &str| {
            let l = &p.types.lamps[n];
            (l.lumens, l.watts, l.shape, l.size)
        };
        assert_eq!(of("SPOT"), (601.0, 6.5, "spot", 90.0));
        assert_eq!(of("PANEL"), (3600.0, 30.0, "panel", 580.0));
        // its line says 34 W, its file 32
        assert_eq!(of("LINE"), (4000.0, 34.0, "line", 1180.0));
        assert_eq!(p.types.photos.len(), 3);
    }

    #[test]
    fn what_is_wrong_is_told_at_the_line() {
        let ldt = FsLoader.read(&format!("{BASE}panel.ldt")).unwrap();
        let file = "type lamp P file \"lamps/x\"";
        assert!(with(file, &ldt).is_empty());
        let d = with(&format!("{file} lumens 5000 watts 31"), &ldt);
        assert_eq!(d, ["3 type lamp P has 5000 lm, its file \"lamps/x\" 3600"]);
        let d = with(file, "no\nlamp\nat\nall\n");
        assert!(d.len() == 1 && d[0].contains("neither IES"), "{d:?}");
        let d = with("type lamp P file \"lamps/y\"", &ldt);
        assert!(d.len() == 1 && d[0].starts_with("3 type lamp P: "), "{d:?}");
        // the lines that use a lamp whose file is wrong are not wrong too
        let d = with("type lamp P file \"lamps/y\"\npoints all: P x2", &ldt);
        assert_eq!(d.len(), 1, "{d:?}");
    }
}
