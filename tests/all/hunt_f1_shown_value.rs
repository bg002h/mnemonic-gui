//! Promise hunt 2026-12-24, F1: a field that is not greyed is sent with the
//! value it shows.

use crate::hunt_common;

use std::process::Command;

use hunt_common::{a_value, mnemonic_bin, off, pick, says, schemas, slots, sub_of, text, A};
use mnemonic_gui::form::invocation::{assemble_argv, is_gui_managed_flag};
use mnemonic_gui::form::secret_widget::SecretLineEdit;
use mnemonic_gui::form::slot_editor::SlotSubkey;
use mnemonic_gui::schema::{self, FlagKind, FlagValue, FormState};
use mnemonic_gui::secrets::flag_is_secret;

/// Every field of every form, whatever descriptor or scheme stands beside it.
#[test]
fn hunt_f1_every_shown_value_is_sent_as_shown() {
    let beside: &[&[(&str, FlagValue)]] = &[
        &[],
        &[("--descriptor", text("wpkh(@0/<0;1>/*)"))],
        &[("--descriptor", text("wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*))"))],
        &[("--descriptor", text("wsh(pk(@0/<0;1>/*))"))],
        &[("--descriptor-file", FlagValue::Path("/x/d".into()))],
        &[("--scheme", pick("bip84"))],
        &[("--scheme", pick("wsh-sortedmulti"))],
    ];
    let mut checked = 0;
    let mut bad = Vec::new();
    for (_, sch) in schemas() {
        for sub in sch.subcommands {
            for near in beside {
                if !near.iter().all(|(k, _)| sub.flags.iter().any(|f| f.name == *k)) {
                    continue;
                }
                for flag in sub.flags {
                    if is_gui_managed_flag(flag.name)
                        || (flag.name == "--slot" && sub.allows_slots)
                        || (flag_is_secret(flag) && matches!(flag.kind, FlagKind::Boolean))
                        || near.iter().any(|(k, _)| *k == flag.name)
                    {
                        continue;
                    }
                    let Some((value, token)) = a_value(flag) else { continue };
                    let mut st = FormState::from_pairs(near.iter().cloned());
                    if flag_is_secret(flag) && matches!(flag.kind, FlagKind::Text) {
                        st.secret_widgets
                            .insert(flag.name.into(), vec![SecretLineEdit::from_text("zz9")]);
                    } else {
                        st.values.push((flag.name.into(), value));
                    }
                    if off(sub, &st, flag.name) {
                        continue;
                    }
                    checked += 1;
                    let argv = assemble_argv(sch, sub, &st);
                    if !says(&argv, flag.name, token.as_deref()) {
                        bad.push(format!(
                            "{} {} {} beside {near:?}: {argv:?}",
                            sch.cli_name, sub.name, flag.name
                        ));
                    }
                }
            }
        }
    }
    assert!(checked > 1000, "checked {checked}");
    assert!(bad.is_empty(), "{} of {checked}:\n{}", bad.len(), bad.join("\n"));
}

/// Against the tool: account 5 beside a descriptor is refused by name, and no
/// cards of account 0 are made.
#[test]
fn hunt_f1_the_tool_answers_the_shown_account() {
    let st = FormState::from_pairs(vec![
        ("--network", pick("signet")),
        ("--descriptor", text("wpkh(@0/<0;1>/*)")),
        ("--account", FlagValue::Number(5)),
    ])
    .with_slots(slots(&[(0, SlotSubkey::Xpub, A)]));
    let argv = assemble_argv(&schema::mnemonic::SCHEMA, sub_of("bundle"), &st);
    let out = Command::new(mnemonic_bin()).args(&argv[1..]).output().unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success() && err.contains("--account"), "{argv:?}\n{err}");
    assert!(out.stdout.is_empty(), "cards of another account");
}
