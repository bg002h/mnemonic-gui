//! A program that was handed secrets does not live on without the window
//! (`prerelease-gui-b-r6-child-outlives-window`).
#![cfg(target_os = "linux")]

use std::time::{Duration, Instant};

use mnemonic_gui::form::channels::{materialize, Assembled, Planned};

const ROLE: &str = "CHILD_DIES_ROLE";
const PIDFILE: &str = "CHILD_DIES_PIDFILE";

/// The GUI's part: run a program that writes its pid and then waits.
fn be_the_window(role: &str) {
    let file = std::env::var(PIDFILE).unwrap();
    let argv: Vec<String> = ["sh", "-c", &format!("echo $$ > '{file}'; exec sleep 30")]
        .iter()
        .map(|s| s.to_string())
        .collect();
    if role == "run" {
        let _ = mnemonic_gui::runner::run(argv);
    } else {
        let assembled = Assembled {
            mask: vec![false; argv.len()],
            argv,
            sub_tokens: 1,
            eoo_at: None,
            sites: Vec::new(),
            stdin_text: None,
        };
        let planned = Planned { bindings: Vec::new(), provenance: Vec::new(), resolved: Vec::new() };
        let _ = mnemonic_gui::runner::run_plan(&materialize(&assembled, &planned));
    }
}

fn alive(pid: u32) -> bool {
    // A zombie is dead: whoever adopted it has not asked yet.
    std::fs::read_to_string(format!("/proc/{pid}/stat"))
        .is_ok_and(|s| !s.rsplit(')').next().unwrap_or("").trim_start().starts_with('Z'))
}

fn wait_for<T>(mut f: impl FnMut() -> Option<T>) -> Option<T> {
    let end = Instant::now() + Duration::from_secs(10);
    while Instant::now() < end {
        if let Some(v) = f() {
            return Some(v);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    None
}

#[test]
fn a_program_that_runs_dies_with_the_window() {
    if let Ok(role) = std::env::var(ROLE) {
        return be_the_window(&role);
    }
    let d = tempfile::tempdir().unwrap();
    for role in ["run", "planned"] {
        let file = d.path().join(role);
        let mut window = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "a_program_that_runs_dies_with_the_window"])
            .env(ROLE, role)
            .env(PIDFILE, &file)
            .spawn()
            .unwrap();
        let pid = wait_for(|| std::fs::read_to_string(&file).ok()?.trim().parse::<u32>().ok())
            .expect("the program started");
        assert!(alive(pid));
        window.kill().unwrap();
        window.wait().unwrap();
        let gone = wait_for(|| (!alive(pid)).then_some(()));
        if gone.is_none() {
            let _ = std::process::Command::new("kill").arg(pid.to_string()).status();
        }
        assert!(gone.is_some(), "{role}: the program outlives the window");
    }
}
