//! `SPEC_gui_secret_from_file` §3.5 (I3) and whole-diff review I2: the
//! channel-lookalike normalization frees no copy of the value unscrubbed.
//!
//! The planner runs it on every secret value every frame, so a buffer that
//! regrows while it is filled would free a partial copy of the secret each
//! time. A counting global allocator (this test binary only) watches the call:
//! every `realloc` is counted, and every freed block is scanned for the
//! marker the value starts with. Both must stay at zero.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

struct Watch;

thread_local! {
    /// Armed on the test's own thread only: the harness's other threads
    /// allocate too.
    static ARMED: Cell<bool> = const { Cell::new(false) };
}

fn armed() -> bool {
    ARMED.try_with(Cell::get).unwrap_or(false)
}
static REALLOCS: AtomicUsize = AtomicUsize::new(0);
static DIRTY_FREES: AtomicUsize = AtomicUsize::new(0);
/// One test at a time may arm the watch.
static SERIAL: Mutex<()> = Mutex::new(());

const MARKER_UPPER: &[u8] = b"ZQXJ";
const MARKER_LOWER: &[u8] = b"zqxj";

fn holds_marker(p: *const u8, len: usize) -> bool {
    // SAFETY: `p` is a live block of `len` bytes handed to dealloc/realloc.
    let bytes = unsafe { std::slice::from_raw_parts(p, len) };
    bytes
        .windows(MARKER_UPPER.len())
        .any(|w| w == MARKER_UPPER || w == MARKER_LOWER)
}

unsafe impl GlobalAlloc for Watch {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if armed() && holds_marker(ptr, layout.size()) {
            DIRTY_FREES.fetch_add(1, Ordering::SeqCst);
        }
        System.dealloc(ptr, layout)
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if armed() {
            REALLOCS.fetch_add(1, Ordering::SeqCst);
        }
        // Always move, so a regrow is seen as the free of the old block it is.
        let new_layout = Layout::from_size_align_unchecked(new_size, layout.align());
        let new = System.alloc(new_layout);
        if !new.is_null() {
            std::ptr::copy_nonoverlapping(ptr, new, layout.size().min(new_size));
            self.dealloc(ptr, layout);
        }
        new
    }
}

#[global_allocator]
static GLOBAL: Watch = Watch;

fn watch(f: impl FnOnce()) -> (usize, usize) {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    REALLOCS.store(0, Ordering::SeqCst);
    DIRTY_FREES.store(0, Ordering::SeqCst);
    ARMED.with(|a| a.set(true));
    f();
    ARMED.with(|a| a.set(false));
    (
        REALLOCS.load(Ordering::SeqCst),
        DIRTY_FREES.load(Ordering::SeqCst),
    )
}

#[test]
fn lookalike_normalization_never_regrows_or_frees_a_copy() {
    // Long enough that a buffer grown from empty regrows several times; a
    // zero-width space and a fullwidth letter exercise both filters.
    let value = format!(
        "ZQXJ secret passphrase \u{200B}with \u{FF21} fullwidth and more words {}",
        "x".repeat(300)
    );
    let (reallocs, dirty) = watch(|| {
        let n = mnemonic_gui::form::channels::normalize_for_lookalike(&value);
        assert!(n.starts_with("zqxj secret passphrase with a fullwidth"));
    });
    assert_eq!(reallocs, 0, "a normalization buffer regrew");
    assert_eq!(dirty, 0, "a copy of the value was freed unscrubbed");
}

#[test]
fn lookalike_check_frees_no_copy() {
    let policy = mnemonic_gui::form::channels::policy();
    for value in [
        format!("ZQXJ {}", "word ".repeat(60)),
        "ZQXJ\u{FDFA}\u{FDFA}\u{FDFA} expands".to_string(),
    ] {
        let (_, dirty) = watch(|| {
            assert!(!mnemonic_gui::form::channels::looks_like_channel(
                policy, &value
            ));
        });
        assert_eq!(dirty, 0, "a copy of the value was freed unscrubbed");
    }
}
