// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! The same model with one type in place of another, for one run: `W30` is read as `W30T` wherever a line
//! uses it. The lines that say what a type is stay as they are.

use super::Loader;

/// Files of `inner` with words read as others: (what is written, what is read).
pub struct Swapped<'a> {
    pub inner: &'a dyn Loader,
    pub words: &'a [(String, String)],
}

impl Loader for Swapped<'_> {
    fn read(&self, path: &str) -> Result<String, String> {
        let text = self.inner.read(path)?;
        let lines = text.split('\n').map(|l| swap(l, self.words).0);
        Ok(lines.collect::<Vec<_>>().join("\n"))
    }

    fn bytes(&self, path: &str) -> Result<Vec<u8>, String> {
        self.inner.bytes(path)
    }
}

/// A line with the words swapped, and whether any was: whole words outside of quotes and comments.
pub fn swap(line: &str, words: &[(String, String)]) -> (String, bool) {
    if line.trim_start().starts_with("type ") {
        return (line.to_string(), false);
    }
    swap_words(line, words)
}

/// The same of any line, also of those that say what a type is.
pub fn swap_words(line: &str, words: &[(String, String)]) -> (String, bool) {
    let of = |c: char| c.is_alphanumeric() || "_-./*$".contains(c);
    let (mut out, mut any) = (String::with_capacity(line.len()), false);
    let (mut rest, mut quoted) = (line, false);
    while let Some(c) = rest.chars().next() {
        if c == '#' && !quoted {
            out.push_str(rest);
            break;
        }
        let end = match quoted || !of(c) {
            true => c.len_utf8(),
            false => rest.find(|c| !of(c)).unwrap_or(rest.len()),
        };
        let (word, more) = rest.split_at(end);
        quoted ^= c == '"';
        match words.iter().find(|w| w.0 == word && !quoted) {
            Some(w) => {
                any = true;
                out.push_str(&w.1);
            }
            None => out.push_str(word),
        }
        rest = more;
    }
    (out, any)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_words_outside_of_quotes() {
        let words = [("W30".to_string(), "W30T".to_string())];
        let of = |l: &str| swap(l, &words);
        assert_eq!(
            of("  wall W30 along 1, W30"),
            ("  wall W30T along 1, W30T".into(), true)
        );
        for same in [
            "type wall W30 thickness 300",
            "  wall W301 along 1 as x.W30",
            "  label \"a W30 wall\"  # not W30",
        ] {
            assert_eq!(of(same), (same.to_string(), false));
        }
    }
}
