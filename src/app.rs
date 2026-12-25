//! Top-level app state (SPEC §B.2 + Phase 6 R1 I-3 fold).
//!
//! Tracks: which CLI tab is active, which subcommand is selected on each
//! tab, and the `path_detect` result per CLI (used by the tab strip to
//! grey unavailable tabs per SPEC §8 error class 1).
//!
//! This file holds the data layer (tab, subcommand and `path_detect` state);
//! the eframe loop renders from it (tab strip, grey-out styling, tooltip
//! text).

use crate::path_detect::{self, Detected};

/// One of the seven constellation CLIs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CliTab {
    Mnemonic,
    Md,
    Ms,
    Mk,
    Mr,
    Mt,
    Me,
}

impl CliTab {
    pub const ALL: &'static [CliTab] = &[
        CliTab::Mnemonic,
        CliTab::Md,
        CliTab::Ms,
        CliTab::Mk,
        CliTab::Mr,
        CliTab::Mt,
        CliTab::Me,
    ];

    pub fn bin_name(self) -> &'static str {
        match self {
            CliTab::Mnemonic => "mnemonic",
            CliTab::Md => "md",
            CliTab::Ms => "ms",
            CliTab::Mk => "mk",
            CliTab::Mr => "mr",
            CliTab::Mt => "mt",
            CliTab::Me => "me",
        }
    }

    /// Inverse of [`CliTab::bin_name`] — parse a persisted `last_cli_tab`
    /// string back to a tab. Unknown/stale names yield `None`; the caller
    /// picks the fallback (v0.35.0 Phase-8 wiring: `Mnemonic`).
    pub fn from_bin_name(name: &str) -> Option<CliTab> {
        match name {
            "mnemonic" => Some(CliTab::Mnemonic),
            "md" => Some(CliTab::Md),
            "ms" => Some(CliTab::Ms),
            "mk" => Some(CliTab::Mk),
            "mr" => Some(CliTab::Mr),
            "mt" => Some(CliTab::Mt),
            "me" => Some(CliTab::Me),
            _ => None,
        }
    }
}

/// Boot-time scan of `$PATH` for each of the 7 CLIs + active-tab/
/// active-subcommand selection.
#[derive(Debug, Clone)]
pub struct AppState {
    pub mnemonic_detect: Detected,
    pub md_detect: Detected,
    pub ms_detect: Detected,
    pub mk_detect: Detected,
    pub mr_detect: Detected,
    pub mt_detect: Detected,
    pub me_detect: Detected,
    pub active_tab: CliTab,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            mnemonic_detect: Detected::NotFound,
            md_detect: Detected::NotFound,
            ms_detect: Detected::NotFound,
            mk_detect: Detected::NotFound,
            mr_detect: Detected::NotFound,
            mt_detect: Detected::NotFound,
            me_detect: Detected::NotFound,
            active_tab: CliTab::Mnemonic,
        }
    }
}

impl AppState {
    /// Build by running `path_detect` for each of the 7 CLIs. Phase 4+
    /// `init_tracing` will have logged each detection result by the time
    /// the GUI is ready to render.
    pub fn detect_all() -> Self {
        Self {
            mnemonic_detect: Self::probe_found("mnemonic", path_detect::detect("mnemonic")),
            md_detect: Self::probe_found("md", path_detect::detect("md")),
            ms_detect: Self::probe_found("ms", path_detect::detect("ms")),
            mk_detect: Self::probe_found("mk", path_detect::detect("mk")),
            mr_detect: Self::probe_found("mr", path_detect::detect("mr")),
            mt_detect: Self::probe_found("mt", path_detect::detect("mt")),
            me_detect: Self::probe_found("me", path_detect::detect("me")),
            active_tab: CliTab::Mnemonic,
        }
    }

    /// The identity probe (spec §7) on a `$PATH` hit: a binary that is not
    /// this project's CLI becomes `Rejected`; a miss stays a miss.
    pub fn probe_found(name: &str, found: Detected) -> Detected {
        match found {
            Detected::Found(p) => match crate::identity::probe(name, &p) {
                Ok(()) => Detected::Found(p),
                Err(_) => Detected::Rejected(p),
            },
            other => other,
        }
    }

    /// `Detected` result for a given tab.
    pub fn detect_for(&self, tab: CliTab) -> &Detected {
        match tab {
            CliTab::Mnemonic => &self.mnemonic_detect,
            CliTab::Md => &self.md_detect,
            CliTab::Ms => &self.ms_detect,
            CliTab::Mk => &self.mk_detect,
            CliTab::Mr => &self.mr_detect,
            CliTab::Mt => &self.mt_detect,
            CliTab::Me => &self.me_detect,
        }
    }

    /// True iff the tab's CLI binary is on `$PATH`. The tab-strip widget
    /// renders disabled-state for this iff `false`.
    pub fn tab_available(&self, tab: CliTab) -> bool {
        matches!(self.detect_for(tab), Detected::Found(_))
    }
}

/// The repository a tab's CLI comes from, for the identity tooltip.
fn repo_name(tab: CliTab) -> &'static str {
    match tab {
        CliTab::Mnemonic => "mnemonic-toolkit",
        CliTab::Md => "descriptor-mnemonic",
        CliTab::Ms => "mnemonic-secret",
        CliTab::Mk => "mnemonic-key",
        CliTab::Mr => "mnemonic-refugium",
        CliTab::Mt => "mnemonic-transaction",
        CliTab::Me => "mnemonic-engrave",
    }
}

/// Tooltip for a tab whose `$PATH` binary failed the identity probe.
pub fn rejected_binary_tooltip(tab: CliTab, found: &std::path::Path) -> String {
    format!(
        "`{}` is not {}'s `{}`.\n{}",
        found.display(),
        repo_name(tab),
        tab.bin_name(),
        missing_binary_tooltip(tab)
    )
}

/// The tooltip of a greyed-out tab, by why it is greyed out.
pub fn tab_unavailable_tooltip(detected: &Detected, tab: CliTab) -> String {
    match detected {
        Detected::Rejected(p) => rejected_binary_tooltip(tab, p),
        _ => missing_binary_tooltip(tab),
    }
}

/// Tooltip text for a greyed-out (NotFound) tab, per SPEC §8 error class 1.
/// Call only when `tab_available(tab) == false`; always returns the full
/// tooltip string (never `None` — the prior `Option<String>` design was
/// dropped during Phase 6 R1 fold; R2 I-1 corrects this doc comment to
/// match the actual unconditional-String contract).
pub fn missing_binary_tooltip(tab: CliTab) -> String {
    let cli = tab.bin_name();
    let mt_install;
    let how = match tab {
        CliTab::Mnemonic => {
            "cargo install --locked --git https://github.com/bg002h/mnemonic-toolkit \
             --tag <pinned tag> mnemonic-toolkit"
        }
        CliTab::Md => {
            "cargo install --locked --git https://github.com/bg002h/descriptor-mnemonic \
             --tag <pinned tag> md-cli"
        }
        CliTab::Ms => {
            "cargo install --locked --git https://github.com/bg002h/mnemonic-secret \
             --tag <pinned tag> ms-cli"
        }
        CliTab::Mk => {
            "cargo install --locked --git https://github.com/bg002h/mnemonic-key \
             --tag <pinned tag> mk-cli"
        }
        CliTab::Mr => {
            "cargo install --locked --git https://github.com/bg002h/mnemonic-refugium \
             --tag <pinned tag> mr-cli\n\
             (mr has no release archive yet.)"
        }
        CliTab::Mt => {
            let version = crate::schema::mt::SCHEMA.pinned_version.trim_start_matches("mt ");
            mt_install = format!(
                "cargo install --locked --git https://github.com/bg002h/mnemonic-transaction --tag mt-cli-v{version} mt-cli"
            );
            &mt_install

        }
        CliTab::Me => {
            "install the release archive from https://github.com/bg002h/mnemonic-engrave \
             (it carries the me-preview sidecar that `me bundle --preview` needs); \
             cargo install builds only `me`"
        }
    };
    format!(
        "`{cli}` binary not found on $PATH.\nInstall via: {how}\n\
         (pinned tags: pinned-upstream.toml)"
    )
}
