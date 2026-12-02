# Scoped re-review of fold ab23bf7 (file-picker whole-diff review, 541cf45)

Scope: did I1, I2 and M1-M8 get fixed, and did the fold add a defect. Read-only apart from this file.

## What I ran
- `cargo metadata --locked`: ok. `cargo build --locked`: ok.
- `Cargo.lock` against f901421: 26 added lines, 0 removed, so the lock is additive only. M6 is done.
- `cargo test --locked --test path_picker_browse --test repeating_rows --test gui_render_faithfulness` with the four pinned binaries in `*_BIN`: 13, 10 and 3 passed. `pinned_help_agrees_with_every_path_dialog` ran, not skipped.
- Mutation: `browse_busy = false` makes `rows_cannot_move_while_a_dialog_is_open` fail, as intended.
- Mutation: disabling the `forget` calls on removal fails no test (see M-a).

## Findings status
- I1: fixed. `mk vectors --out` is `Directory`, with the pinned help text. EXPECTED row is D.
- I2: fixed. "+ add" and ✕ are disabled while any row of the flag has a waiting dialog (`src/form/widget.rs:290-305`, `318`, `371`). I found no other path that moves a row. `state.values` is mutated only by add and remove (`widget.rs` ~330, ~382). Subcommand switch is safe because the Browse state is keyed by subcommand. There is no reset or load path after startup. The startup persistence `retain` (`src/persistence.rs:421`) runs before any dialog can exist.
- M1: fixed (`request_repaint` after the write).
- M2: fixed, see M-b.
- M3: fixed. The note is keyed to the refused text, cleared on edit and on the next click, and `not_utf8_note_clears_on_edit_and_on_next_pick` covers it.
- M4, M8: filed as FOLLOWUPS notes. The hover text now says "If no dialog opens, type the path." The toolkit companion is still owed, as the commit says.
- M5, M6, M7: fixed.

## Critical
None.

## Important
None.

## Minor

### M-a. The forget-on-remove test cannot fail
- Where: `tests/path_picker_browse.rs`, `removing_a_row_forgets_the_moved_rows_browse_state`. The `forget` calls it targets are in `src/form/widget.rs`, in the `if is_path` block after `state.values.remove(i)`.
- Failure scenario: replacing that block's condition with `false && is_path` leaves all 13 tests passing. Disabling ✕ while a dialog is open already prevents the case. The `forget` call is therefore defense in depth, and the test does not exercise it.
- Effect: none today. A regression that removed the `forget` calls would go unnoticed, but it would also be unreachable. Either drop the test's claim or reach the `forget` path directly, for example by seeding an answered slot in the moved row's position.

### M-b. M2 edge cases
- Where: `src/form/path_picker.rs`, the `still_asked` check in `browse_button`.
- Field empty at the click: the answer applies if the field is still empty. That is correct.
- Field typed and then restored to the same text: the answer applies. That is correct, since the text is the same.
- Flag hidden and shown again: the slot lives in egui temp data and is polled only when the field is drawn. An answer that arrives while the field is hidden applies when it is next drawn, if the text is unchanged. A flag that stays hidden keeps its `Waiting` or `Answered` slot. This is harmless for a scalar flag. For a repeating flag the stale waiting slot is cleared by `forget` on the next "+ add" at that position, but it blocks "+ add" and ✕ while its row is still counted in `n_rows`. A hidden flag has no buttons, so nothing is blocked while it is hidden. I could not make it strand the UI.
- A dropped answer gives no feedback. The user sees nothing, and the Browse button re-enables. This is acceptable and was the reviewer's own proposed fix.

### M-c. Directory check has a blind spot (not a false PASS today)
- Where: `tests/path_picker_browse.rs`, `pinned_help_agrees_with_every_path_dialog`.
- The rule is: the value name is `<DIR>`, or the first sentence of the help contains "director". It matched all 63 flags against the pinned binaries, so the directory/file split is sound for today's pins.
- Gap: a Save flag whose pinned help says only "output location" or "path" would pass although it writes a directory. The rule can only demand that a Directory flag say so. It cannot find a directory flag that does not say so.
- A skip when any `_BIN` is unset prints `PINNED-HELP-SKIP` and returns green. That is deliberate and matches the other real-binary tests. It is a false PASS only if CI fails to set the variables. I did not verify CI's `schema-mirror` job env.

## Counts
0 Critical / 0 Important / 3 Minor.
