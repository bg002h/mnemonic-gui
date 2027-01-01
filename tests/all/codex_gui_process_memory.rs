//! codex-gui-output-private, Astra's platform.rs hunk: the GUI turns crash
//! dumps off at start (RLIMIT_CORE 0; PR_SET_DUMPABLE 0 on Linux). The test
//! runs the call in a child copy of this test binary, because
//! PR_SET_DUMPABLE 0 would also change /proc access for the rest of the run.

#[cfg(target_os = "linux")]
#[test]
fn codex_gui_output_private_protect_process_memory_turns_dumps_off() {
    if std::env::var_os("CODEX_GUI_PM_CHILD").is_some() {
        mnemonic_gui::platform::protect_process_memory().expect("protect_process_memory");
        let mut lim = libc::rlimit { rlim_cur: 1, rlim_max: 1 };
        // SAFETY: lim is a valid out pointer.
        assert_eq!(unsafe { libc::getrlimit(libc::RLIMIT_CORE, &mut lim) }, 0);
        assert_eq!((lim.rlim_cur, lim.rlim_max), (0, 0), "RLIMIT_CORE");
        // SAFETY: PR_GET_DUMPABLE takes no pointers.
        assert_eq!(unsafe { libc::prctl(libc::PR_GET_DUMPABLE, 0, 0, 0, 0) }, 0, "dumpable");
        return;
    }
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "codex_gui_process_memory::codex_gui_output_private_protect_process_memory_turns_dumps_off", "--nocapture"])
        .env("CODEX_GUI_PM_CHILD", "1")
        .output()
        .expect("spawn child");
    assert!(
        out.status.success(),
        "child failed: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}
