// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The same drawing for an open AutoCAD drawing: an AutoLISP file whose command `BIMOWL` puts
//! it into model space, and on the next run takes its own old entities out first (D-092). The
//! entities are those of [`crate::dxf`], group code by group code, so the two cannot differ.
//! Plain AutoLISP without ActiveX, which AutoCAD LT has too.

use bimowl_draw::Drawing;
use bimowl_draw::svg::scale;
use std::fmt::Write;

type Group<'a> = (i32, &'a str);

/// What every file starts with. `bimowl:data` is a list of (kind layer id groups).
const HEAD: &str = r#"
(defun bimowl:make (e / more)
  ; dashes keep their length on paper whatever LTSCALE this drawing has
  (if (member (cadr e) bimowl:dashed)
    (setq more (list (cons 48 (/ bimowl:scale (getvar "LTSCALE")))))
  )
  (entmakex
    (append
      (list (cons 0 (car e)) '(100 . "AcDbEntity") (cons 8 (cadr e)))
      more
      (cadddr e)
      (list (list -3 (list "BIMOWL" (cons 1000 (caddr e)) (cons 1000 bimowl:key))))
    )
  )
)
(defun bimowl:old (/ all i e mark out)
  ; what an earlier run of this drawing made
  (setq all (ssget "_X" '((-3 ("BIMOWL")))) i 0)
  (while (and all (< i (sslength all)))
    (setq e (ssname all i)
          i (1+ i)
          mark (cdr (cadr (assoc -3 (entget e '("BIMOWL")))))
    )
    (if (and (cadr mark) (= (cdr (cadr mark)) bimowl:key))
      (setq out (cons e out))
    )
  )
  out
)
(defun c:BIMOWL (/ *error* echo old made stuck)
  (defun *error* (why)
    (command-s "_.UNDO" "_End")
    (setvar "CMDECHO" echo)
    (princ (strcat "\nbimowl: stopped: " why ". U takes it back."))
    (princ)
  )
  (setq echo (getvar "CMDECHO") made 0 stuck 0)
  (setvar "CMDECHO" 0)
  (command "_.UNDO" "_Begin")
  (if (/= (getvar "CTAB") "Model")
    (princ "\nbimowl: go to the Model tab first")
    (progn
      (regapp "BIMOWL")
      (foreach r bimowl:tables
        (if (not (tblsearch (car r) (cadr r)))
          (entmake (append (list (cons 0 (car r)) '(100 . "AcDbSymbolTableRecord")) (caddr r)))
        )
      )
      (if (not (tblsearch "DIMSTYLE" bimowl:dims))
        (entmake
          (append
            (list '(0 . "DIMSTYLE") '(100 . "AcDbSymbolTableRecord"))
            bimowl:dimstyle
            (list (cons 340 (tblobjname "STYLE" "bimowl")))
          )
        )
      )
      (setq old (bimowl:old))
      (foreach e old
        (if (not (entdel e)) (setq stuck (1+ stuck)))
      )
      (foreach e bimowl:data
        (if (bimowl:make e) (setq made (1+ made)))
      )
      (princ
        (strcat "\nbimowl: " bimowl:key ": " (itoa made) " of " (itoa (length bimowl:data))
                " entities drawn, " (itoa (- (length old) stuck)) " old ones taken out"
        )
      )
      (if (> stuck 0)
        (princ (strcat "; " (itoa stuck) " are on a locked layer and stay"))
      )
    )
  )
  (command "_.UNDO" "_End")
  (setvar "CMDECHO" echo)
  (princ)
)
"#;

/// A string literal: the DXF text is ASCII already.
fn quoted(v: &str) -> String {
    format!("\"{}\"", v.replace('\\', "\\\\").replace('"', "\\\""))
}

/// A value in the type its group code asks for.
fn value(code: i32, v: &str) -> String {
    match code {
        0..=9 | 100..=109 | 1000..=1009 => quoted(v),
        10..=59 | 110..=149 | 210..=239 if !v.contains('.') => format!("{v}.0"),
        _ => v.to_string(),
    }
}

/// Groups as a list of pairs; x, y and z of a point come together.
fn list(groups: &[Group]) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < groups.len() {
        let (code, v) = groups[i];
        let mut point = vec![value(code, v)];
        if matches!(code, 10..=18 | 210) {
            while let Some((c, v)) = groups.get(i + point.len())
                && point.len() < 3
                && *c == code + 10 * point.len() as i32
            {
                point.push(value(*c, v));
            }
        }
        out.push(match point.as_slice() {
            [one] => format!("({code} . {one})"),
            many => format!("({code} {})", many.join(" ")),
        });
        i += point.len();
    }
    // short lines: some editors and old readers dislike long ones
    let mut s = String::from("(");
    let mut line = 0;
    for x in out {
        if line + x.len() > 110 {
            s.push_str("\n    ");
            line = 0;
        }
        line += x.len();
        s.push_str(&x);
    }
    s + ")"
}

/// The records and entities of a section or table, each with its kind.
fn records<'a>(all: &[Group<'a>], start: Group, end: &str) -> Vec<(&'a str, Vec<Group<'a>>)> {
    let Some(from) = all.iter().position(|g| *g == start) else {
        return Vec::new();
    };
    let mut out: Vec<(&str, Vec<Group>)> = Vec::new();
    for g in &all[from + 1..] {
        match g {
            (0, v) if *v == end => break,
            (0, v) => out.push((*v, Vec::new())),
            _ => {
                if let Some(o) = out.last_mut() {
                    o.1.push(*g);
                }
            }
        }
    }
    out
}

/// The AutoLISP file of a drawing. `key` is the name by which a later run finds what this one
/// drew: it stays the same as long as model and view do.
pub fn lisp(d: &Drawing, subtitle: &str, key: &str) -> String {
    // the same lines as in the DXF, whose garden ends at the border
    let text = crate::dxf(&bimowl_draw::trimmed(d), subtitle);
    let lines: Vec<&str> = text.lines().collect();
    let all: Vec<Group> = lines
        .as_chunks::<2>()
        .0
        .iter()
        .map(|[code, v]| (code.trim().parse().unwrap_or(-1), *v))
        .collect();
    let n = scale(d);
    let dims = format!("bimowl-{n}");
    let key = quoted(&crate::plain(key));

    // names of our own, so that nothing of the user's drawing is taken for ours
    let own = |v: &str| format!("BIMOWL-{v}");
    let plain = |v: &str| v == "Continuous" || v.starts_with("By");
    let mut tables = String::new();
    let mut dashed = Vec::new();
    let mut dimstyle = String::new();
    for table in ["LTYPE", "LAYER", "STYLE", "DIMSTYLE"] {
        for (_, groups) in records(&all, (2, table), "ENDTAB") {
            let Some(name) = groups.iter().find(|g| g.0 == 2).map(|g| g.1) else {
                continue;
            };
            let layer = |v: &str| table == "LAYER" && matches!(v, "0" | "Defpoints");
            if table == "LTYPE" && plain(name) || layer(name) {
                continue;
            }
            let named = match table {
                "LTYPE" => own(name),
                "STYLE" => "bimowl".into(),
                "DIMSTYLE" => dims.clone(),
                _ => name.to_string(),
            };
            let mut line = String::new();
            let mut rest: Vec<Group> = Vec::new();
            for g in &groups {
                match g {
                    // handles, owners and plot styles belong to the file
                    (5 | 105 | 330 | 340 | 390, _) | (100, "AcDbSymbolTableRecord") => {}
                    (2, _) => rest.push((2, &named)),
                    (6, v) if !plain(v) => {
                        dashed.push(quoted(name));
                        line = own(v);
                        rest.push((6, ""));
                    }
                    g => rest.push(*g),
                }
            }
            for g in &mut rest {
                if g.0 == 6 && g.1.is_empty() {
                    g.1 = &line;
                }
            }
            if table == "DIMSTYLE" {
                if name == "bimowl" {
                    dimstyle = list(&rest);
                }
            } else {
                let _ = write!(
                    tables,
                    "\n  (\"{table}\" {} {})",
                    quoted(&named),
                    list(&rest)
                );
            }
        }
    }

    let mut data = String::new();
    for (kind, groups) in records(&all, (2, "ENTITIES"), "ENDSEC") {
        let of = |code: i32| groups.iter().find(|g| g.0 == code).map_or("", |g| g.1);
        let rest: Vec<Group> = groups
            .iter()
            .filter_map(|g| match (kind, g) {
                (_, (5 | 330 | 8 | 1000 | 1001, _) | (100, "AcDbEntity")) => None,
                // AutoCAD draws a dimension by its style: no block, no length from us
                ("DIMENSION", (2 | 42, _)) => None,
                ("DIMENSION", (3, _)) => Some((3, dims.as_str())),
                ("TEXT", (7, _)) => Some((7, "bimowl")),
                _ => Some(*g),
            })
            .collect();
        let (layer, id) = (quoted(of(8)), quoted(of(1000)));
        let _ = write!(data, "\n  (\"{kind}\" {layer} {id}\n   {})", list(&rest));
    }
    format!(
        "; {} - {}\n; Written by bimowl {}, do not edit: change the model and write it again.\n; Load it (APPLOAD, or drop it on the drawing) and run BIMOWL. Millimetres, model space.\n{HEAD}\
         (setq bimowl:key {key})\n(setq bimowl:scale {n}.0)\n(setq bimowl:dims {})\n\
         (setq bimowl:dashed '({}))\n(setq bimowl:dimstyle '{dimstyle})\n\
         (setq bimowl:tables '({tables}\n))\n(setq bimowl:data '({data}\n))\n\
         (princ (strcat \"\\nbimowl: run BIMOWL to draw \" bimowl:key))\n(princ)\n",
        crate::plain(&d.title),
        crate::plain(subtitle),
        bimowl_core::VERSION,
        quoted(&dims),
        dashed.join(" "),
    )
}
