//! `mt --bitcoin-cli` named exception (coordinator ruling, spec §3): the field
//! is emitted whenever non-empty, even when it equals the CLI's own default
//! `bitcoin-cli`, because naming the flag makes the node REQUIRED; empty means
//! the flag is not named. The mirror carries `default_value: None`
//! (`BITCOIN_CLI_GUI_EMPTY_DEFAULT`), and the live default is checked here.

use mnemonic_gui::form::invocation::assemble_argv;
use mnemonic_gui::schema::mt::{BITCOIN_CLI_GUI_EMPTY_DEFAULT, SCHEMA};
use mnemonic_gui::schema::{FlagValue, FormState};

fn argv_with(verb: &str, v: &str) -> Vec<String> {
    let sub = SCHEMA.subcommands.iter().find(|s| s.name == verb).unwrap();
    let mut st = FormState::default();
    if !v.is_empty() {
        st.values.push(("--bitcoin-cli".into(), FlagValue::Path(v.into())));
    }
    assemble_argv(&SCHEMA, sub, &st)
}

#[test]
fn bitcoin_cli_field_equal_to_the_cli_default_is_still_emitted() {
    for verb in ["encode", "decode", "inspect", "verify"] {
        let a = argv_with(verb, "bitcoin-cli");
        let at = a.iter().position(|t| t == "--bitcoin-cli").unwrap_or_else(|| panic!("{verb}: {a:?}"));
        assert_eq!(a[at + 1], "bitcoin-cli", "{verb}: {a:?}");
        assert!(
            a.windows(2).any(|w| w == ["--bitcoin-cli", "bitcoin-cli"]),
            "{verb}: {a:?}"
        );
    }
}

#[test]
fn an_empty_bitcoin_cli_field_does_not_name_the_flag() {
    for verb in ["encode", "decode", "inspect", "verify"] {
        let a = argv_with(verb, "");
        assert!(!a.iter().any(|t| t == "--bitcoin-cli"), "{verb}: {a:?}");
    }
}

#[test]
fn a_named_path_is_emitted() {
    let a = argv_with("decode", "/opt/bin/bitcoin-cli");
    assert!(a.windows(2).any(|w| w == ["--bitcoin-cli", "/opt/bin/bitcoin-cli"]), "{a:?}");
}

#[test]
fn the_mirror_default_is_none_on_every_verb_that_has_the_flag() {
    for sub in SCHEMA.subcommands {
        for f in sub.flags.iter().filter(|f| f.name == "--bitcoin-cli") {
            assert_eq!(f.default_value, None, "{}", sub.name);
        }
    }
}

#[test]
fn the_live_gui_schema_default_is_still_the_named_exception_value() {
    let bin = std::env::var_os("MT_BIN").unwrap_or_else(|| "mt".into());
    let out = match std::process::Command::new(&bin).arg("gui-schema").output() {
        Ok(o) => o,
        Err(e) if std::env::var_os("MT_BIN").is_none() && e.kind() == std::io::ErrorKind::NotFound => {
            eprintln!("tabs_bitcoin_cli: SKIP: MT_BIN unset and `mt` not on PATH");
            return;
        }
        Err(e) => panic!("cannot run mt gui-schema: {e}"),
    };
    assert!(out.status.success(), "mt gui-schema failed");
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let mut seen = 0;
    for sub in v["subcommands"].as_array().unwrap() {
        for f in sub["flags"].as_array().unwrap() {
            if f["name"] == "--bitcoin-cli" {
                assert_eq!(
                    f["default_value"], BITCOIN_CLI_GUI_EMPTY_DEFAULT,
                    "{}: the CLI's default moved; revisit the named exception",
                    sub["name"]
                );
                seen += 1;
            }
        }
    }
    assert_eq!(seen, 4, "encode, decode, inspect, verify");
}
