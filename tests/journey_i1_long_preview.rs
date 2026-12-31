//! Journey 2026-12-23 i1: a very long command scrolls in its own space and
//! leaves the form its room above the bar with Run.

use std::path::PathBuf;

use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::persistence::PersistedState;
use mnemonic_gui::runner::RunResult;
use mnemonic_gui::schema::FormState;

#[test]
fn i1_a_long_preview_leaves_the_form_its_room() {
    const CARD: &str = "md1fgdxlpqpqpm6jzzqqvqpdqw0za5zs4gyy55aq4vsmnhy4s6wyaypu34c7raqu8np";
    let f = |p: &str| Detected::Found(PathBuf::from(p));
    let found = AppState {
        mnemonic_detect: f("/pinned/mnemonic"),
        md_detect: f("/pinned/md"),
        ms_detect: f("/pinned/ms"),
        mk_detect: f("/pinned/mk"),
        mr_detect: f("/pinned/mr"),
        mt_detect: f("/pinned/mt"),
        me_detect: f("/pinned/me"),
        active_tab: CliTab::Md,
    };
    let st = PersistedState { show_cmdline: true, show_stdout: true, show_stderr: true, ..Default::default() };
    let mut app = MnemonicGuiApp::new_headless(found, Some(st), None);
    app.app_state.active_tab = CliTab::Md;
    app.active_subcommand.insert(CliTab::Md, "decode".to_string());
    app.form_state.insert("md:decode".into(), FormState::default().with_positionals([CARD; 60]));
    app.set_last_run(RunResult {
        argv: vec!["md".into(), "inspect".into()],
        mask: vec![false; 2],
        exit_code: Some(0),
        signal: None,
        exit_scheme: mnemonic_gui::exit_badge::CodeScheme::Bits,
        stdout: (0..200).map(|i| format!("line {i} of the result\n")).collect::<String>().into_bytes(),
        stderr: Vec::new(),
        notes: Vec::new(),
    });
    let mut h = Harness::builder()
        .with_size(egui::Vec2::new(920.0, 720.0))
        .with_max_steps(64)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app);
    h.run();
    h.run();
    let run = h.get_by_label("Run").raw_bounds().expect("Run has a place");
    assert!(run.y0 > 200.0, "the command took the form's room: {run:?}");
}
