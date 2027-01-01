//! Shared by the `hunt_*` tests (promise hunt 2026-12-24): what a form shows is
//! what its command says.
#![allow(dead_code)]

use std::path::PathBuf;

use egui_kittest::Harness;
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::form::channels::copy::{copy_commands, CopyState};
use mnemonic_gui::form::slot_editor::{SlotRow, SlotState, SlotSubkey};
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::persistence::{PersistedState, SCHEMA_VERSION};
use mnemonic_gui::schema::{
    self, FlagKind, FlagSchema, FlagValue, FormState, NumberMax, Schema, SeatValue,
    SubcommandSchema, TaggedOrIndexedValue, TimestampValue, Visibility,
};

/// Published test keys, on signet.
pub const A: &str = "tpubDFH9dgzveyD8zTbPUFuLrGmCydNvxehyNdUXKJAQN8x4aZ4j6UZqGfnqFrD4NqyaTVGKbvEW54tsvPTK2UoSbCC1PJY8iCNiwTL3RWZEheQ";
pub const B: &str = "tpubDEfobrrtptRTbKf4gysDhoabneABDTAcdj3Vbn4XwPsLE2pmqpizSPRG6zHsbAMuiSgWmWPsYCLHTKTPpyrGJ5rAoTpKoQNZcxodiPf2tSJ";
pub const ABANDON: &str = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
pub const LEGAL: &str = "legal winner thank year wave sausage worth useful legal winner thank yellow";

pub fn schemas() -> [(CliTab, &'static Schema); 7] {
    [
        (CliTab::Mnemonic, &schema::mnemonic::SCHEMA),
        (CliTab::Md, &schema::md::SCHEMA),
        (CliTab::Ms, &schema::ms::SCHEMA),
        (CliTab::Mk, &schema::mk::SCHEMA),
        (CliTab::Mr, &schema::mr::SCHEMA),
        (CliTab::Mt, &schema::mt::SCHEMA),
        (CliTab::Me, &schema::me::SCHEMA),
    ]
}

/// A form of the `mnemonic` tab.
pub fn sub_of(name: &str) -> &'static SubcommandSchema {
    schema::mnemonic::SCHEMA.subcommands.iter().find(|s| s.name == name).unwrap()
}

pub fn text(v: &str) -> FlagValue {
    FlagValue::Text(v.into())
}

pub fn pick(v: &str) -> FlagValue {
    FlagValue::Dropdown(v.into())
}

pub fn slots(rows: &[(u8, SlotSubkey, &str)]) -> SlotState {
    SlotState {
        rows: rows
            .iter()
            .map(|(index, subkey, v)| SlotRow { index: *index, subkey: *subkey, value: v.to_string() })
            .collect(),
    }
}

pub fn mnemonic_bin() -> String {
    std::env::var("MNEMONIC_BIN").unwrap_or_else(|_| "mnemonic".into())
}

pub type Window = Harness<'static, MnemonicGuiApp>;

/// The whole window on the `mnemonic` form `sub`, over what was loaded.
pub fn window(sub: &str, loaded: PersistedState, size: [f32; 2]) -> Window {
    window_with_path(sub, loaded, size, None)
}

pub fn window_with_path(
    sub: &str,
    loaded: PersistedState,
    size: [f32; 2],
    path: Option<PathBuf>,
) -> Window {
    let f = |p: &str| Detected::Found(PathBuf::from(p));
    let found = AppState {
        mnemonic_detect: f("/pinned/mnemonic"),
        md_detect: f("/pinned/md"),
        ms_detect: f("/pinned/ms"),
        mk_detect: f("/pinned/mk"),
        mr_detect: f("/pinned/mr"),
        mt_detect: f("/pinned/mt"),
        me_detect: f("/pinned/me"),
        active_tab: CliTab::Mnemonic,
    };
    let mut app = MnemonicGuiApp::new_headless(found, Some(loaded), path);
    app.active_subcommand.insert(CliTab::Mnemonic, sub.to_string());
    let mut h = Harness::builder()
        .with_size(egui::Vec2::from(size))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app);
    h.run();
    h
}

pub fn with_form(key: &str, form: FormState) -> PersistedState {
    let mut p = PersistedState {
        schema_version: SCHEMA_VERSION,
        show_stdout: true,
        show_stderr: true,
        ..Default::default()
    };
    p.form_state_per_subcommand.insert(key.into(), form);
    p
}

/// Why Run and Copy are off; empty when they are not.
pub fn blocked(sch: &'static Schema, sub: &'static SubcommandSchema, st: &FormState) -> String {
    match copy_commands(sch, sub, st, &|_| None).0 {
        CopyState::Disabled(t) => t,
        CopyState::Ready(_) => String::new(),
    }
}

/// Is the field greyed or hidden?
pub fn off(sub: &SubcommandSchema, st: &FormState, name: &str) -> bool {
    sub.conditional
        .map(|f| f(st))
        .unwrap_or_default()
        .into_iter()
        .find(|(k, _)| *k == name)
        .is_some_and(|(_, v)| matches!(v, Visibility::Hidden | Visibility::Disabled))
}

/// A value of the flag's kind that is not the tool's own default, and the
/// token that says it in the command.
pub fn a_value(flag: &FlagSchema) -> Option<(FlagValue, Option<String>)> {
    Some(match flag.kind {
        // The form asks for 8 hex characters.
        FlagKind::Text if flag.name == "--tie" => (text("5436d724"), Some("5436d724".into())),
        FlagKind::Text => (text("zz9"), Some("zz9".into())),
        FlagKind::Number { min, max } => {
            let top = if let NumberMax::Static(n) = max { n } else { 15 };
            let n = [5, min, top].into_iter().find(|n| {
                (min..=top).contains(n) && flag.default_value != Some(n.to_string().as_str())
            })?;
            (FlagValue::Number(n), Some(n.to_string()))
        }
        FlagKind::Dropdown(o) => {
            let v = o.iter().rev().find(|v| {
                !v.is_empty()
                    && !schema::dropdown_value_is_gui_only(v)
                    && flag.default_value != Some(**v)
            })?;
            (pick(v), Some(v.to_string()))
        }
        FlagKind::Boolean => (FlagValue::Boolean(true), None),
        FlagKind::Range => (FlagValue::Range(3, 9), Some("3,9".into())),
        FlagKind::Timestamp => {
            (FlagValue::Timestamp(TimestampValue::Unix(12345)), Some("12345".into()))
        }
        FlagKind::NodeValueComposite(o) => (
            FlagValue::NodeValueComposite { node: o[0].into(), value: "v1".into() },
            Some(format!("{}=v1", o[0])),
        ),
        FlagKind::TaggedOrIndexed(_) => (
            FlagValue::TaggedOrIndexed(TaggedOrIndexedValue::Indexed(3)),
            Some("@3".into()),
        ),
        FlagKind::Path { .. } => (FlagValue::Path("/x/y".into()), Some("/x/y".into())),
        FlagKind::SeatRow(k) => {
            let value = match k {
                SeatValue::None => "",
                SeatValue::Path => "/x/y",
                SeatValue::Lang(l) => l[0],
            };
            let token = if value.is_empty() { "2".into() } else { format!("2={value}") };
            (FlagValue::NodeValueComposite { node: "2".into(), value: value.into() }, Some(token))
        }
    })
}

/// Does the command hold `flag`, followed by `token` when there is one?
pub fn says(argv: &[String], flag: &str, token: Option<&str>) -> bool {
    match token {
        None => argv.iter().any(|a| a == flag),
        Some(t) => argv.windows(2).any(|w| w[0] == flag && w[1] == t),
    }
}
