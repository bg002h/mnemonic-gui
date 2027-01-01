//! Journey 2026-12-23 i1 and i12: Run, Copy and the preview sit in a bar that
//! never leaves the window; the result takes the free height below the form,
//! starts at its top after each run, and its divider can be dragged.

use std::path::PathBuf;

use egui_kittest::kittest::{By, Queryable};
use egui_kittest::Harness;
use mnemonic_gui::app::{AppState, CliTab};
use mnemonic_gui::app_window::MnemonicGuiApp;
use mnemonic_gui::path_detect::Detected;
use mnemonic_gui::persistence::PersistedState;
use mnemonic_gui::runner::RunResult;
use mnemonic_gui::schema::{self, FlagKind, FlagValue, FormState, Schema};

/// The accessible name of the strip between the form and the result.
const RESULT_DIVIDER: &str = "Drag to resize the result";
/// The first control of the result area, just below that strip.
const RESULT_TOP: &str = "show command-line";

fn found() -> AppState {
    let f = |p: &str| Detected::Found(PathBuf::from(p));
    AppState {
        mnemonic_detect: f("/pinned/mnemonic"),
        md_detect: f("/pinned/md"),
        ms_detect: f("/pinned/ms"),
        mk_detect: f("/pinned/mk"),
        mr_detect: f("/pinned/mr"),
        mt_detect: f("/pinned/mt"),
        me_detect: f("/pinned/me"),
        active_tab: CliTab::Mnemonic,
    }
}

fn schemas() -> [(CliTab, &'static Schema); 7] {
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

fn result(out: String) -> RunResult {
    RunResult {
        argv: vec!["md".into(), "inspect".into()],
        mask: vec![false; 2],
        exit_code: Some(0),
        signal: None,
        exit_scheme: mnemonic_gui::exit_badge::CodeScheme::Bits,
        stdout: out.into_bytes(),
        stderr: Vec::new(),
        notes: Vec::new(),
    }
}

fn long_result() -> RunResult {
    result((0..200).map(|i| format!("line {i} of the result\n")).collect())
}

/// `text` is the size of the letters beside the program's usual size, as a
/// desktop's text setting makes them; a zoom is the same as a smaller window.
fn window(app: MnemonicGuiApp, size: [f32; 2], text: f32) -> Harness<'static, MnemonicGuiApp> {
    let mut h = Harness::builder()
        .with_size(egui::Vec2::from(size))
        .with_max_steps(64)
        .build_state(
            move |ctx, app: &mut MnemonicGuiApp| {
                ctx.style_mut(|s| {
                    let base = egui::Style::default().text_styles;
                    for (k, f) in &mut s.text_styles {
                        f.size = base[k].size * text;
                    }
                });
                app.ui(ctx)
            },
            app,
        );
    h.run();
    h
}

fn at(tab: CliTab, sub: &str, form: Option<FormState>, run: Option<RunResult>) -> MnemonicGuiApp {
    let st = PersistedState { show_cmdline: true, show_stdout: true, show_stderr: true, ..Default::default() };
    let mut app = MnemonicGuiApp::new_headless(found(), Some(st), None);
    app.app_state.active_tab = tab;
    app.active_subcommand.insert(tab, sub.to_string());
    if let Some(f) = form {
        app.form_state.insert(format!("{}:{sub}", tab.bin_name()), f);
    }
    if let Some(r) = run {
        app.set_last_run(r);
    }
    app
}

fn rect(h: &Harness<'_, MnemonicGuiApp>, label: &str) -> egui::Rect {
    let r = h.get_by_label(label).raw_bounds().unwrap_or_else(|| panic!("{label} has no place"));
    egui::Rect::from_min_max(
        egui::pos2(r.x0 as f32, r.y0 as f32),
        egui::pos2(r.x1 as f32, r.y1 as f32),
    )
}

/// The sizes the brief names, then the same with a zoom of 150 % and with
/// letters half as large again.
const SIZES: &[([f32; 2], f32)] = &[
    ([920.0, 720.0], 1.0),
    ([640.0, 480.0], 1.0),
    ([920.0 / 1.5, 720.0 / 1.5], 1.0),
    ([640.0 / 1.5, 480.0 / 1.5], 1.0),
    ([920.0, 720.0], 1.5),
    ([640.0, 480.0], 1.5),
];

fn buttons_in_the_window(h: &Harness<'_, MnemonicGuiApp>, size: [f32; 2]) -> Result<(), String> {
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size.into()).expand(0.5);
    // Nothing of the bar may be under the result area.
    let result = rect(h, RESULT_TOP);
    for b in ["Run", "Clear form", "Copy command (POSIX)", "Copy command (Windows)"] {
        let r = rect(h, b);
        if !screen.contains_rect(r) || r.max.y > result.min.y + 0.5 {
            return Err(format!("{b} is at {r:?}, the result starts at {}", result.min.y));
        }
    }
    let p = h
        .query_all(By::new().label_contains("Preview:"))
        .next()
        .and_then(|n| n.raw_bounds())
        .ok_or("no preview")?;
    if p.y0 as f32 + 8.0 > result.min.y || p.y0 < 0.0 {
        return Err(format!("the preview starts at {}", p.y0));
    }
    Ok(())
}

#[test]
fn i1_run_lies_in_the_window_for_every_form_at_every_size() {
    let mut walked = 0;
    let mut bad = Vec::new();
    for (tab, sch) in schemas() {
        for s in sch.subcommands {
            for &(size, text) in SIZES {
                for run in [None, Some(long_result())] {
                    let after = run.is_some();
                    let h = window(at(tab, s.name, None, run), size, text);
                    walked += 1;
                    if let Err(e) = buttons_in_the_window(&h, size) {
                        bad.push(format!("{} {} {size:?} x{text}, after a run: {after}: {e}", sch.cli_name, s.name));
                    }
                }
            }
        }
    }
    assert!(walked > 700, "walked {walked}");
    assert!(bad.is_empty(), "{} of {walked}:\n{}", bad.len(), bad.join("\n"));
}

/// A long preview or a long message is limited in height and scrolls.
#[test]
fn i1_a_long_preview_scrolls_in_the_bar() {
    for &(size, text) in SIZES {
        // Every text field of the form filled: a preview of many lines.
        let s = schema::md::SCHEMA.subcommands.iter().find(|s| s.name == "address").unwrap();
        let long = "wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*,@2/<0;1>/*))".repeat(30);
        let mut form = FormState::default();
        for f in s.flags {
            if matches!(f.kind, FlagKind::Text) {
                form.values.push((f.name.into(), FlagValue::Text(long.clone())));
            }
        }
        let h = window(at(CliTab::Md, "address", Some(form), None), size, text);
        buttons_in_the_window(&h, size).unwrap_or_else(|e| panic!("{size:?} x{text}: {e}"));
    }
}

/// The bar takes its new height at once when the preview grows; it does not
/// creep there over many frames.
#[test]
fn i1_the_bar_settles_at_once() {
    for (tab, sub, flag) in [
        (CliTab::Md, "address", "--template"),
        (CliTab::Mnemonic, "restore", "--descriptor"),
        (CliTab::Mnemonic, "verify-bundle", "--descriptor"),
    ] {
        for (run, size) in
            [(None, [920.0, 720.0]), (Some(long_result()), [920.0, 720.0]), (None, [640.0, 480.0])]
        {
            let mut h = window(at(tab, sub, None, run), size, 1.0);
            let long = "wsh(sortedmulti(2,@0/<0;1>/*,@1/<0;1>/*,@2/<0;1>/*))".repeat(20);
            let key = format!("{}:{sub}", tab.bin_name());
            let form = h.state_mut().form_state.get_mut(&key).unwrap();
            form.values.retain(|(k, _)| k != flag);
            form.values.push((flag.into(), FlagValue::Text(long)));
            h.run_steps(5);
            let now = rect(&h, "Run");
            h.run_steps(60);
            assert_eq!(now, rect(&h, "Run"), "{sub} {size:?}: still moving after 5 frames");
        }
    }
}

/// On a short form the result has everything below the bar; on a long form
/// it still has a useful part of the window.
#[test]
fn i12_the_result_takes_the_free_height() {
    for (tab, sub) in [(CliTab::Md, "bytecode"), (CliTab::Mnemonic, "export-wallet")] {
        let size = [920.0, 720.0];
        let h = window(at(tab, sub, None, Some(long_result())), size, 1.0);
        let top = rect(&h, RESULT_TOP).min.y;
        assert!(720.0 - top >= 0.33 * 720.0, "{sub}: the result has {} points", 720.0 - top);
        if sub == "bytecode" {
            let bar_end = h
                .query_all(By::new().label_contains("Preview:"))
                .next()
                .and_then(|n| n.raw_bounds())
                .unwrap()
                .y1 as f32;
            assert!(top - bar_end < 40.0, "a gap of {} points above the result", top - bar_end);
        }
    }
}

fn visible(h: &Harness<'_, MnemonicGuiApp>, line: &str) -> bool {
    let top = rect(h, RESULT_TOP).max.y;
    h.query_all(By::new().label_contains(line))
        .filter_map(|n| n.raw_bounds())
        .any(|r| r.y0 as f32 >= top && (r.y0 as f32) < 720.0)
}

#[test]
fn i12_a_new_result_starts_at_its_top() {
    let mut h = window(at(CliTab::Md, "bytecode", None, Some(long_result())), [920.0, 720.0], 1.0);
    assert!(visible(&h, "stdout:"));
    // Scroll the result down.
    let r = rect(&h, RESULT_TOP);
    h.input_mut().events.push(egui::Event::PointerMoved(egui::pos2(200.0, r.max.y + 120.0)));
    h.run();
    h.input_mut().events.push(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -2000.0),
        modifiers: egui::Modifiers::NONE,
    });
    h.run_steps(20);
    assert!(!visible(&h, "stdout:"), "the wheel moved the result");
    h.state_mut().set_last_run(long_result());
    h.run();
    assert!(visible(&h, "stdout:"), "the next result is at its top");
}

#[test]
fn i12_the_divider_can_be_dragged() {
    let size = [920.0, 720.0];
    let mut h = window(at(CliTab::Mnemonic, "export-wallet", None, Some(long_result())), size, 1.0);
    let before = rect(&h, RESULT_DIVIDER);
    let drag = |h: &mut Harness<'_, MnemonicGuiApp>, to: f32| {
        let from = rect(h, RESULT_DIVIDER).center();
        let button = |pressed, pos| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        h.input_mut().events.push(egui::Event::PointerMoved(from));
        h.step();
        h.input_mut().events.push(button(true, from));
        h.step();
        let end = egui::pos2(from.x, to);
        h.input_mut().events.push(egui::Event::PointerMoved(end));
        h.step();
        h.input_mut().events.push(button(false, end));
        h.run();
    };
    drag(&mut h, before.center().y - 60.0);
    let up = rect(&h, RESULT_DIVIDER);
    assert!((before.min.y - up.min.y - 60.0).abs() < 4.0, "{before:?} -> {up:?}");
    // It stays there for the next result, and never covers the bar.
    h.state_mut().set_last_run(long_result());
    h.run();
    assert!((rect(&h, RESULT_DIVIDER).min.y - up.min.y).abs() < 1.0);
    drag(&mut h, 0.0);
    buttons_in_the_window(&h, size).unwrap();
    drag(&mut h, 719.0);
    buttons_in_the_window(&h, size).unwrap();
    assert!(rect(&h, RESULT_DIVIDER).max.y < 720.0, "the divider can be caught again");
}

/// m14: the wheel moves the form wherever the pointer is over it.
#[test]
fn m14_the_wheel_works_over_the_whole_form() {
    let mut h = window(at(CliTab::Mnemonic, "restore", None, None), [920.0, 480.0], 1.0);
    let y = |h: &Harness<'_, MnemonicGuiApp>| rect(h, "--from").min.y;
    let before = y(&h);
    // Far right, where no field is.
    h.input_mut().events.push(egui::Event::PointerMoved(egui::pos2(890.0, before + 40.0)));
    h.run();
    h.input_mut().events.push(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -120.0),
        modifiers: egui::Modifiers::NONE,
    });
    h.run_steps(20);
    assert!(y(&h) < before - 60.0, "{before} -> {}", y(&h));
}

/// m11: a public result can be copied as well, without the seed warning.
#[test]
fn m11_a_public_result_has_a_copy_button() {
    let mut h = window(at(CliTab::Md, "bytecode", None, Some(result("abcd\n".into()))), [920.0, 720.0], 1.0);
    h.get_by_label("Copy stdout").click();
    h.step();
    let copied: Vec<_> = h
        .output()
        .platform_output
        .commands
        .iter()
        .filter_map(|c| match c {
            egui::OutputCommand::CopyText(t) => Some(t.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(copied, ["abcd"], "i4: without the final line break");
    h.run();
    assert!(h.query_by_label("Copy anyway").is_none());
}
