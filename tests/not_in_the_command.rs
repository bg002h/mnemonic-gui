//! A greyed or hidden field keeps its value and the command goes without it.
//! The form says so by name (brief of 2026-12-25: every value filled in is in
//! the command or refused in words).
#![cfg(target_os = "linux")]

mod hunt_common;

use egui_kittest::kittest::Queryable;
use hunt_common::{a_value, off, pick, schemas, text, window, with_form};
use mnemonic_gui::form::conditional::not_in_command;
use mnemonic_gui::form::invocation::{is_at_default, is_gui_managed_flag};
use mnemonic_gui::form::secret_widget::SecretLineEdit;
use mnemonic_gui::schema::{FlagKind, FlagValue, FormState};
use mnemonic_gui::secrets::flag_is_secret;

const SIZE: [f32; 2] = [1600.0, 3000.0];

#[test]
fn a_greyed_field_with_a_value_is_named() {
    let line = "Note: Filled in but not in the command: --scheme, --multisig-path-family. \
                Another field switches them off.";
    let form = |more: &[(&str, FlagValue)]| {
        let mut v = vec![("--network", pick("signet")), ("--descriptor", text("wpkh(@0/<0;1>/*)"))];
        v.extend(more.iter().cloned());
        with_form("mnemonic:bundle", FormState::from_pairs(v))
    };
    let h = window(
        "bundle",
        form(&[("--scheme", pick("bip84")), ("--multisig-path-family", pick("bip48"))]),
        SIZE,
    );
    assert!(h.query_by_label(line).is_some());
    let h = window("bundle", form(&[]), SIZE);
    assert!(h.query_by_label_contains("not in the command").is_none(), "nothing is left out");
}

/// Every field of every form, with every other field that can switch it off.
#[test]
fn every_field_that_is_switched_off_is_named() {
    let mut named = 0;
    for (_, sch) in schemas() {
        for sub in sch.subcommands {
            for flag in sub.flags {
                if is_gui_managed_flag(flag.name)
                    || (flag.name == "--slot" && sub.allows_slots)
                    || (flag_is_secret(flag) && matches!(flag.kind, FlagKind::Boolean))
                {
                    continue;
                }
                let Some((value, _)) = a_value(flag) else { continue };
                for by in sub.flags.iter().filter(|b| b.name != flag.name) {
                    let Some((other, _)) = a_value(by) else { continue };
                    let mut st = FormState::default();
                    for (f, v) in [(flag, value.clone()), (by, other)] {
                        if flag_is_secret(f) && matches!(f.kind, FlagKind::Text) {
                            st.secret_widgets.insert(f.name.into(), vec![SecretLineEdit::from_text("zz9")]);
                        } else {
                            st.values.push((f.name.into(), v));
                        }
                    }
                    let said = not_in_command(sub, &st).unwrap_or_default();
                    let is_named = said.split([' ', ',', '.']).any(|w| w == flag.name);
                    let want = off(sub, &st, flag.name) && !is_at_default(flag, &value);
                    assert_eq!(is_named, want, "{} {} {} beside {}: {said:?}", sch.cli_name, sub.name, flag.name, by.name);
                    named += usize::from(want);
                }
            }
        }
    }
    assert!(named > 100, "named {named}");
}
