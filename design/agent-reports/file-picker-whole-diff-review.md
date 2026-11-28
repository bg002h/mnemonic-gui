# Whole-diff adversarial review: 541cf45 "gui: Browse… file picker beside every Path flag"

- Repo: mnemonic-gui, branch `claude/project-thread-xmm60t`, base `master` f901421. Reviewed tree: 541cf45 (HEAD 0346820 adds only `design/SPEC_gui_positional_intake.md` on top).
- Reviewer: independent adversarial execution review. Read-only apart from this file.
- Ground truth for dialog kinds: the pinned release binaries (`mnemonic` 0.107.1, `md` 0.21.0, `ms` 0.21.0, `mk` 0.17.0), with every subcommand's `--help` captured, plus the sibling sources (`mnemonic-key/crates/mk-cli/src/cmd/vectors.rs`, `descriptor-mnemonic/crates/md-cli/src/cmd/vectors.rs`). rfd behaviour comes from the rfd 0.17.2 source in the cargo registry.

## What I ran

| Command | Result |
|---|---|
| `cargo build --locked --no-default-features` | ok |
| `cargo tree --locked --no-default-features -e normal -i rfd` | rfd not in the graph (headless build stays rfd-free) |
| `cargo tree --locked -e normal -i rfd` | rfd 0.17.2 is used only by mnemonic-gui |
| `cargo test --locked --test path_picker_browse --test gui_render_emit` | 8 + 15 passed |
| `cargo test --locked --test gui_render_faithfulness` | 3 passed |
| `cargo clippy --locked --all-targets -- -D warnings` | clean |
| `cargo clippy --locked --no-default-features --all-targets` | fails. This is pre-existing: the same failure shows at f901421, because many tests import gui-only modules. CI runs `clippy --no-default-features` without `--all-targets`. Not a regression. |

## Verified clean (no finding)

- **Files are never opened.** `start_from` does string work only, and `system_dialog` only asks rfd for a path. Nothing in the diff opens or reads a file.
- **Argv is unchanged.** `invocation.rs` changes only a pattern (`..`). A chosen path replaces `FlagValue::Path` exactly as typed text would, and the existing `emit_one` and `is_at_default` handling applies unchanged.
- **No secret field gets a path.** `control_class` routes only `Text` and `Boolean` secret flags to the secret widgets. A `Path` flag is never in the Secret class, and the secret repeating branch returns before `render_repeating`. Only the flag name and a start directory or file name (taken from the non-secret path value) reach the picker.
- **Nothing new is persisted.** The slots and notes are egui `insert_temp` data. eframe is built without its `persistence` feature. Chosen paths persist through `form_state_per_subcommand` exactly as typed paths did before.
- **The faithfulness gate is not weakened.** The new block is its own `for` loop, and its `continue`s only skip its own iterations. The prior axes are untouched. The `[browse:…]` marker is inserted before `state_suffix`, and the expected strings in `gui_render_emit` moved only by that marker.
- **Thread handling holds.** A panic in the chooser is caught and answers `None`. A failed `spawn` also answers `None`. A poisoned slot reads as cancelled. The reply requests a repaint. The rfd pin and features match refugium-wallet's mr-gui exactly (`crates/mr-gui/Cargo.toml:62`).
- **62 of the 63 dialog kinds are right** when checked against the pinned `--help` and the sources. One is wrong; see I1.

---

## Critical

None.

## Important

### I1. `mk vectors --out` gets a save dialog, but mk writes a directory there

- **Where:** `src/schema/mk.rs:415-424` (`dialog: PathDialog::Save`, help "Write vectors to PATH instead of stdout."). The wrong value is pinned by `tests/path_picker_browse.rs:98` (`("mk", "vectors", "--out", S)`), and the CHANGELOG and FOLLOWUPS repeat it ("a folder dialog for the four directories", "41 open / 18 save / 4 folder").
- **Ground truth:**
  - The pinned `mk 0.17.0 vectors --help` says: "`--out <OUT>` Optional output directory. When set, writes one `<name>.json` file per fixture…".
  - The source, `mnemonic-key/crates/mk-cli/src/cmd/vectors.rs:34-37,61-62`, calls `std::fs::create_dir_all(&dir)` and then writes one file per fixture.
  - mk's own `encode --help` warns "`mk vectors --out` and `mk gen-man --out` … mean a DIRECTORY."
- **Failure scenario:**
  - The user clicks Browse and picks or types `vectors.json` in the save dialog. mk creates a directory named `vectors.json` full of fixture files.
  - If the user instead picks an existing file, the dialog asks "Replace?", and then mk fails on `create_dir_all` because that path exists and is not a directory.
  - Either way the GUI tells the user this is a file, and the CLI disagrees.
- **Why the tests missed it:**
  - `every_path_flag_declares_its_dialog` compares the schema with a hand table written from the same belief, so it cannot catch this.
  - `output_flags_never_get_an_open_dialog` only checks "not Open", so it cannot tell Save from Directory.
  - The schema's help text for this flag was already stale against the pinned CLI, and the classification appears to have been taken from it.
- **Fix:**
  - Set `PathDialog::Directory` and update the help to the pinned wording.
  - Change the EXPECTED row to `D`, and change the census wording to 17 save / 5 folder (the total stays 63).
  - Correct the CHANGELOG and FOLLOWUPS counts. The `gui-render` marker for `mk vectors` becomes `[browse:dir]`.
  - Add a check against the pinned binaries: a `Path` flag whose pinned `--help` entry mentions "director" (or has value name `<DIR>`) must be `Directory`. The tests already locate binaries through `<CLI>_BIN`. That check would have caught this flag, whose value name is `<OUT>` but whose help says "directory".

### I2. An answer for a repeating row lands in a different row after a row is removed

- **Where:**
  - The slot key at `src/form/widget.rs:734-740` is `("path_browse", bin, subcommand, flag, row)`, where `row` is the row's position among the flag's rows.
  - `render_repeating` removes rows by position (`src/form/widget.rs:330-351`, `state.values.remove(i)`).
  - `browse_button` applies whatever answer sits in the slot for the current position (`src/form/path_picker.rs:186-210`).
- **Precondition:** on Linux (portal or zenity) and on Windows the dialog runs on a worker thread with no parent window. The app window stays interactive while the dialog is open, which is the stated design ("egui keeps repainting"), so the ✕ and "+ add" buttons can be clicked meanwhile.
- **Failure scenario.** Two flags repeat: `mnemonic import-wallet --bsms-round1` and `mk encode --from-md1-set`.
  - Rows are `[A, B, C]`. The user clicks Browse on row 1 (B), and the dialog opens.
  - The user clicks ✕ on row 0. Rows become `[B, C]`, and position 1 is now C. C's Browse button shows disabled because it inherits the waiting slot.
  - The user picks `D`. The answer overwrites C, so the result is `[B, D]` instead of `[D, C]`. C is lost silently, and the user gets no signal.
  - Variant: the user removes the last row while its dialog is open, then clicks "+ add". The new row inherits the answer.
- **Consequences:**
  - For `--bsms-round1`, the CLI pairs records positionally with repeated `--bsms-encryption-token` ("token[i] ↔ record[i]"), so a shifted or overwritten record breaks that pairing. The CLI fails loudly with a MAC mismatch, exit 2.
  - For `--from-md1-set`, the mk1 card is encoded while binding a different set of policy stubs than the user built, which is a wrong artifact. The surrounding positional-pairing test (`browse_on_a_repeating_row_fills_only_that_row`) never removes a row.
- **Fix (any one of these):**
  - (a) In `render_repeating`, when a row is removed, drop the `PickSlot` and note entries for that flag at positions ≥ the removed index, so a pending answer is discarded rather than misrouted.
  - (b) Disable the flag's ✕ and "+ add" while any of its rows has a waiting slot.
  - (c) Key the slot by a stable per-row identity instead of position.
- **Test to add:** hold the stub on row 1, click ✕ on row 0, release, then assert that the surviving row's value is unchanged and that no row received the answer. Run it for both repeating Path flags.

## Minor

### M1. The chosen path is not shown until the next repaint

- **Where:** `src/form/path_picker.rs:197-203`, called after the `TextEdit` at `src/form/widget.rs:720-727`.
- **Scenario:** the reply's `request_repaint` wakes one frame. In that frame the `TextEdit` draws the old text first, and only then does `browse_button` write `*value`. Nothing requests another frame. The field shows the stale path until the next input event, such as a mouse move. Focus returning from the dialog usually hides this, but not always (for example, when the dialog sits on another monitor). Kittest's `run()` steps several frames, so the tests cannot see it.
- **Fix:** call `ctx.request_repaint()` after `*value = s`, or poll the slot before drawing the `TextEdit`.

### M2. Late answers land after context changes

- **Where:** `src/form/path_picker.rs:186-210`. The slot lives in ctx temp data, independent of whether the field is drawn.
- **Scenario:** the user opens a dialog, then switches subcommand or tab, or a mode change hides or disables the flag, or the user types a different path. The answer is applied whenever that field is next drawn, overwriting what the user typed after clicking. If the flag is disabled at that moment, the value is written into the disabled field, which is suppressed from argv until it is re-enabled. This is low harm because the user did choose that path.
- **Fix:** store the field value at request time in the slot, and apply the answer only if the field still holds it; otherwise discard the answer.

### M3. The non-UTF-8 note is sticky

- **Where:** `src/form/path_picker.rs:200-205,221-226`.
- **Scenario:** the note is cleared only by a later successful pick. It stays after the user types a valid path, after a cancel, and, keyed by position, after row removal (it then sits on another row).
- **Fix:** clear the note on the next click, or whenever the value changes.

### M4. A backend failure looks the same as a cancel

- **Where:** `src/form/path_picker.rs:67-82`, rfd `backend/xdg_desktop_portal.rs:95-112` and `backend/linux/zenity.rs`.
- **Scenario:**
  - On a Linux desktop with no FileChooser portal backend (for example a compositor with only its own portal and no -gtk or -kde backend, or a bare window manager) and no `zenity`, rfd logs an error and returns `None`. Browse then does nothing, with no message.
  - A static musl build cannot `dlopen("libdbus-1.so")`, so it always falls to zenity.
  - The zenity fallback spawns `zenity` from `PATH`, which is a new external-process surface beside the pinned CLIs. It also ignores `set_directory` and `trim()`s the chosen path, so a name with leading or trailing whitespace is altered.
- **Fix:**
  - Document this in the hover text and the manual ("if nothing opens, type the path").
  - Optionally record the request time, and show a note when a dialog returns `None` almost at once.
  - Note the zenity fallback in the FOLLOWUP.

### M5. The module doc's "egui keeps repainting" is false on macOS

- **Where:** `src/form/path_picker.rs:18-21`.
- **Scenario:** rfd's `run_on_main` (`backend/macos/utils.rs:20-31`) dispatches the panel's `run_modal` onto the main thread, so the winit loop is blocked while the dialog is open. That behaviour is harmless, and it actually prevents I2 on macOS, but the doc claims otherwise.
- **Fix:** reword the doc to say "on macOS the panel is app-modal on the main thread".

### M6. Cargo.lock churn beyond what rfd needs

- **Where:** `Cargo.lock`. The `windows-sys` edge of `errno`, `nu-ansi-term`, `rustix` 1.1.4, `tempfile` and `winapi-util` moved from 0.48, 0.52 or 0.59 to 0.61.2.
- **Scenario:** these are Windows-only and within each crate's declared range. They are not required by rfd (0.61.2 was already in the lock). They change what the Windows build links in a commit whose subject is a picker.
- **Fix:** keep the lock moves to rfd plus its feature unification (`block2` on `objc2-app-kit`), for example by restoring the base lock and re-resolving only with rfd added. Alternatively, record the churn as intentional in the commit message.

### M7. Test coverage gaps

- **Where:** `tests/path_picker_browse.rs`, `tests/gui_render_faithfulness.rs`.
- **Gaps:**
  - The repeating cell covers `--bsms-round1` only, not `mk encode --from-md1-set`. The `render_emit.rs:486` comment also names only `--bsms-round1`.
  - No test removes a row while a dialog is open (I2).
  - `output_flags_never_get_an_open_dialog` cannot detect a Save/Directory swap (I1).
  - In `browse_button_faithfulness_is_non_vacuous`, `assert_ne!(None, flag_browse_dialog(out))` repeats the `assert_eq!(…, Some(Save))` above it and adds nothing.
  - None of these is a false PASS of the asserted property, but the tables are self-referential.
- **Fix:** add the cells from I1 and I2, and drop the redundant assertion.

### M8. Cross-repo follow-ups are owed and not filed; one CLI is inconsistent

- **Where:** `FOLLOWUPS.md` ("Companion owed (not filed from here)").
- **The companion entry:** repo convention is to mirror an entry in both repos with `Companion:` lines. The toolkit's `docs/manual-gui` `.gui` transcripts change on every form with a scalar Path row, so the toolkit's `verify-examples-gui` gate breaks at the next pin bump until they are re-rendered. This is acknowledged, but the companion entry should be filed in the toolkit repo before release.
- **The inconsistency:** `ms gen-man --out` is `FlagKind::Text` (`src/schema/ms.rs:729-739`), so it gets no Browse button, while the `gen-man --out` flags of `mnemonic`, `md` and `mk` get a folder dialog. The claim "every Path flag" is literally true, but the gap is visible to users.
- **Fix:** file the companion entry. Then either make `ms gen-man --out` a `Path { Directory }` (if the schema-mirror kind check allows it) or record it as a known exception.

---

**Counts: 0 Critical / 2 Important / 8 Minor.**
