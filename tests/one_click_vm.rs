//! The one-click wallet on a real Linux system
//! (design/SPEC_gui_one_click_wallet.md §10): run by hand in a virtual
//! machine, as an ordinary user with a systemd session, one test at a time:
//!
//! `<test binary> --ignored --exact --nocapture --test-threads=1 <name>`
//!
//! `VM_ENCRYPTED`, `VM_NOSWAP`, `VM_PLAIN` and `VM_DISK` are folders that the
//! user can write. `vm_run` and `vm_swap_scan` read `$VM_ENCRYPTED/seed.txt`,
//! put there with `install -m 600`. No seed word stands in this file, so that
//! the program's own memory holds none but what the run puts there.

#![cfg(target_os = "linux")]

use std::io::{BufRead, BufReader, Read};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use mnemonic_gui::no_swap::{guarded, start_without_swap};
use mnemonic_gui::one_click::{read_seed, run, Job, Outcome};
use mnemonic_gui::seed_place::{look, SeedPlace, SeedStatus};

const FILLER: &[u8] = b"one-click-filler-";

/// Fills memory, a marker at the start of every page, until 200 MB of swap are
/// used; then holds it until it is killed.
const FILL: &str = r#"
import mmap, sys, time
def used_kb():
    return sum(int(line.split()[3]) for line in open("/proc/swaps").readlines()[1:])
held = []
while used_kb() < 200 * 1024:
    chunk = mmap.mmap(-1, 16 << 20)
    for at in range(0, len(chunk), mmap.PAGESIZE):
        chunk[at:at + 17] = b"one-click-filler-"
    held.append(chunk)
print("full", flush=True)
time.sleep(3600)
"#;

fn var(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("set {name}"))
}

#[test]
#[ignore = "by hand, in a virtual machine"]
fn vm_places() {
    for (name, want) in [
        ("VM_ENCRYPTED", SeedPlace::EncryptedRam),
        ("VM_NOSWAP", SeedPlace::NoSwapRam),
        ("VM_PLAIN", SeedPlace::PlainRam),
        ("VM_DISK", SeedPlace::Elsewhere),
    ] {
        let probe = PathBuf::from(var(name)).join("one-click-probe");
        std::fs::write(&probe, "probe\n").unwrap();
        std::fs::set_permissions(&probe, std::fs::Permissions::from_mode(0o600)).unwrap();
        let found = look(&probe);
        std::fs::remove_file(&probe).unwrap();
        assert_eq!(found, SeedStatus::Ready(want), "{name}");
    }
}

#[test]
#[ignore = "by hand, in a virtual machine"]
fn vm_no_swap() {
    // Starts this test binary again, in the new scope.
    start_without_swap();
    assert!(guarded());
}

fn seed_file() -> PathBuf {
    Path::new(&var("VM_ENCRYPTED")).join("seed.txt")
}

/// One whole run into `folder`, with the real tool.
fn whole_run(folder: &Path) -> Outcome {
    let seed_file = seed_file();
    let job = Job {
        shown: look(&seed_file),
        seed_file,
        folder: folder.to_path_buf(),
    };
    let out = run(&job, Ok(PathBuf::from(var("MNEMONIC_BIN"))));
    assert_eq!(out.error, None);
    assert!(out.cards.is_some() && out.files.is_some());
    out
}

#[test]
#[ignore = "by hand, in a virtual machine"]
fn vm_run() {
    let folder = tempfile::tempdir().unwrap();
    let out = whole_run(folder.path());
    println!("first address {}", out.first_address.unwrap());
}

/// How often each needle stands on the device, read past the page cache.
fn count(device: &str, needles: &[Vec<u8>]) -> Vec<usize> {
    const CHUNK: usize = 1 << 20;
    let mut device = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECT)
        .open(device)
        .expect("VM_SWAP_DEVICE must be readable");
    let longest = needles.iter().map(Vec::len).max().unwrap();
    let mut room = vec![0u8; CHUNK + 4096];
    let start = room.as_ptr().align_offset(4096);
    let chunk = &mut room[start..start + CHUNK];
    let mut counts = vec![0; needles.len()];
    let mut text: Vec<u8> = Vec::new();
    let first: Vec<u8> = needles.iter().map(|n| n[0]).collect();
    loop {
        let read = device.read(chunk).unwrap();
        if read == 0 {
            return counts;
        }
        // Keep the tail, for a needle over two chunks.
        let kept = text.len().min(longest - 1);
        text.drain(..text.len() - kept);
        text.extend_from_slice(&chunk[..read]);
        for at in 0..text.len() {
            if !first.contains(&text[at]) {
                continue;
            }
            for (i, needle) in needles.iter().enumerate() {
                // Not one that the last round counted.
                if at + needle.len() > kept && text[at..].starts_with(needle) {
                    counts[i] += 1;
                }
            }
        }
    }
}

#[test]
#[ignore = "by hand, in a virtual machine"]
fn vm_swap_scan() {
    let device = var("VM_SWAP_DEVICE");
    let guard = match var("VM_GUARD").as_str() {
        "1" => true,
        "0" => false,
        other => panic!("VM_GUARD is 0 or 1, not {other}"),
    };
    if guard {
        start_without_swap();
    }
    assert_eq!(guarded(), guard, "the control group");

    let (seed, _) = read_seed(&seed_file()).unwrap_or_else(|e| panic!("{e}"));
    let folder = tempfile::tempdir().unwrap();
    let out = whole_run(folder.path());

    let mut filler = Command::new("systemd-run")
        .args(["--user", "--scope", "--quiet", "python3", "-c", FILL])
        .stdout(Stdio::piped())
        .spawn()
        .expect("systemd-run");
    let mut line = String::new();
    BufReader::new(filler.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    assert_eq!(line, "full\n", "the filler did not fill swap");

    // The needles are made only now, when swap is full.
    let words = std::fs::read_to_string(seed_file()).unwrap();
    let words: Vec<&str> = words.split_ascii_whitespace().collect();
    let mut needles: Vec<Vec<u8>> = vec![
        FILLER.to_vec(),
        out.cards.as_ref().unwrap().ms1.as_bytes().to_vec(),
    ];
    needles.extend(words.windows(3).map(|three| three.join(" ").into_bytes()));
    needles[2..].sort();
    needles.dedup();
    let counts = count(&device, &needles);
    let _ = filler.kill();
    let _ = filler.wait();
    drop(seed);

    let (marker, ms1) = (counts[0], counts[1]);
    let three: usize = counts[2..].iter().sum();
    println!("guard {guard}: filler {marker}, three seed words {three}, ms1 {ms1}");
    assert!(marker > 0, "nothing of the filler is on the device");
    // What Linux swaps out of the unguarded program is its own choice.
    if guard {
        assert_eq!((three, ms1), (0, 0), "the seed reached the disk");
    }
}
