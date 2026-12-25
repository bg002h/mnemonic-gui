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
//! What the form's program does with an existing file decides ([`before_run`],
//! `schema::out_existing`): a program that replaces only with `--replace` gets
//! it for that run on Replace, and asks nothing when the box is ticked; a
//! program that never replaces stops the run with [`never_replaces`].
//!
//! "Exists" is `symlink_metadata` succeeding; "folder" is that metadata's
//! `is_dir`, so a symlink (even to a folder) counts as an existing non-folder.
//! A row declaring a stdio sentinel (`-`) names stdout, not a file, and asks
//! nothing for that value.

use crate::schema::out_existing::{on_existing, OnExisting, REPLACE_FLAG};
use crate::schema::{FlagKind, FlagSchema, FlagValue, FormState, PathDialog};

/// `f` on the form as a run that replaces a file has it: with `--replace`
/// ticked. The form is put back as it was; the box does not stay ticked.
pub fn with_replace<T>(state: &mut FormState, f: impl FnOnce(&FormState) -> T) -> T {
    let ticked = FlagValue::Boolean(true);
    let at = state.values.iter().position(|(n, _)| n == REPLACE_FLAG);
    let old = match at {
        Some(i) => Some(std::mem::replace(&mut state.values[i].1, ticked)),
        None => {
            state.values.push((REPLACE_FLAG.to_string(), ticked));
            None
        }
    };
    let out = f(state);
    match (at, old) {
        (Some(i), Some(v)) => state.values[i].1 = v,
        _ => {
            state.values.pop();
        }
    }
    out
}

/// The Replace button.
pub const REPLACE: &str = "Replace";
/// The Go back button.
pub const GO_BACK: &str = "Go back";

/// The question, verbatim.
pub fn question(path: &str) -> String {
    format!("A file already exists at {path}. Replace it?")
}

/// The text for a path that the form's program never replaces.
pub fn never_replaces(path: &str) -> String {
    if std::path::Path::new(path).is_symlink() {
        return format!("{path} is a symbolic link. Choose a regular file or a new file name.");
    }
    format!("A file already exists at {path}. This command never replaces a file. Choose another file name.")
}

/// What a Run does about existing output files.
#[derive(Debug, PartialEq, Eq)]
pub enum BeforeRun {
    /// Do not run: the program never replaces the file at this path.
    Stop(String),
    /// Ask about each path in turn (none: run). With `pass_replace`, the run
    /// after the answers carries `--replace`.
    Ask { paths: Vec<String>, pass_replace: bool },
}

/// The decision for one Run of `cli sub` with the planned `argv`.
pub fn before_run(cli: &str, sub: &str, flags: &[FlagSchema], argv: &[String]) -> BeforeRun {
    let has = |token: &str| argv.iter().any(|t| t == token);
    let mut paths = Vec::new();
    let mut pass_replace = false;
    for (flag, path) in existing_save_rows(flags, argv) {
        if std::path::Path::new(&path).is_symlink() {
            return BeforeRun::Stop(path);
        }
        match on_existing(cli, sub, flag) {
            Some(OnExisting::Never) => return BeforeRun::Stop(path),
            Some(OnExisting::ReplaceFlag { never_with }) => {
                if never_with.iter().any(|token| has(token)) {
                    return BeforeRun::Stop(path);
                }
                if !has(REPLACE_FLAG) {
                    pass_replace = true;
                    paths.push(path);
                }
            }
            // `every_save_row_has_one_table_entry`: no row is unlisted.
            Some(OnExisting::Replaces) | None => paths.push(path),
        }
    }
    BeforeRun::Ask {
        paths,
        pass_replace,
    }
}

/// The existing non-folder paths of the Save rows, in the order of `flags`
/// (form order), read from the planned `argv` (`<flag> <value>` pairs, so only
/// rows that run are asked).
pub fn existing_save_paths(flags: &[FlagSchema], argv: &[String]) -> Vec<String> {
    existing_save_rows(flags, argv)
        .into_iter()
        .map(|(_, path)| path)
        .collect()
}

/// [`existing_save_paths`], each with its flag.
fn existing_save_rows(flags: &[FlagSchema], argv: &[String]) -> Vec<(&'static str, String)> {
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
                out.push((f.name, value.clone()));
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
