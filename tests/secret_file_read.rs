//! `design/SPEC_gui_secret_from_file.md` §7, reader tests 1-9 and 22: the
//! egui-free reader (`form::secret_file_read`), on files in a temp dir. Each
//! case targets the defence it names. No file here holds a real secret, and
//! no failure message prints file contents.

use std::io::{self, Cursor, Read};
use std::path::Path;
#[cfg(unix)]
use std::sync::mpsc::channel;
#[cfg(unix)]
use std::time::Duration;

#[cfg(any(unix, windows))]
use mnemonic_gui::form::secret_file_read::{open_regular_nofollow, read_secret_file_with};
use mnemonic_gui::form::secret_file_read::{
    read_capped, read_capped_observed, read_secret_file, validate_loaded, LoadError, FILE_MAX,
    VALUE_MAX,
};
use zeroize::Zeroizing;

fn write(dir: &Path, name: &str, bytes: &[u8]) -> std::path::PathBuf {
    let p = dir.join(name);
    std::fs::write(&p, bytes).expect("write temp file");
    p
}

/// Read a file holding `bytes` through the real reader, then the rules.
fn load(bytes: &[u8]) -> Result<String, LoadError> {
    let dir = tempfile::tempdir().expect("temp dir");
    let p = write(dir.path(), "secret.txt", bytes);
    let raw = read_secret_file(&p)?;
    validate_loaded(raw).map(|v| v.as_str().to_string())
}

fn refusal(bytes: &[u8]) -> LoadError {
    match load(bytes) {
        Ok(_) => panic!("a {}-byte file loaded; expected a refusal", bytes.len()),
        Err(e) => e,
    }
}

#[test]
fn reads_one_trailing_newline_exactly() {
    assert_eq!(load(b"word word").as_deref(), Ok("word word"));
    assert_eq!(load(b"word word\n").as_deref(), Ok("word word"));
    assert_eq!(load(b"word word\r\n").as_deref(), Ok("word word"));
}

#[test]
fn refuses_left_over_line_ends() {
    assert_eq!(refusal(b"pw\n\n"), LoadError::EndsInNewline);
    assert_eq!(refusal(b"pw\r\n\r\n"), LoadError::EndsInNewline);
    assert_eq!(refusal(b"pw\r"), LoadError::LoneCarriageReturn);
    assert!(refusal(b"pw\r").to_string().contains("carriage return"));
    assert_eq!(refusal(b"pw\n\r\n"), LoadError::EndsInNewline);
    assert_eq!(refusal(b"one\ntwo"), LoadError::MultiLine);
    assert_eq!(refusal(b"one\ntwo\n"), LoadError::MultiLine);
    assert_eq!(refusal(b"one\rtwo"), LoadError::MultiLine);
}

#[test]
fn keeps_edge_spaces() {
    assert_eq!(load(b" pw ").as_deref(), Ok(" pw "));
    assert_eq!(load(b"pw\t").as_deref(), Ok("pw\t"));
    assert_eq!(load(b" pw \n").as_deref(), Ok(" pw "));
}

#[test]
fn refuses_empty_bom_nul_non_utf8() {
    assert_eq!(refusal(b""), LoadError::Empty);
    assert_eq!(refusal(b"\n"), LoadError::Empty);
    assert_eq!(refusal(b"\r\n"), LoadError::Empty);
    assert_eq!(refusal(b"\xef\xbb\xbfword"), LoadError::HasBom);
    assert_eq!(refusal(b"wo\0rd"), LoadError::HasNul);
    assert_eq!(refusal(b"word\xff"), LoadError::NotUtf8);
}

#[test]
fn refuses_channel_lookalikes() {
    assert_eq!(refusal(b"-"), LoadError::LooksLikeChannel);
    assert_eq!(refusal(b"-\n"), LoadError::LooksLikeChannel);
    assert_eq!(refusal(b"@env:HOME"), LoadError::LooksLikeChannel);
    assert_eq!(refusal(b"@fd:3"), LoadError::LooksLikeChannel);
    // From the lookalike corpus: case folding and NFKC (fullwidth commercial
    // at) still read as `@env`.
    assert_eq!(refusal(b"@ENV:HOME"), LoadError::LooksLikeChannel);
    assert_eq!(
        refusal("\u{FF20}env:HOME".as_bytes()),
        LoadError::LooksLikeChannel
    );
    // Not a channel: kept.
    assert_eq!(load(b"env:HOME").as_deref(), Ok("env:HOME"));
}

#[test]
fn caps_file_and_value() {
    let ok = read_capped(Cursor::new(vec![b'a'; FILE_MAX])).expect("4096 bytes read");
    assert_eq!(ok.len(), FILE_MAX);
    assert_eq!(
        read_capped(Cursor::new(vec![b'a'; FILE_MAX + 1])).map(|v| v.len()),
        Err(LoadError::TooLarge)
    );
    // A file that keeps growing is bounded the same way.
    assert_eq!(
        read_capped(io::repeat(b'a')).map(|v| v.len()),
        Err(LoadError::TooLarge)
    );
    let mut v = vec![b'a'; VALUE_MAX];
    v.push(b'\n');
    let loaded = validate_loaded(Zeroizing::new(v)).expect("4094 + newline loads");
    assert_eq!(loaded.len(), VALUE_MAX);
    assert_eq!(
        validate_loaded(Zeroizing::new(vec![b'a'; VALUE_MAX + 1])).map(|v| v.len()),
        Err(LoadError::TooLarge)
    );
    // Through the real reader too.
    let mut f = vec![b'a'; VALUE_MAX];
    f.extend_from_slice(b"\r\n");
    assert_eq!(load(&f).map(|s| s.len()), Ok(VALUE_MAX));
    assert_eq!(refusal(&vec![b'a'; FILE_MAX + 1]), LoadError::TooLarge);
}

#[cfg(unix)]
#[test]
fn open_refuses_non_regular() {
    let dir = tempfile::tempdir().expect("temp dir");

    // 7a: a FIFO with no writer. Without O_NONBLOCK the open blocks forever;
    // the watchdog turns that into a failure.
    let fifo = dir.path().join("fifo");
    let st = std::process::Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .expect("mkfifo runs");
    assert!(st.success(), "mkfifo failed");
    let (tx, rx) = channel();
    let f2 = fifo.clone();
    std::thread::spawn(move || {
        let _ = tx.send(open_regular_nofollow(&f2).map(|_| ()));
    });
    let got = rx
        .recv_timeout(Duration::from_secs(5))
        .expect("opening a FIFO with no writer blocked");
    assert_eq!(got, Err(LoadError::NotRegular), "7a FIFO");

    // 7b: devices and a directory, checked on the handle.
    for p in ["/dev/zero", "/dev/null"] {
        assert_eq!(
            open_regular_nofollow(Path::new(p)).map(|_| ()),
            Err(LoadError::NotRegular),
            "7b {p}"
        );
    }
    assert_eq!(
        open_regular_nofollow(dir.path()).map(|_| ()),
        Err(LoadError::NotRegular),
        "7b directory"
    );

    // 7c: a symlink to a good file.
    let good = write(dir.path(), "good.txt", b"word\n");
    let link = dir.path().join("link");
    std::os::unix::fs::symlink(&good, &link).expect("symlink");
    assert_eq!(
        open_regular_nofollow(&link).map(|_| ()),
        Err(LoadError::Symlink),
        "7c symlink"
    );
    // The good file itself opens.
    let mut s = String::new();
    open_regular_nofollow(&good)
        .expect("a regular file opens")
        .read_to_string(&mut s)
        .expect("read");
    assert_eq!(s, "word\n");
}

/// 7d (Windows; manual until FOLLOWUP `secret-file-windows-ci-test-step`
/// adds the CI step): a file symlink, a directory junction and the `NUL`
/// device are refused, by `read_secret_file` and by the handle check.
#[cfg(windows)]
#[test]
fn windows_refuses_reparse_points_and_devices() {
    let dir = tempfile::tempdir().expect("temp dir");
    let good = write(dir.path(), "good.txt", b"word\n");
    let opens = std::cell::Cell::new(0);
    let mut open = |p: &Path| {
        opens.set(opens.get() + 1);
        open_regular_nofollow(p)
    };

    // A file symlink needs the create-symlink privilege (or Developer Mode).
    let link = dir.path().join("link.txt");
    match std::os::windows::fs::symlink_file(&good, &link) {
        Ok(()) => {
            assert_eq!(
                read_secret_file_with(&link, &mut open).map(|_| ()),
                Err(LoadError::Symlink),
                "7d file symlink"
            );
            assert_eq!(opens.get(), 0, "7d: the file symlink was opened");
            assert_eq!(
                open_regular_nofollow(&link).map(|_| ()),
                Err(LoadError::Symlink),
                "7d file symlink, on the handle"
            );
        }
        Err(e) => eprintln!("7d: file symlink skipped, no privilege ({:?})", e.kind()),
    }

    // A junction (a mount-point reparse point; no privilege needed).
    let target = dir.path().join("target-dir");
    std::fs::create_dir(&target).expect("target dir");
    let junction = dir.path().join("junction");
    let st = std::process::Command::new("cmd")
        .arg("/C")
        .arg("mklink")
        .arg("/J")
        .arg(&junction)
        .arg(&target)
        .status()
        .expect("cmd runs");
    assert!(st.success(), "mklink /J failed");
    assert_eq!(
        read_secret_file_with(&junction, &mut open).map(|_| ()),
        Err(LoadError::Symlink),
        "7d junction"
    );
    assert_eq!(opens.get(), 0, "7d: the junction was opened");
    assert!(
        open_regular_nofollow(&junction).is_err(),
        "7d junction, on the handle"
    );

    // The NUL device: std may report either refusal; both are refusals, and
    // the run prints which one this Windows gives.
    let nul = Path::new(r"\\.\NUL");
    let r = read_secret_file_with(nul, &mut open).map(|_| ());
    eprintln!("7d: read_secret_file(NUL) = {r:?}");
    assert!(
        matches!(r, Err(LoadError::NotRegular | LoadError::ReadFailed(_))),
        "7d NUL: {r:?}"
    );
    let h = open_regular_nofollow(nul).map(|_| ());
    eprintln!("7d: open_regular_nofollow(NUL) = {h:?}");
    assert!(
        matches!(h, Err(LoadError::NotRegular | LoadError::ReadFailed(_))),
        "7d NUL, on the handle: {h:?}"
    );

    // The regular file still loads.
    assert!(read_secret_file_with(&good, &mut open).is_ok());
}

/// 7e: `read_secret_file` refuses a FIFO and a symlink on `symlink_metadata`,
/// before any open.
#[cfg(unix)]
#[test]
fn read_secret_file_refuses_before_any_open() {
    let dir = tempfile::tempdir().expect("temp dir");
    let fifo = dir.path().join("fifo");
    assert!(std::process::Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .expect("mkfifo runs")
        .success());
    let good = write(dir.path(), "good.txt", b"word\n");
    let link = dir.path().join("link");
    std::os::unix::fs::symlink(&good, &link).expect("symlink");

    let opens = std::cell::Cell::new(0);
    let mut open = |p: &Path| {
        opens.set(opens.get() + 1);
        open_regular_nofollow(p)
    };
    assert_eq!(
        read_secret_file_with(&fifo, &mut open).map(|_| ()),
        Err(LoadError::NotRegular)
    );
    assert_eq!(
        read_secret_file_with(&link, &mut open).map(|_| ()),
        Err(LoadError::Symlink)
    );
    assert_eq!(
        read_secret_file_with(Path::new("/dev/zero"), &mut open).map(|_| ()),
        Err(LoadError::NotRegular)
    );
    assert_eq!(opens.get(), 0, "a non-regular path was opened");
    // A regular file is opened exactly once.
    assert!(read_secret_file_with(&good, &mut open).is_ok());
    assert_eq!(opens.get(), 1);
}

#[test]
fn read_error_names_no_path() {
    let dir = tempfile::tempdir().expect("temp dir");
    let missing = dir.path().join("no-such-secret-file.txt");
    let e = read_secret_file(&missing).map(|_| ()).unwrap_err();
    assert_eq!(e, LoadError::ReadFailed(io::ErrorKind::NotFound));

    struct Failing;
    impl Read for Failing {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("boom secretbyte"))
        }
    }
    let e2 = read_capped(Failing).map(|_| ()).unwrap_err();
    assert_eq!(e2, LoadError::ReadFailed(io::ErrorKind::Other));

    let dir_s = dir.path().to_string_lossy().to_string();
    for msg in [e.to_string(), e2.to_string()] {
        assert!(!msg.contains(&dir_s), "a message names the folder");
        assert!(
            !msg.contains("no-such-secret-file"),
            "a message names the file"
        );
        assert!(!msg.contains("secretbyte"), "a message carries reader text");
    }
    // Every refusal's message is fixed text.
    for e in [
        LoadError::Symlink,
        LoadError::NotRegular,
        LoadError::TooLarge,
        LoadError::NotUtf8,
        LoadError::HasBom,
        LoadError::HasNul,
        LoadError::EndsInNewline,
        LoadError::LoneCarriageReturn,
        LoadError::MultiLine,
        LoadError::Empty,
        LoadError::LooksLikeChannel,
    ] {
        let m = e.to_string();
        assert!(!m.is_empty(), "{e:?}: no message");
        assert!(
            m.is_ascii() && !m.contains('/') && !m.contains('\\'),
            "{e:?}: the message is not fixed ASCII text without a path separator"
        );
    }
}

#[test]
fn buffer_never_reallocates() {
    for n in [0usize, 1, 100, FILE_MAX] {
        let mut at = None;
        let buf = read_capped_observed(Cursor::new(vec![b'a'; n]), &mut at).expect("read");
        assert_eq!(Some(buf.as_ptr() as usize), at, "{n} bytes: reallocated");
        assert_eq!(buf.capacity(), FILE_MAX + 1, "{n} bytes: capacity moved");
        assert_eq!(buf.len(), n);
    }
}

/// 22a: the lookalike normalization still normalizes. Its residue (no
/// buffer regrows, no copy freed unscrubbed) is checked by a counting
/// allocator in `tests/lookalike_residue.rs` (whole-diff review I2, M4).
#[test]
fn lookalike_normalization_is_zeroizing() {
    let n = mnemonic_gui::form::channels::normalize_for_lookalike(" \u{FF20}ENV:x\u{200B} ");
    assert_eq!(n.as_str(), "@env:x");
}

/// 22b, call sites (whole-diff review M1): both per-frame writebacks in
/// `widget.rs` go through `write_back`; a plain assignment there frees the
/// old value unscrubbed every frame.
#[test]
fn per_frame_writebacks_use_write_back() {
    let src = include_str!("../src/form/widget.rs");
    for (n, line) in src.lines().enumerate() {
        let t = line.trim_start();
        assert!(
            !(t.starts_with("state.values[") && t.contains("].1 =")),
            "widget.rs:{}: a plain assignment into a form value",
            n + 1
        );
    }
    assert_eq!(
        src.matches("write_back(&mut state.values[i].1, value);")
            .count(),
        2,
        "widget.rs: the scalar and repeating writebacks must both call write_back"
    );
}

/// 22b: the writeback helper zeroizes the replaced composite value's buffer
/// before it is freed; a plain assignment would free it unscrubbed.
#[test]
fn composite_writeback_zeroizes_old_value() {
    use mnemonic_gui::form::widget::write_back;
    use mnemonic_gui::schema::FlagValue;

    let mut slot = FlagValue::NodeValueComposite {
        node: "phrase".into(),
        value: "abandon abandon abandon".into(),
    };
    let old = write_back(
        &mut slot,
        FlagValue::NodeValueComposite {
            node: "phrase".into(),
            value: "zoo zoo".into(),
        },
    );
    match &slot {
        FlagValue::NodeValueComposite { value, .. } => assert_eq!(value, "zoo zoo"),
        other => panic!("slot holds {other:?}"),
    }
    let FlagValue::NodeValueComposite { node, value } = old else {
        panic!("old value lost its shape");
    };
    for s in [&node, &value] {
        assert!(s.is_empty(), "the old value was not cleared");
        assert!(
            s.capacity() > 0,
            "the old buffer is gone; nothing to inspect"
        );
        // SAFETY: `zeroize` wrote every byte of the capacity (it zeroes the
        // spare capacity too), so the whole allocation is initialized.
        let bytes = unsafe { std::slice::from_raw_parts(s.as_ptr(), s.capacity()) };
        assert!(
            bytes.iter().all(|&b| b == 0),
            "the old buffer still holds bytes"
        );
    }
    // Text arms too.
    let mut t = FlagValue::Text("pw".into());
    let old = write_back(&mut t, FlagValue::Text(String::new()));
    let FlagValue::Text(s) = old else { panic!() };
    // SAFETY: as above.
    let bytes = unsafe { std::slice::from_raw_parts(s.as_ptr(), s.capacity()) };
    assert!(bytes.iter().all(|&b| b == 0));
}
