// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Mustafa Keceli
//! Diagnostics in the one format every bimowl tool prints (D-006):
//!
//! ```text
//! tower.bimowl:12:5 error E0101 unknown type "C60"
//!   hint: declare it with `type column C60 section 600x600`
//! ```

use std::fmt;

/// How serious a diagnostic is. Errors make a command exit with a non-zero code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Warning,
    Error,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Severity::Warning => "warning",
            Severity::Error => "error",
        })
    }
}

/// One located message for the user or the agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub file: String,
    /// 1-based line.
    pub line: u32,
    /// 1-based column.
    pub col: u32,
    pub severity: Severity,
    /// Stable code such as `E0101`; never reused for a different meaning.
    pub code: &'static str,
    pub message: String,
    /// One line that tells how to fix it, when that is obvious.
    pub hint: Option<String>,
}

impl Diagnostic {
    pub fn error(
        file: impl Into<String>,
        line: u32,
        col: u32,
        code: &'static str,
        message: impl Into<String>,
    ) -> Self {
        Self::new(Severity::Error, file, line, col, code, message)
    }

    pub fn warning(
        file: impl Into<String>,
        line: u32,
        col: u32,
        code: &'static str,
        message: impl Into<String>,
    ) -> Self {
        Self::new(Severity::Warning, file, line, col, code, message)
    }

    fn new(
        severity: Severity,
        file: impl Into<String>,
        line: u32,
        col: u32,
        code: &'static str,
        message: impl Into<String>,
    ) -> Self {
        Self {
            file: file.into(),
            line,
            col,
            severity,
            code,
            message: message.into(),
            hint: None,
        }
    }

    #[must_use]
    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}:{}:{} {} {} {}",
            self.file, self.line, self.col, self.severity, self.code, self.message
        )?;
        if let Some(hint) = &self.hint {
            write!(f, "\n  hint: {hint}")?;
        }
        Ok(())
    }
}

/// One-line summary of a diagnostic list: `ok` or `2 errors, 1 warning`.
pub fn summary(diagnostics: &[Diagnostic]) -> String {
    let errors = diagnostics
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .count();
    let warnings = diagnostics.len() - errors;
    let plural = |n: usize, word: &str| format!("{n} {word}{}", if n == 1 { "" } else { "s" });
    match (errors, warnings) {
        (0, 0) => "ok".to_string(),
        (e, 0) => plural(e, "error"),
        (0, w) => plural(w, "warning"),
        (e, w) => format!("{}, {}", plural(e, "error"), plural(w, "warning")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_location_severity_code_message() {
        let d = Diagnostic::error("tower.bimowl", 12, 5, "E0101", "unknown type \"C60\"");
        assert_eq!(
            d.to_string(),
            "tower.bimowl:12:5 error E0101 unknown type \"C60\""
        );
    }

    #[test]
    fn hint_goes_on_its_own_indented_line() {
        let d = Diagnostic::warning("a.bimowl", 1, 1, "W0001", "level has no elements")
            .with_hint("add a template with `use`");
        assert_eq!(
            d.to_string(),
            "a.bimowl:1:1 warning W0001 level has no elements\n  hint: add a template with `use`"
        );
    }

    #[test]
    fn summary_counts_and_pluralises() {
        let e = Diagnostic::error("a", 1, 1, "E0001", "x");
        let w = Diagnostic::warning("a", 1, 1, "W0001", "y");
        assert_eq!(summary(&[]), "ok");
        assert_eq!(summary(std::slice::from_ref(&e)), "1 error");
        assert_eq!(summary(&[w.clone(), w.clone()]), "2 warnings");
        assert_eq!(summary(&[e.clone(), e, w]), "2 errors, 1 warning");
    }

    #[test]
    fn errors_sort_after_warnings() {
        assert!(Severity::Error > Severity::Warning);
    }
}
