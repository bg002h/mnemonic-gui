//! The headless task window with the released programs, for public examples.
use egui_kittest::{
    kittest::{by, Queryable},
    Harness,
};
use mnemonic_gui::{
    app::{AppState, CliTab},
    app_window::MnemonicGuiApp,
    path_detect::Detected,
};
use std::time::{Duration, Instant};

pub type Window = Harness<'static, MnemonicGuiApp>;

fn found(name: &str) -> Detected {
    Detected::Found(
        std::env::var_os(name)
            .unwrap_or_else(|| panic!("{name} is not set"))
            .into(),
    )
}
pub fn open(task: &str, question: &str, node: Option<std::path::PathBuf>) -> Window {
    let state = AppState {
        active_tab: CliTab::Mnemonic,
        me_detect: found("ME_BIN"),
        mt_detect: found("MT_BIN"),
        mnemonic_detect: Detected::NotFound,
        md_detect: Detected::NotFound,
        mk_detect: Detected::NotFound,
        ms_detect: Detected::NotFound,
        mr_detect: std::env::var_os("MR_BIN")
            .map_or(Detected::NotFound, |path| Detected::Found(path.into())),
    };
    let mut app = MnemonicGuiApp::new_headless_tasks(state, None, None);
    if let Some(path) = node {
        app.set_node_program_for_test(path)
    }
    let mut h = Harness::builder()
        .with_size(egui::vec2(1620., 2800.))
        .with_max_steps(96)
        .build_state(|ctx, app: &mut MnemonicGuiApp| app.ui(ctx), app);
    h.run();
    click(&mut h, task);
    if !words(&h).contains(question) {
        panic!("missing question: {question}");
    }
    if h.query_all_by_label(question).any(|n| n.is_clickable()) {
        click(&mut h, question);
    }
    h
}
pub fn words(h: &Window) -> String {
    h.query_all(by())
        .flat_map(|n| [n.label(), n.value()])
        .flatten()
        .collect::<Vec<_>>()
        .join(" ")
}
#[track_caller]
pub fn require(h: &Window, what: &str) {
    let all = words(h);
    assert!(
        all.contains(what),
        "missing visible text: {what}\nshown: {all}"
    );
}
#[track_caller]
pub fn absent(h: &Window, what: &str) {
    assert!(!words(h).contains(what), "unexpected text: {what}");
}
#[track_caller]
pub fn click(h: &mut Window, label: &str) {
    h.query_all_by_label(label)
        .find(|n| n.is_clickable() && !n.is_disabled())
        .unwrap_or_else(|| panic!("missing enabled action: {label}\nshown: {}", words(h)))
        .click();
    h.run();
}
/// Click the n-th control of that name, for a question asked more than once.
#[track_caller]
#[allow(dead_code)]
pub fn nth(h: &mut Window, label: &str, n: usize) {
    h.query_all_by_label(label)
        .filter(|x| x.is_clickable() && !x.is_disabled())
        .nth(n)
        .unwrap_or_else(|| panic!("missing action {n}: {label}"))
        .click();
    h.run();
}
#[track_caller]
pub fn fill(h: &mut Window, label: &str, value: &str) {
    use egui::accesskit::Role;
    h.query_all_by_label(label)
        .find(|n| {
            matches!(
                n.role(),
                Role::TextInput | Role::MultilineTextInput | Role::PasswordInput
            ) && !n.is_disabled()
        })
        .unwrap_or_else(|| panic!("missing editable field: {label}"))
        .focus();
    h.run();
    h.input_mut().events.push(egui::Event::Key {
        key: egui::Key::A,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    });
    h.input_mut().events.push(egui::Event::Paste(value.into()));
    h.run();
}
/// Press Run on the review page and wait until the result or a refusal stands.
#[track_caller]
pub fn run(h: &mut Window, what: &str) {
    click(h, &format!("Run {what}"));
    let until = Instant::now() + Duration::from_secs(20);
    while words(h).contains(&format!("Running {what}.")) {
        assert!(Instant::now() < until, "{what} never ended");
        std::thread::sleep(Duration::from_millis(10));
        h.step();
    }
    h.run();
}
