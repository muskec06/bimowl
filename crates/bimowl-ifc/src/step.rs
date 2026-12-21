// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! ISO 10303-21 (STEP physical file) encoding: entity list, strings, reals (D-023).

use std::fmt::Write;

/// Entities numbered `#1, #2, …` in the order they are added.
#[derive(Debug, Default)]
pub struct Step {
    data: String,
    next: usize,
}

/// Reference to an entity, printed as `#n`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ref(pub usize);

impl std::fmt::Display for Ref {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "#{}", self.0)
    }
}

impl Step {
    /// Adds `NAME(args)`; `args` is the already encoded argument list.
    pub fn add(&mut self, name: &str, args: &str) -> Ref {
        self.next += 1;
        let _ = writeln!(self.data, "#{}={name}({args});", self.next);
        Ref(self.next)
    }

    pub fn len(&self) -> usize {
        self.next
    }

    pub fn is_empty(&self) -> bool {
        self.next == 0
    }

    /// The whole file: header, data section, end. `file_name` and `app` go into FILE_NAME;
    /// the time stamp is fixed so that output is byte-identical (D-011).
    pub fn finish(self, file_name: &str, app: &str) -> String {
        let mut out = String::with_capacity(self.data.len() + 400);
        out += "ISO-10303-21;\nHEADER;\n";
        out += "FILE_DESCRIPTION(('ViewDefinition [ReferenceView]'),'2;1');\n";
        let _ = writeln!(
            out,
            "FILE_NAME({},'1970-01-01T00:00:00',(''),(''),{},{},'');",
            s(file_name),
            s(app),
            s(app)
        );
        out += "FILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n";
        out += &self.data;
        out += "ENDSEC;\nEND-ISO-10303-21;\n";
        out
    }
}

/// A STEP string: `'it''s'`; backslash doubled; non-ASCII as `\X2\hhhh\X0\` (UTF-16).
pub fn s(text: &str) -> String {
    let mut out = String::from("'");
    let mut wide = String::new();
    let flush = |out: &mut String, wide: &mut String| {
        if !wide.is_empty() {
            *out += "\\X2\\";
            *out += wide;
            *out += "\\X0\\";
            wide.clear();
        }
    };
    for c in text.chars() {
        if c.is_ascii() && !c.is_ascii_control() {
            flush(&mut out, &mut wide);
            match c {
                '\'' => out += "''",
                '\\' => out += "\\\\",
                _ => out.push(c),
            }
        } else {
            let mut buf = [0u16; 2];
            for u in c.encode_utf16(&mut buf) {
                let _ = write!(wide, "{u:04X}");
            }
        }
    }
    flush(&mut out, &mut wide);
    out.push('\'');
    out
}

/// Optional string: `$` when empty.
pub fn opt(text: &str) -> String {
    if text.is_empty() { "$".into() } else { s(text) }
}

/// A STEP real (D-023): rounded to 1e-6, `-0` as `0.`, always with a decimal point.
pub fn real(v: f64) -> String {
    let r = (v * 1e6).round() / 1e6;
    let r = if r == 0.0 { 0.0 } else { r };
    let mut t = format!("{r}");
    if !t.contains('.') {
        t.push('.');
    }
    t
}

/// `(a,b,c)`
pub fn list<T: std::fmt::Display>(items: impl IntoIterator<Item = T>) -> String {
    let v: Vec<String> = items.into_iter().map(|x| x.to_string()).collect();
    format!("({})", v.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reals_always_have_a_point() {
        assert_eq!(real(7500.0), "7500.");
        assert_eq!(real(-0.0), "0.");
        assert_eq!(real(0.1 + 0.2), "0.3");
        assert_eq!(real(-150.5), "-150.5");
        assert_eq!(real(1e-5), "0.00001");
    }

    #[test]
    fn strings_are_escaped() {
        assert_eq!(s("it's"), "'it''s'");
        assert_eq!(s("a\\b"), "'a\\\\b'");
        assert_eq!(s("Kat Ş"), "'Kat \\X2\\015E\\X0\\'");
        assert_eq!(opt(""), "$");
    }

    #[test]
    fn entities_are_numbered_in_order() {
        let mut st = Step::default();
        let a = st.add("IFCCARTESIANPOINT", "(0.,0.,0.)");
        let b = st.add("IFCDIRECTION", "(0.,0.,1.)");
        assert_eq!((a.to_string(), b.to_string()), ("#1".into(), "#2".into()));
        let f = st.finish("x.ifc", "bimowl");
        assert!(f.contains("#2=IFCDIRECTION((0.,0.,1.));\n"));
        assert!(f.ends_with("END-ISO-10303-21;\n"));
    }
}
