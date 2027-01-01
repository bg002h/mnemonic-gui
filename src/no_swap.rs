//! The program without swap: a seed in its memory, or in a child's, does not
//! reach the disk (design/SPEC_gui_one_click_wallet.md §7). egui-free.

use std::path::Path;

/// Set for the program that was started again, so that it tries only once.
#[cfg(target_os = "linux")]
const TRIED: &str = "MNEMONIC_GUI_SWAP_TRIED";

/// Whether this program's control group, or one above it, allows no swap.
#[cfg(target_os = "linux")]
pub fn guarded() -> bool {
    std::fs::read_to_string("/proc/self/cgroup")
        .is_ok_and(|c| guarded_in(&c, Path::new("/sys/fs/cgroup")))
}

#[cfg(not(target_os = "linux"))]
pub fn guarded() -> bool {
    false
}

/// [`guarded`] on the text of `/proc/self/cgroup` and a tree at `root`.
pub fn guarded_in(cgroup: &str, root: &Path) -> bool {
    let Some(path) = cgroup.lines().find_map(|l| l.strip_prefix("0::")) else {
        return false;
    };
    let Some(path) = path.strip_prefix('/') else {
        return false;
    };
    if path.contains("..") {
        return false;
    }
    root.join(path)
        .ancestors()
        .take_while(|dir| *dir != root)
        .any(|dir| {
            std::fs::read_to_string(dir.join("memory.swap.max")).is_ok_and(|t| t.trim() == "0")
        })
}

/// Whether `/proc/swaps` lists a device after its heading.
pub fn swap_is_on(swaps: &str) -> bool {
    swaps.lines().skip(1).any(|l| !l.trim().is_empty())
}

/// Whether the text of `cgroup.controllers` names the memory controller,
/// without which no group can forbid swap.
pub fn can_forbid_swap(controllers: &str) -> bool {
    controllers.split_whitespace().any(|w| w == "memory")
}

/// Whether the link `/proc/self/ns/pid` names the first process-number space,
/// which has a fixed number. In a container, ours names another process outside.
pub fn first_pid_space(link: &str) -> bool {
    link == "pid:[4026531836]"
}

/// Whether this program is in `scope` and the group has no `memory.swap.max`:
/// then waiting longer gives none.
#[cfg(target_os = "linux")]
fn in_scope_without_swap_file(scope: &str) -> bool {
    let Ok(cgroup) = std::fs::read_to_string("/proc/self/cgroup") else {
        return false;
    };
    cgroup
        .lines()
        .find_map(|l| l.strip_prefix("0::/"))
        .filter(|path| path.rsplit('/').next() == Some(scope))
        .is_some_and(|path| {
            !Path::new("/sys/fs/cgroup")
                .join(path)
                .join("memory.swap.max")
                .exists()
        })
}

/// Ask systemd to move this program into a scope of its own without swap,
/// then start it again there. Call before any thread, window or saved form.
/// A failure changes nothing and says nothing.
#[cfg(target_os = "linux")]
pub fn start_without_swap() {
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    if guarded() || std::env::var_os(TRIED).is_some() {
        return;
    }
    // Where it cannot work, no start waits for nothing.
    let controllers = std::fs::read_to_string("/sys/fs/cgroup/cgroup.controllers");
    let link = std::fs::read_link("/proc/self/ns/pid");
    if !controllers.is_ok_and(|c| can_forbid_swap(&c))
        || !link.is_ok_and(|l| l.to_str().is_some_and(first_pid_space))
    {
        return;
    }
    let pid = std::process::id().to_string();
    let scope = format!("mnemonic-gui-{pid}.scope");
    let Ok(mut busctl) = Command::new("busctl")
        .args(["--user", "--timeout=2", "call", "org.freedesktop.systemd1"])
        .args(["/org/freedesktop/systemd1", "org.freedesktop.systemd1.Manager"])
        .args(["StartTransientUnit", "ssa(sv)a(sa(sv))", &scope, "fail"])
        .args(["2", "PIDs", "au", "1", &pid, "MemorySwapMax", "t", "0", "0"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return;
    };
    let until = Instant::now() + Duration::from_secs(3);
    let status = loop {
        match busctl.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < until => std::thread::sleep(Duration::from_millis(5)),
            _ => {
                let _ = busctl.kill();
                let _ = busctl.wait();
                return;
            }
        }
    };
    if !status.success() {
        return;
    }
    let until = Instant::now() + Duration::from_secs(2);
    while !guarded() {
        if Instant::now() >= until || in_scope_without_swap_file(&scope) {
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    // Start again, so that no memory from before the move is used.
    let Ok(program) = std::env::current_exe() else {
        return;
    };
    // Only a failed exec returns here.
    let _ = restart_command(&program, std::env::args_os()).exec();
    // It had set SIGPIPE to the default, which would end us on a closed pipe.
    unsafe { libc::signal(libc::SIGPIPE, libc::SIG_IGN) };
}

#[cfg(target_os = "linux")]
fn restart_command(
    program: &Path,
    mut args: impl Iterator<Item = std::ffi::OsString>,
) -> std::process::Command {
    use std::os::unix::process::CommandExt;
    let mut again = std::process::Command::new(program);
    if let Some(name) = args.next() {
        again.arg0(name);
    }
    again.args(args).env(TRIED, "1");
    again
}

#[cfg(not(target_os = "linux"))]
pub fn start_without_swap() {}

/// Whether the window should say that swap was not switched off for it.
#[cfg(target_os = "linux")]
pub fn needs_notice() -> bool {
    !guarded() && std::fs::read_to_string("/proc/swaps").map_or(true, |s| swap_is_on(&s))
}

#[cfg(not(target_os = "linux"))]
pub fn needs_notice() -> bool {
    false
}

#[cfg(target_os = "linux")]
#[test]
fn task_switch_survives_the_no_swap_restart() {
    let args = ["other-name", "--tasks", "--debug"].map(std::ffi::OsString::from);
    let cmd = restart_command(Path::new("/test/gui"), args.into_iter());
    assert_eq!(cmd.get_program(), "/test/gui");
    assert!(cmd.get_args().eq(["--tasks", "--debug"]));
    assert!(cmd
        .get_envs()
        .any(|(key, value)| key == TRIED && value == Some("1".as_ref())));
}
