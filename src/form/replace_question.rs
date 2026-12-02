//! The GUI-wide "Replace?" question (Brian 2026-11-23 Q4; tabs spec section 5
//! item 4a).
//!
//! At Run, for each Save-dialog path row whose path exists and is not a
//! folder, in form order, the GUI asks [`question`] with the buttons
//! [`REPLACE`] (go on to the next question, then run) and [`GO_BACK`] (do not
//! run). It asks every Run, even when the native Save dialog already asked: a
//! typed path bypasses the dialog. A missing path or a folder asks nothing
//! (the CLI handles the folder case); an Open or Directory row never asks.
//! The CLI still creates the file; the GUI writes nothing.
//!
//! "Exists" is `symlink_metadata` succeeding; "folder" is that metadata's
//! `is_dir`, so a symlink (even to a folder) counts as an existing non-folder.
//! A row declaring a stdio sentinel (`-`) names stdout, not a file, and asks
//! nothing for that value.

use crate::schema::{FlagKind, FlagSchema, PathDialog};

/// The Replace button.
pub const REPLACE: &str = "Replace";
/// The Go back button.
pub const GO_BACK: &str = "Go back";

/// The question, verbatim.
pub fn question(path: &str) -> String {
    format!("A file already exists at {path}. Replace it?")
}

/// The existing non-folder paths of the Save rows, in the order of `flags`
/// (form order), read from the planned `argv` (`<flag> <value>` pairs, so only
/// rows that run are asked).
pub fn existing_save_paths(flags: &[FlagSchema], argv: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for f in flags {
        let FlagKind::Path {
            stdio_sentinel,
            dialog: PathDialog::Save,
        } = f.kind
        else {
            continue;
        };
        for (i, tok) in argv.iter().enumerate() {
            if tok != f.name {
                continue;
            }
            let Some(value) = argv.get(i + 1) else {
                continue;
            };
            if value.is_empty() || (stdio_sentinel && value == "-") {
                continue;
            }
            if std::fs::symlink_metadata(value).is_ok_and(|m| !m.is_dir()) {
                out.push(value.clone());
            }
        }
    }
    out
}

/// The questions still to ask for one Run.
#[derive(Clone, Debug)]
pub struct ReplaceQuestions {
    paths: Vec<String>,
    next: usize,
}

impl ReplaceQuestions {
    pub fn new(paths: Vec<String>) -> Self {
        Self { paths, next: 0 }
    }

    /// The path of the question to ask now; `None` when all are answered.
    pub fn current(&self) -> Option<&str> {
        self.paths.get(self.next).map(String::as_str)
    }

    /// Answer the current question with Replace. True when none is left, so
    /// the Run goes on.
    pub fn replace(&mut self) -> bool {
        self.next += 1;
        self.next >= self.paths.len()
    }
}
