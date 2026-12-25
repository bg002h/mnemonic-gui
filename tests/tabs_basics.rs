//! GUI mr/mt/me tabs (SPEC_gui_mr_mt_me_tabs.md §7, §8): the tab list, the
//! persisted names, the version gate names, and the install tooltip.

use mnemonic_gui::app::{missing_binary_tooltip, CliTab};
use mnemonic_gui::cli_version::pinned_version_for;
use mnemonic_gui::persistence::{restore_selections, PersistedState};

#[test]
fn tab_order_is_mnemonic_md_ms_mk_mr_mt_me() {
    let names: Vec<&str> = CliTab::ALL.iter().map(|t| t.bin_name()).collect();
    assert_eq!(names, ["mnemonic", "md", "ms", "mk", "mr", "mt", "me"]);
}

#[test]
fn last_cli_tab_round_trips_the_three_new_names() {
    for name in ["mr", "mt", "me"] {
        let tab = CliTab::from_bin_name(name).expect(name);
        assert_eq!(tab.bin_name(), name);
        let st = PersistedState {
            last_cli_tab: name.to_string(),
            ..PersistedState::default()
        };
        let (restored, _) = restore_selections(&st, |_| true);
        assert_eq!(restored, tab, "{name}");
    }
}

#[test]
fn each_new_tab_default_subcommand() {
    let (_, subs) = restore_selections(&PersistedState::default(), |_| true);
    assert_eq!(subs[&CliTab::Mr], "decode");
    assert_eq!(subs[&CliTab::Mt], "inspect");
    assert_eq!(subs[&CliTab::Me], "ndef");
}

#[test]
fn pinned_version_for_returns_some_for_the_three_new_names() {
    assert_eq!(pinned_version_for("mr"), Some("mr 0.1.0-alpha.7"));
    assert_eq!(pinned_version_for("mt"), Some("mt 0.6.0"));
    assert_eq!(pinned_version_for("me"), Some("me 0.17.0+5b1fc881"));
}

#[test]
fn missing_binary_tooltip_names_a_real_install_line_per_cli() {
    for tab in CliTab::ALL {
        let t = missing_binary_tooltip(*tab);
        assert!(!t.contains("<repo-url>"), "{t}");
        assert!(t.contains(tab.bin_name()), "{t}");
    }
    let me = missing_binary_tooltip(CliTab::Me);
    assert!(
        me.contains("release archive") && me.contains("me-preview"),
        "{me}"
    );
    let mr = missing_binary_tooltip(CliTab::Mr);
    assert!(mr.contains("no release archive yet"), "{mr}");
    let mt = missing_binary_tooltip(CliTab::Mt);
    assert!(mt.contains("mnemonic-transaction"), "{mt}");
    let version = pinned_version_for("mt").unwrap().trim_start_matches("mt ");
    assert!(mt.contains(&format!("cargo install --locked --git https://github.com/bg002h/mnemonic-transaction --tag mt-cli-v{version} mt-cli")), "{mt}");
}

#[test]
fn install_hints_follow_all_pinned_releases() {
    let pins = include_str!("../pinned-upstream.toml")
        .parse::<toml::Table>()
        .unwrap();
    for &tab in CliTab::ALL {
        let pin = &pins[tab.bin_name()];
        let tag = pin["tag"].as_str().unwrap();
        let url = pin["url"].as_str().unwrap();
        let help = missing_binary_tooltip(tab);
        assert!(help.contains(tag) && help.contains(url), "{help}");
        assert!(!help.contains("<pinned") && !help.contains("pinned-upstream.toml"));
        if tab != CliTab::Me {
            let package = pin["workspace-member-path"]
                .as_str()
                .unwrap()
                .rsplit('/')
                .next()
                .unwrap();
            assert!(
                help.contains(&format!(
                    "cargo install --locked --git {url} --tag {tag} {package}"
                )),
                "{help}"
            );
        }
        if tab == CliTab::Md {
            assert!(help.contains("--features cli-compiler"));
        }
    }
}
