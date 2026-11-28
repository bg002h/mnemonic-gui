# Whole-diff adversarial review — "Load from file…" for secret fields

- **Commits:** `482dff0` (spec fold, R0 round 2) and `f357a86` (implementation), branch `claude/project-thread-xmm60t`.
- **Spec:** `design/SPEC_gui_secret_from_file.md` (DRAFT r2).
- **Reviewer:** independent whole-diff execution review, 2026-11-28. Read-only apart from this file.

**Verdict: 0 Critical / 3 Important / 10 Minor.**

## What was run

- `cargo test --locked -j 4` on `secret_file_read` (12 passed), `secret_file_widget` (19), `secret_file_realcli` (2; it ran against the pinned binaries, no SKIP), `gui_render_faithfulness` (5), `gui_render_emit` (16) and `paste_warn_wiring_v0_40_0` (4). All green.
- **Windows** (`x86_64-pc-windows-gnu`, with mingw-w64 installed for secp256k1-sys's C build script):
  - `cargo check --locked`: clean.
  - `cargo clippy --lib --bins --test secret_file_widget --test secret_file_realcli -- -D warnings`: clean.
  - `--test secret_file_read` fails `-D warnings` with three unused imports (I3).
  - `--all-targets` also fails on `tests/path_detect.rs`, which uses `std::os::unix`. That file predates this diff.
  - CI's Windows row is `-msvc`. The `cfg(windows)` code does not depend on the toolchain, but the msvc build itself was not run here.
- **macOS** (`x86_64-apple-darwin`): secp256k1-sys's C build script blocks a plain check, because the host `cc` does not take `-arch`. To get past it, I used a check-only stand-in C compiler (clang emitting empty Mach-O objects, `llvm-ar`). No native code was compiled for macOS.
  - With the stand-in, `cargo check` and `cargo clippy --lib --bins --test secret_file_{read,widget,realcli} -- -D warnings` are both clean.
- **std check.** I installed rust-src and checked the Windows `FileType` semantics against std's source (rustc 1.97.0, `library/std/src/sys/fs/windows.rs:1199-1214`): `is_symlink()` is "reparse point AND tag & 0x20000000", and `is_file()` is `!is_symlink && !is_directory`. The N5 claim holds. std adds no `FILE_FLAG_BACKUP_SEMANTICS` (`:329-334`), so a directory raced in after the pre-check fails the open as `ReadFailed`. That is still a refusal.
- **Spot mutations**, each restored and touched afterwards (the tree is clean). ✓ means a test caught it; ✗ means it survived.

| # | mutation | result |
|---|---|---|
| 1 | drop `&& load_block.is_none()` on Copy (POSIX) | ✓ 15b and 23 fail |
| 2 | `is_pending` counts only `Waiting`, not `Read` | ✓ 23 fails |
| 3 | `poll` no longer removes the field's `TextEditState` | ✓ 13 fails |
| 4 | `widget.rs:257` `write_back` → plain assignment | ✗ survives (M1) |
| 5 | fingerprint stops hashing the value (`h.write(value)` removed) | ✗ survives (M2) |
| 6 | drop `O_NONBLOCK` | ✓ 7a fails on its 5 s watchdog |
| 7 | drop `read_secret_file`'s `symlink_metadata` refusal | ✓ 7e fails |
| 8 | reader thread skips its `cancelled` check | ✗ survives (M3) |

## R0 round 2 fold check (N1–N8)

| item | folded as described? | where |
|---|---|---|
| N1 | Yes. "Pending" is defined once, and "parked" locks only that field's Load. Tests 15b and 23 are extended. | §3.2 l.144-149; §7 l.547-548, l.562-564 |
| N2 | Yes. The seam returns raw bytes, and `validate_loaded` is the only constructor of `ValidatedSecret`. It uses a safe `from_utf8`, zeroizes on `Err`, and has no `unsafe`. | §3.3 l.183-192; §3.7 l.338-343 |
| N3 | Yes. `VALUE_MAX = 4094`, and test 6's boundary moved with it. | §3.5 l.279; §7 l.483-484 |
| N4 | Yes. 7d is manual-only, with FOLLOWUP `secret-file-windows-ci-test-step`. | §7 l.494-500 |
| N5 | Yes. Only name-surrogate tags are refused, OneDrive is marked unmeasured, and a failed handle `metadata()` is `NotRegular`. Verified against std (above). | §3.4 l.233-245 |
| N6 | Yes. The `symlink_metadata` pre-refusal is kept; test 7e. | §3.4 l.216-220 |
| N7 | Yes. `mem::replace` through `write_back`, which returns the zeroized old value; `FlagValue` gets no `Drop`. | §3.7 l.345-357 |
| N8 | Yes. The bullet is dropped. | §7 test 6 |

The fold is correct. One stale sentence is left, in the round-1 table (M7). The implementation does what N1–N8 ask, with two exceptions: 7d's code was not written (I3), and the lookalike fix is incomplete (I2).

## Critical

None.

I found no path that puts loaded bytes into Preview, Copy, `state.json`, a log, a panic message or a non-secret field:
- `LoadError`'s `Display` is fixed text, `ValidatedSecret`'s `Debug` prints only the length, and `State`/`SecretLoad` have no `Debug`.
- The path is moved into the reader thread and dropped there. It is never stored.
- `start_dir` and `file_name` are always `None`.
- A slot or composite answer whose node or subkey changed is dropped by the fingerprint, because the node or subkey is part of the fingerprint's extra. The `secret_bearing` check is a second guard.
- I found no symlink follow or device open: the `lstat` pre-refusal, then `O_NOFOLLOW|O_NONBLOCK`, then the handle `is_file()` check.
- No I/O runs on the UI thread, and no lock is held across the read.

## Important

### I1 — Run in the run-confirm window still goes ahead while a load is pending, and it runs the plan from before the load

- **Where:** `src/app_window.rs:1226` (the confirm window's `Run`). The plan is captured at `:1147-1150`. The block exists only on the form's Run button (`:1093-1103`).
- **Scenario:**
  1. On `restore` the user types a passphrase and clicks Run.
  2. The masked "Confirm secret-bearing run" window opens holding that plan. It is a plain `egui::Window`, not modal, so the form underneath stays live.
  3. The user remembers the passphrase is in a file and clicks "Load from file…" on `--passphrase`.
  4. While the load is pending, or after it has been applied, they click Run in the confirm window.
  5. The child gets the OLD passphrase: a valid, different wallet, which the masked confirm cannot show.

  This is exactly the failure §3.6/I2 exists to prevent ("a run started before the answer would use the field's OLD value"). `pending_load_block` is never consulted on this path.
- **Fix:** while `pending_on_form(ctx, bin, sub)` holds for the confirm's form, disable the confirm's Run and show `PENDING_BLOCK`. Also drop `pending_confirm_argv` when a load is started or applied on that form. The simplest rule covers this case and typed edits alike: drop the pending confirm whenever the form's plan changes.
- **Test:** an app-window kittest. Seed a value, click Run, click Load (blocking fake), and assert that the confirm's Run is disabled. Then apply the load and assert that the confirm closed, or that its plan was rebuilt.

### I2 — The lookalike intermediates still free unzeroized copies, every frame, for typed values too

- **Where:** `src/form/channels/lookalike.rs:377-381`.
- **What happens:** `Zeroizing::new(v.nfkc().collect())` and `Zeroizing::new(nfkc.chars().filter(..).collect())` wrap the finished `String`s, but each `collect` grows its buffer while it runs. std's `FromIterator<char> for String` is `String::new()` plus `extend`, and `extend` reserves only the iterator's lower size hint. For a `Filter` that hint is 0, so the buffer regrows at 8, 16, 32… bytes. Every regrow frees the previous buffer, a partial copy of the normalized value, unscrubbed.
- **Why it matters:** the planner calls `looks_like_channel` on every secret value (`channels/mod.rs:470`), and `app_window` builds the plan every frame (`:918`). So each drawn frame frees several unzeroized partial copies of each secret.
  - Spec §3.5 (I3) and R6 say this residue is fixed. §3.7 lists the residue it admits, and this residue is not on that list.
  - `casefold`'s `with_capacity(len*3)` is correct; the two `collect`s are not.
  - Test 22a only checks the return type, so it cannot see this.
- **Fix:** pre-size zeroizing buffers and `extend` into them, then assert that the capacity never moved. For example: `let mut nfkc = Zeroizing::new(String::with_capacity(v.len() * 18)); nfkc.extend(v.nfkc());`. U+FDFA expands 3 → 33 bytes, so pick the bound from the NFKC maximum expansion, or fall back to a zeroize-on-regrow loop. Do the same for `kept`, bounded by `nfkc.len()`. Extend 22a to compare the pointer before and after, as test 9 does.

### I3 — Test 7d does not exist, and `secret_file_read` is not warning-clean on Windows

- **Where:** `tests/secret_file_read.rs` (no `cfg(windows)` case). `:8-14` hold the imports used only by the `cfg(unix)` tests (`channel`, `Duration`, `open_regular_nofollow`, `read_secret_file_with`). The Windows function is at `src/form/secret_file_read.rs:229-246`.
- **What happens:**
  - Spec §7 7d is "manual only", but a manual run needs the test to exist. Nobody can run it today. The function's doc comment ("Manual test only (7d)") and FOLLOWUP `secret-file-windows-ci-test-step` both assume a case that was never written. The FOLLOWUP's text says to add it later.
  - The Windows reparse, `\\.\NUL` and named-pipe paths have no executable test at all.
  - On Windows, `cargo clippy --test secret_file_read -- -D warnings` fails with three unused-import errors. The lib and bins compile and pass clippy clean on `x86_64-pc-windows-gnu`.
- **Fix:** gate those imports, or the helpers, on `cfg(unix)`. Write the `cfg(windows)` 7d test now:
  - a file symlink (skip it with a note if the privilege is missing);
  - a junction via `mklink /J` gives `Symlink`;
  - `\\.\NUL` gives `NotRegular` or `ReadFailed`, with a statement of which one;
  - optionally a named pipe.

  Then the FOLLOWUP only has to add the CI step.

## Minor

- **M1 — Test 22b cannot catch the regression it was written for.**
  - **Where:** `tests/secret_file_read.rs:276-319`; the call sites are `src/form/widget.rs:257` and `:493`.
  - **Scenario:** mutation 4 (`write_back` → plain assignment at the per-frame writeback) passes every test. The spec says 22b "fails against the plain assignment at `widget.rs:225-228`". It only tests the helper.
  - **Fix:** a source-level tripwire. Assert that no `state.values[..].1 = ` assignment remains in `widget.rs` and that `write_back` is called at both sites. Alternatively, a kittest that renders a composite with a counting zeroize hook.
- **M2 — The fingerprint's keyed hash is untested.**
  - **Where:** `src/form/secret_file.rs:179-188`; the tests are 12a-12f in `tests/secret_file_widget.rs:478-648`.
  - **Scenario:** mutation 5 (the value no longer hashed) passes everything. Every stale-answer case changes the length, or the `@N`/subkey/node. A same-length edit (`abc` → `abd`) during a load is caught only by the hash, and no test covers it.
  - **Fix:** add a 12a variant that edits to a value of equal length.
- **M3 — The reader thread's `cancelled` check is untested.**
  - **Where:** `src/form/secret_file.rs:590`.
  - **Scenario:** mutation 8 passes. Test 15a cancels before the dialog answers, which `on_answer`'s check (`:580`) already covers. The window between the spawn and the open (R16: atime, cloud hydration) is unguarded by any test.
  - **Fix:** a picker stub that answers, and then a reader wrapper that sets `cancelled` before delegating. Alternatively, a spawn hook that cancels before the thread body runs. Then assert that the fake's call count stays 0.
- **M4 — Some test assertions cannot fail.**
  - **Where:** `tests/gui_render_emit.rs:228-240`, `tests/secret_file_read.rs:236-250` and `:266-271`.
  - **Details:**
    - In `gui_render_emit`, `secret_row_carries_load_marker`'s all-forms loop is tautological. `render_emit.rs:655` and `:777` emit `" [reveal] [load]"` as one literal, so every masked row carries both markers by construction.
    - In `read_error_names_no_path`, the "every refusal's message is fixed text" loop only asserts that each message is non-empty.
    - 22a is a type assertion, which is checked at compile time. It cannot see I2.
  - **Fix:**
    - Emit the two markers from separate predicates, as `flag_has_reveal_eye` / `flag_has_load_control` already are, and test them against each other.
    - Assert that the messages contain no `/`, `\` or non-ASCII.
    - See I2's fix for 22a.
- **M5 — `forget` keeps a parked slot under the row index that inherits it.**
  - **Where:** `src/form/secret_file.rs:347-355`. It is called from the ✕ and "+ add" paths in `widget.rs` (repeating rows, `render_secret_positional`), `slot_editor.rs` and `card_intake_widget.rs:56-65`.
  - **Scenario:**
    1. Row 1's read is cancelled but stalled (NFS), so the slot is parked and `live` stays true.
    2. The user removes row 1. This is allowed, because a parked slot is not pending.
    3. The row that moves up into index 1, or a newly added row at that index, shows a disabled "Load from file…" with "an earlier read of this field has not returned yet".

    For a read that never returns, this lasts until the app restarts. It is UX only; no answer is ever applied.
  - **Fix:** on `forget`, move a parked `Inner` off the `LoadKey` slot, for example into a per-registry orphan list, so the key is free at once. The "one reader per field" rule then applies to the removed row, which no longer exists.
- **M6 — A pending site that is not drawn locks the form, with no Cancel visible.**
  - **Where:** `src/form/secret_file.rs:363-415`. `poll` only runs where the field draws. The lock comes from `pending_on_form`.
  - **Scenario:** a load is pending on a field that stops being drawn on the same form: a conditional that turns `Hidden`, a tree/archetype suppression, or a row removed without `forget`. Today none of these is reachable for a §1.1 field (I checked the `Hidden` rules in `conditional.rs`), but nothing enforces that. Run and Copy then say "wait, or cancel it", while the only Cancel is on the undrawn field.
  - **Fix:** put a "Cancel pending loads" button beside the `Run disabled — …` line (`app_window.rs:1119`), backed by a registry `cancel_on_form(bin, sub)`.
- **M7 — The spec has drifted from the code.**
  - **Where:** spec l.630; §2.1 rows 1-2 and §7 test 20; §5; `tests/secret_file_realcli.rs` (the nostr trailing-space block).
  - **Details:**
    - (a) The §11 I3 row still says "`from_utf8_unchecked` with SAFETY", which §3.7 and N2 now forbid.
    - (b) Test 20 pins `nostr` trailing-space as EQUAL, and measures `silent-payment` as trimming on every channel. The spec still lists the former as an expected-difference row and the latter as "not measured".
    - (c) §5 says `[load]` is projected "exactly on the §1.1 sites" and checked as absent on public slot and composite choices. The emit and the faithfulness axis cover only scalar Text and positionals, and skip `Repeating`/`Composite`. The kittest (test 18) covers the rest.
  - **Fix:** update §2.1, §5, §7 and §11 to match the code. The spec is normative.
- **M8 — The paste-warn tripwire is not weakened, but its message is stale.**
  - **Where:** `tests/paste_warn_wiring_v0_40_0.rs:128`.
  - **Details:** the count now adds `.show_with_id(ui,`. Both `show` and `show_with_id` reach `show_inner`, which raises the paste bus (`secret_widget.rs:174-251`), so the chokepoint argument holds. The faithfulness harness now calls the production `render_secret_positional`, which makes it stronger, not weaker. The assert message still names "app_window.rs positional".
  - **Fix:** reword the message.
- **M9 — The macOS/Windows argv line is never exercised.**
  - **Where:** `src/form/secret_file.rs:509-525`.
  - **Details:** it is compiled out of reach on Linux, because `current_os()` is a cfg constant. `argv_line` is a pure function that no test calls.
  - **Fix:** a unit test of `argv_line` (with and without a sibling flag), plus one `note`-level test that injects the OS.
- **M10 — Process: code landed before R0 GREEN.**
  - **Where:** the spec status line, l.3-6.
  - **Details:** the implementation commit followed a NOT-GREEN round 2 (0C/2I) without the round-3 re-check that round 2 itself asked for. The fold check above closes that question: all of N1–N8 are folded. But the spec still says "No code before R0 is GREEN", and the order is not recorded.
  - **Fix:** add this fold check to `secret-from-file-spec-R0.md` as round 3 and mark the spec GREEN r2. Note in the record that `f357a86` preceded that.

## Checked and found sound

- **`validate_loaded`:**
  - It follows the rule order of §3.5.
  - The `from_utf8` checks are borrows, and `mem::take` + `String::from_utf8` move the one buffer without a copy.
  - Every early return drops the `Zeroizing` buffer, which zeroes its full capacity.
  - `into_string`/`into_bytes` move the buffer.
  - `replace_with` zeroizes before it reassigns.
  - `poll_into_string` zeroizes before it moves.
- **Writeback:** `write_back`/`zeroize_flag_value` zeroize the old composite, `Text`, `Dropdown` and `Path` values on every per-frame writeback, and on row removal in `render_repeating`.
- **Keying:**
  - `bin_name()` equals `cli_name` for all four tabs, so Run's `pending_on_form(sch.cli_name, sub.name)` sees the widgets' keys.
  - A tab or subcommand switch keeps the slot.
  - An answer that arrives off-form blocks only that form, and it is applied when the form is drawn again (test 23).
- **Ordering:** `run_plan` is built after the form renders (`app_window.rs:918`), so a value applied in a frame is the value planned in that frame.
- **Drain:** `on_exit` drains the registry, which cancels every load and drops any unapplied `Read` (test 24).
- **Locks:** a cancelled-but-parked reader is not pending, and it locks only its own Load button (15b, mutation 1).
- **Persistence:** test 17's source grep and `Cargo.toml` assertion work, and eframe has no `persistence` feature.

## Housekeeping

- I deleted the test executables I built in `target/debug/deps` and the `target/x86_64-pc-windows-gnu` and `target/x86_64-apple-darwin` directories.
- These stay on the machine: the rustup targets `x86_64-pc-windows-gnu` and `x86_64-apple-darwin`, the `rust-src` component, and the apt package `gcc-mingw-w64-x86-64`.
