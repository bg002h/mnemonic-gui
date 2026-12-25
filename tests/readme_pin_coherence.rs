//! Guards the bug class "mnemonic-gui README install-command `--tag` pins
//! drift from `pinned-upstream.toml` / `Cargo.toml`" (FOLLOWUP
//! `gui-readme-install-pin-coherence-guard`).
//!
//! The README's `cargo install … --tag <X>` block claims the pinned tags
//! "match `pinned-upstream.toml`" — but nothing enforced it, and the pins
//! drifted THREE versions (self `mnemonic-gui-v0.22.0`, toolkit
//! `mnemonic-toolkit-v0.41.0`) before the v0.25.0 cycle backfilled them.
//! This pure-logic test (no binary, no network) promotes that prose to a
//! gate, mirroring `pin_coherence.rs` (Cargo↔pinned-upstream) and the
//! toolkit's `readme_version_current.rs`.
//!
//! Each README `cargo install … --tag <TAG> <pkg>` line must satisfy:
//!   - the `mnemonic-gui` self-line: `<TAG>` == `mnemonic-gui-v{Cargo.toml version}`
//!   - `mnemonic-toolkit` / `md-cli` / `ms-cli` / `mk-cli`: `<TAG>` == the
//!     matching `pinned-upstream.toml` `[mnemonic|md|ms|mk].tag`.
//!
//! Except while `Cargo.toml` is ahead of the latest release: a version bumped
//! but not yet tagged stays under CHANGELOG `## Unreleased` (cut-release
//! promotes it to a `## mnemonic-gui [N]` heading when it tags). Then the
//! install lines document the latest release, whose tag does exist: the
//! self-line names the newest `## mnemonic-gui [X]` heading, and the four
//! sibling lines name that release's pins, which this offline test cannot
//! read, so it checks only that the README still states each current
//! `pinned-upstream.toml` tag (the pins of the unreleased master).
//!
//! The install lines use column-alignment padding (runs of spaces), so the
//! parser tokenizes on whitespace (`split_whitespace`), not single spaces.
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::Path;

fn read(name: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(name)).unwrap()
}

/// Extract `package -> tag` from every `cargo install … --tag <TAG> <pkg>`
/// line in the README. The package is the trailing token; the tag is the
/// token after `--tag`.
fn readme_install_pins() -> HashMap<String, String> {
    let readme = read("README.md");
    let mut out = HashMap::new();
    for line in readme.lines() {
        let line = line.trim();
        if !line.starts_with("cargo install") || !line.contains("--tag") {
            continue;
        }
        let toks: Vec<&str> = line.split_whitespace().collect();
        let tag_idx = toks
            .iter()
            .position(|t| *t == "--tag")
            .expect("a `--tag` token in a cargo-install line");
        let tag = (*toks.get(tag_idx + 1).expect("a tag after `--tag`")).to_string();
        let pkg = (*toks.last().expect("a trailing package name")).to_string();
        out.insert(pkg, tag);
    }
    out
}

fn pinned_upstream_tag(section: &str) -> String {
    let pinned: toml::Value = toml::from_str(&read("pinned-upstream.toml")).unwrap();
    pinned[section]["tag"]
        .as_str()
        .unwrap_or_else(|| panic!("pinned-upstream.toml [{section}].tag"))
        .to_string()
}

/// The newest `## mnemonic-gui [X] …` heading in CHANGELOG.md: the latest
/// release.
fn latest_released_version() -> String {
    read("CHANGELOG.md")
        .lines()
        .find_map(|l| {
            l.strip_prefix("## mnemonic-gui [")
                .and_then(|r| r.split_once(']'))
                .map(|(v, _)| v.to_string())
        })
        .expect("a `## mnemonic-gui [X]` release heading in CHANGELOG.md")
}

fn cargo_version() -> String {
    let cargo: toml::Value = toml::from_str(&read("Cargo.toml")).unwrap();
    cargo["package"]["version"]
        .as_str()
        .expect("Cargo.toml [package].version")
        .to_string()
}

#[test]
fn readme_install_tags_match_pins() {
    let pins = readme_install_pins();
    let released = latest_released_version();

    if released != cargo_version() {
        // Cargo.toml is ahead of the latest release (module doc).
        let readme = read("README.md");
        assert_eq!(
            pins.get("mnemonic-gui").map(String::as_str),
            Some(format!("mnemonic-gui-v{released}").as_str()),
            "Cargo.toml is {} but CHANGELOG's newest release is {released}: the README \
             `cargo install … mnemonic-gui` line must name the released tag",
            cargo_version()
        );
        for (pkg, section) in [
            ("mnemonic-toolkit", "mnemonic"),
            ("md-cli", "md"),
            ("ms-cli", "ms"),
            ("mk-cli", "mk"),
        ] {
            assert!(
                pins.contains_key(pkg),
                "README is missing a `cargo install … --tag … {pkg}` line"
            );
            let tag = pinned_upstream_tag(section);
            assert!(
                readme.contains(&tag),
                "README does not state master's `{section}` pin `{tag}`"
            );
        }
        return;
    }

    // Drive from the five expected install targets: each MUST be present and
    // its `--tag` MUST equal its source of truth (Cargo version for the GUI
    // self-tag; pinned-upstream.toml for the four siblings).
    let expectations: [(&str, String); 5] = [
        ("mnemonic-gui", format!("mnemonic-gui-v{}", cargo_version())),
        ("mnemonic-toolkit", pinned_upstream_tag("mnemonic")),
        ("md-cli", pinned_upstream_tag("md")),
        ("ms-cli", pinned_upstream_tag("ms")),
        ("mk-cli", pinned_upstream_tag("mk")),
    ];

    for (pkg, expected) in expectations {
        let actual = pins.get(pkg).unwrap_or_else(|| {
            panic!(
                "README is missing a `cargo install … --tag … {pkg}` line; \
                 found install targets: {:?}",
                pins.keys().collect::<Vec<_>>()
            )
        });
        assert_eq!(
            *actual, expected,
            "README install-pin drift for `{pkg}`: README `--tag {actual}` != \
             expected `{expected}`. Bump the README `cargo install` line in \
             lockstep with the Cargo.toml version / pinned-upstream.toml tag."
        );
    }
}

/// The tip of a greyed tab and the README give the same command. The README's
/// `md` had no compiler, and the form "md compile" needs one.
#[test]
fn readme_and_the_tab_tip_give_the_same_install_command() {
    use mnemonic_gui::app::{missing_binary_tooltip, CliTab};
    let words = |s: &str| {
        s.split_whitespace()
            .map(String::from)
            .collect::<BTreeSet<_>>()
    };
    let readme: Vec<_> = read("README.md").lines().map(words).collect();
    for tab in [
        CliTab::Mnemonic,
        CliTab::Md,
        CliTab::Ms,
        CliTab::Mk,
        CliTab::Mr,
        CliTab::Mt,
    ] {
        let tip = missing_binary_tooltip(tab);
        let command = tip
            .lines()
            .find(|l| l.starts_with("cargo install"))
            .unwrap();
        assert!(
            readme.contains(&words(command)),
            "not in the README: {command}"
        );
    }
}

/// Review F-M4 / r2-n2: README "Install" and the CHANGELOG G1 entry tell a
/// GUI-only upgrader that Runs need the pinned CLI versions.
#[test]
fn readme_and_changelog_say_runs_need_the_pinned_cli_versions() {
    let readme = read("README.md");
    let install =
        &readme[readme.find("## Install").unwrap()..readme.find("## Screenshots").unwrap()];
    assert!(install.contains("Upgrading the GUI alone is not enough."));
    assert!(install.contains("Before every Run"));
    assert!(install.contains("pinned version above\nor newer"));
    let changelog = read("CHANGELOG.md");
    // The unreleased prose sits between the top and the first release heading.
    // In strict mode (newest heading == Cargo version) cut-release has put the
    // new heading above that prose, so the slice runs to the SECOND heading
    // (Unreleased + the current release's section).
    let mut headings = changelog.match_indices("## mnemonic-gui [").map(|(i, _)| i);
    let first = headings.next().unwrap();
    let end = if latest_released_version() == cargo_version() {
        headings.next().unwrap_or(changelog.len())
    } else {
        first
    };
    let unreleased = &changelog[..end];
    let floors = unreleased
        .lines()
        .find(|line| line.starts_with("Upgrading the GUI alone is not enough:"))
        .expect("active changelog must state runtime minimums");
    for cli in ["mnemonic", "md", "ms", "mk", "mr", "mt", "me"] {
        let pin = mnemonic_gui::cli_version::pinned_version_for(cli).unwrap();
        let label = format!("`{cli}` older than ");
        let mut values = floors.match_indices(label.as_str()).map(|(i, _)| {
            floors[i + label.len()..]
                .split_whitespace()
                .next()
                .unwrap()
                .trim_end_matches([',', '.'])
        });
        let version = values
            .next()
            .unwrap_or_else(|| panic!("missing floor for {cli}"));
        assert_eq!(format!("{cli} {version}"), pin, "wrong floor in CHANGELOG");
        assert!(values.next().is_none(), "duplicate floor for {cli}");
    }
}
