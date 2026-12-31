// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Line lexer. The language is line-oriented: one statement per line, blocks by indentation.

use super::ast::Span;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    /// Word: letter or `_` first, then letters, digits, `_`, and `-` or `.` between them.
    Ident(String),
    /// Number in millimetres (unit suffix applied) and its source text.
    Num(f64, String),
    Str(String),
    Slash,
    DotDot,
    Comma,
    Plus,
    LParen,
    RParen,
    Star,
    /// `-` that does not start a number.
    Minus,
    Equals,
    Colon,
    /// The `x` of a size such as `600x600`.
    Times,
}

impl fmt::Display for Tok {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Tok::Ident(s) => write!(f, "\"{s}\""),
            Tok::Num(_, raw) => write!(f, "number {raw}"),
            Tok::Str(s) => write!(f, "string \"{s}\""),
            Tok::Slash => f.write_str("`/`"),
            Tok::DotDot => f.write_str("`..`"),
            Tok::Comma => f.write_str("`,`"),
            Tok::Plus => f.write_str("`+`"),
            Tok::LParen => f.write_str("`(`"),
            Tok::RParen => f.write_str("`)`"),
            Tok::Star => f.write_str("`*`"),
            Tok::Minus => f.write_str("`-`"),
            Tok::Colon => f.write_str("`:`"),
            Tok::Equals => f.write_str("`=`"),
            Tok::Times => f.write_str("`x`"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub tok: Tok,
    pub span: Span,
    /// 1-based column just past the token.
    pub end: u32,
}

/// One non-blank source line: its indentation (in columns) and tokens.
#[derive(Debug)]
pub struct Line {
    pub indent: u32,
    pub span: Span,
    pub tokens: Vec<Token>,
}

/// A lexical error: location, code, message, hint, and the line's indentation.
pub type LexError = (Span, &'static str, String, Option<&'static str>, u32);

fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// Splits `src` into lines of tokens. Blank and comment-only lines are dropped. A line with a
/// lexical error comes back as its error, so parsing continues on the next line.
pub fn lex(src: &str) -> Vec<Result<Line, LexError>> {
    src.lines()
        .enumerate()
        .filter_map(|(i, text)| {
            let b = text.as_bytes();
            let indent = b.iter().take_while(|c| matches!(c, b' ' | b'\t')).count() as u32;
            match lex_line(b, i as u32 + 1) {
                Ok(l) => l.map(Ok),
                Err((span, code, msg, hint)) => Some(Err((span, code, msg, hint, indent))),
            }
        })
        .collect()
}

type LineError = (Span, &'static str, String, Option<&'static str>);

fn lex_line(b: &[u8], line: u32) -> Result<Option<Line>, LineError> {
    let at = |i: usize| Span {
        line,
        col: i as u32 + 1,
    };
    let mut i = 0;
    while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
        if b[i] == b'\t' {
            return Err((
                at(i),
                "E0002",
                "tab in indentation".into(),
                Some("indent with spaces"),
            ));
        }
        i += 1;
    }
    let indent = i as u32;
    let mut tokens = Vec::new();
    let mut num_end = usize::MAX;
    while i < b.len() {
        let c = b[i];
        let start = i;
        let tok = match c {
            b' ' | b'\t' | b'\r' => {
                i += 1;
                continue;
            }
            b'#' => break,
            b'/' => single(&mut i, Tok::Slash),
            b',' => single(&mut i, Tok::Comma),
            b'+' => single(&mut i, Tok::Plus),
            b'(' => single(&mut i, Tok::LParen),
            b':' => single(&mut i, Tok::Colon),
            b')' => single(&mut i, Tok::RParen),
            b'*' => single(&mut i, Tok::Star),
            b'x' if num_end == i
                && b.get(i + 1)
                    .is_some_and(|c| c.is_ascii_digit() || b"(-".contains(c)) =>
            {
                single(&mut i, Tok::Times)
            }
            b'.' if b.get(i + 1) == Some(&b'.') => {
                i += 2;
                Tok::DotDot
            }
            b'"' => {
                i += 1;
                let s = i;
                while i < b.len() && b[i] != b'"' {
                    i += 1;
                }
                if i == b.len() {
                    return Err((
                        at(start),
                        "E0003",
                        "unterminated string".into(),
                        Some("close it with `\"`"),
                    ));
                }
                i += 1;
                Tok::Str(String::from_utf8_lossy(&b[s..i - 1]).into_owned())
            }
            b'0'..=b'9' if dotted_name_end(b, i) > i => {
                // a derived name such as `1.C-D` or `2-A`
                i = dotted_name_end(b, i);
                Tok::Ident(String::from_utf8_lossy(&b[start..i]).into_owned())
            }
            b'-' if b.get(i + 1).is_some_and(u8::is_ascii_digit) => number(b, &mut i, line)?,
            b'-' => single(&mut i, Tok::Minus),
            b'=' => single(&mut i, Tok::Equals),
            b'0'..=b'9' => number(b, &mut i, line)?,
            c if c.is_ascii_alphabetic() || c == b'_' => {
                while i < b.len()
                    && (is_word(b[i])
                        || (matches!(b[i], b'-' | b'.')
                            && b.get(i + 1).is_some_and(|&n| is_word(n))))
                {
                    i += 1;
                }
                Tok::Ident(String::from_utf8_lossy(&b[start..i]).into_owned())
            }
            _ => {
                let ch = String::from_utf8_lossy(&b[i..])
                    .chars()
                    .next()
                    .unwrap_or('?');
                let hint = (ch == '%').then_some("write it as a word: `max 20 percent`");
                return Err((at(i), "E0001", format!("unexpected character '{ch}'"), hint));
            }
        };
        if matches!(tok, Tok::Num(..)) {
            num_end = i;
        }
        tokens.push(Token {
            tok,
            span: at(start),
            end: i as u32 + 1,
        });
    }
    if tokens.is_empty() {
        return Ok(None);
    }
    Ok(Some(Line {
        indent,
        span: at(indent as usize),
        tokens,
    }))
}

/// End of a name that starts with digits and continues with `.`/`-` and a letter (`1.C-D`),
/// or `i` when the text at `i` is a plain number such as `2.5` or `600x600`.
fn dotted_name_end(b: &[u8], i: usize) -> usize {
    let mut j = i;
    while j < b.len() && b[j].is_ascii_digit() {
        j += 1;
    }
    let joins = |k: usize| {
        matches!(b.get(k), Some(b'.' | b'-'))
            && b.get(k + 1)
                .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
    };
    if !joins(j) {
        return i;
    }
    while j < b.len()
        && (is_word(b[j])
            || (matches!(b[j], b'-' | b'.') && b.get(j + 1).is_some_and(|&n| is_word(n))))
    {
        j += 1;
    }
    j
}

fn single(i: &mut usize, t: Tok) -> Tok {
    *i += 1;
    t
}

/// Number with an optional unit suffix (`mm`, `cm`, `m`); a following `x<digit>` is left for a
/// [`Tok::Times`].
fn number(b: &[u8], i: &mut usize, line: u32) -> Result<Tok, LineError> {
    let start = *i;
    if b[*i] == b'-' {
        *i += 1;
    }
    while *i < b.len() && b[*i].is_ascii_digit() {
        *i += 1;
    }
    if *i + 1 < b.len() && b[*i] == b'.' && b[*i + 1].is_ascii_digit() {
        *i += 1;
        while *i < b.len() && b[*i].is_ascii_digit() {
            *i += 1;
        }
    }
    let digits = std::str::from_utf8(&b[start..*i]).unwrap_or("0");
    let value: f64 = digits.parse().unwrap_or(0.0);
    let s = *i;
    while *i < b.len() && b[*i].is_ascii_alphabetic() {
        *i += 1;
    }
    let suffix = std::str::from_utf8(&b[s..*i]).unwrap_or("");
    let scale = match suffix {
        "" | "mm" => 1.0,
        "cm" => 10.0,
        "m" => 1000.0,
        "x" if b
            .get(*i)
            .is_some_and(|c| c.is_ascii_digit() || b"(-".contains(c)) =>
        {
            // `600x600`, `600x(w/2)`: stop before the `x`; lex_line turns it into Tok::Times
            *i = s;
            return Ok(Tok::Num(value, digits.to_string()));
        }
        _ => {
            return Err((
                Span {
                    line,
                    col: start as u32 + 1,
                },
                "E0004",
                format!("bad number \"{}\"", String::from_utf8_lossy(&b[start..*i])),
                Some("lengths are millimetres; allowed suffixes are mm, cm, m"),
            ));
        }
    };
    let raw = std::str::from_utf8(&b[start..*i]).unwrap_or("").to_string();
    Ok(Tok::Num((value * scale * 1e6).round() / 1e6, raw))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toks(src: &str) -> Vec<Tok> {
        let lines = lex(src);
        let line = lines.into_iter().next().unwrap().ok().unwrap();
        line.tokens.into_iter().map(|t| t.tok).collect()
    }

    fn num(v: f64, raw: &str) -> Tok {
        Tok::Num(v, raw.into())
    }

    #[test]
    fn units_sizes_and_negatives() {
        assert_eq!(
            toks("7.5m 25cm 300mm -400"),
            [
                num(7500.0, "7.5m"),
                num(250.0, "25cm"),
                num(300.0, "300mm"),
                num(-400.0, "-400")
            ]
        );
        assert_eq!(
            toks("600x600"),
            [num(600.0, "600"), Tok::Times, num(600.0, "600")]
        );
        assert_eq!(toks("3.2m"), [num(3200.0, "3.2m")]);
    }

    #[test]
    fn names_ranges_and_refs() {
        let id = |s: &str| Tok::Ident(s.into());
        assert_eq!(toks("L01..L28"), [id("L01"), Tok::DotDot, id("L28")]);
        assert_eq!(toks("1..4"), [num(1.0, "1"), Tok::DotDot, num(4.0, "4")]);
        assert_eq!(toks("core-w.1 B.1"), [id("core-w.1"), id("B.1")]);
        assert_eq!(
            toks("1.C-D 2-A 2.5"),
            [id("1.C-D"), id("2-A"), num(2.5, "2.5")]
        );
        assert_eq!(
            toks("C/3+(400,-400) # note"),
            [
                id("C"),
                Tok::Slash,
                num(3.0, "3"),
                Tok::Plus,
                Tok::LParen,
                num(400.0, "400"),
                Tok::Comma,
                num(-400.0, "-400"),
                Tok::RParen
            ]
        );
    }

    #[test]
    fn blank_and_comment_lines_are_dropped() {
        let lines = lex("\n# only a comment\n  \nbuilding \"x\"\n");
        assert_eq!(lines.len(), 1);
        let l = lines[0].as_ref().unwrap();
        assert_eq!((l.span.line, l.indent), (4, 0));
    }
}
