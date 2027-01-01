//! Task navigation displays only a validated version token. A working entry
//! here is no authority to send private input or to skip the run-time checks.
use crate::{app::CliTab, cli_version, path_detect::Detected};
use bitcoin::hashes::{sha256, Hash};
use std::path::{Path, PathBuf};

const MD_MINIMAL: &str = "efb4569fdd4608387a13453323f5b2f6e63ff25b01ef60846fc769e60295fabb";
pub(super) const COMPILER_NOTICE: &str =
    "This build of md cannot compile a policy. Install the linux-amd64 build.";

pub(super) fn required(tool: CliTab) -> &'static str {
    cli_version::pinned_version_for(tool.bin_name())
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
}

#[derive(Debug, Default)]
pub(super) struct Program {
    pub version: Option<String>,
    pub executable: Option<PathBuf>,
    pub minimal: bool,
}

fn is_minimal(path: &Path) -> bool {
    let Ok(mut file) = std::fs::File::open(path) else {
        return false;
    };
    let mut hash = sha256::Hash::engine();
    std::io::copy(&mut file, &mut hash).is_ok()
        && sha256::Hash::from_engine(hash).to_string() == MD_MINIMAL
}

impl Program {
    pub fn check(tool: CliTab, detected: &Detected) -> Self {
        let Detected::Found(path) = detected else {
            return Self::default();
        };
        let Some(line) = path.to_str().and_then(|name| cli_version::probe(name).ok()) else {
            return Self::default();
        };
        let mut words = line.split_whitespace();
        if words.next() != Some(tool.bin_name()) {
            return Self::default();
        }
        let Some(token) = words
            .next()
            .filter(|v| v.len() <= 40 && semver::Version::parse(v).is_ok())
        else {
            return Self::default();
        };
        let matched = token == required(tool);
        Self {
            version: Some(token.to_owned()),
            executable: matched.then(|| path.clone()),
            minimal: matched && tool == CliTab::Md && is_minimal(path),
        }
    }

    pub fn found(&self) -> &str {
        self.version.as_deref().unwrap_or("missing")
    }

    pub fn available(&self, command: &str) -> bool {
        self.executable.is_some() && !(self.minimal && command == "compile")
    }
    pub fn notice(&self, tool: CliTab) -> String {
        format!(
            "{} unavailable. Need {}. Found {}. Choose installation.",
            tool.bin_name(),
            required(tool),
            self.found()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "checks both pinned Linux md executables"]
    fn identify_the_installed_md_build() {
        for (key, minimal) in [("MD_MINIMAL_BIN", true), ("MD_BIN", false)] {
            let path = std::env::var_os(key).expect("supply both md builds");
            let md = Program::check(CliTab::Md, &Detected::Found(path.into()));
            assert!(md.available("decode"));
            assert_eq!(md.minimal, minimal);
            assert_eq!(md.available("compile"), !minimal);
        }
    }

    #[test]
    fn minimal_md_only_closes_policy_compilation() {
        let md = Program {
            executable: Some("md".into()),
            minimal: true,
            ..Default::default()
        };
        assert!(!md.available("compile"));
        assert!(md.available("encode") && md.available("decode"));
        assert_eq!(
            Program::default().notice(CliTab::Md),
            "md unavailable. Need 0.30.0. Found missing. Choose installation."
        );
    }
}
