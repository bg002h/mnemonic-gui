# Whole-diff adversarial review: card intake (`6f6209b`)

**Scope.** Commit `6f6209b` ("Cards (any kind)" intake on inspect, repair and
verify-bundle), branch `claude/project-thread-xmm60t`, checked against
`design/SPEC_gui_positional_intake.md` (R0 GREEN) and its round reports
`positional-intake-spec-R0.md` and `positional-intake-spec-R0-r2.md`. I read the
whole diff. I ran the new and touched tests and 13 hand-made mutations
against the pinned release binaries
(`scratchpad/rel/pinned/bin`, `MNEMONIC_BIN` and siblings set). Toolkit facts
were read at tag `mnemonic-toolkit-v0.107.1`. PR #61 facts were read at
`origin/claude/address-of-seed`.

**Verdict: 0 Critical, 2 Important, 8 Minor.**

## What was run

| run | result |
|---|---|
| `card_intake` (12), `card_intake_widget` (5), `card_intake_realcli` (1), `secret_reveal_toggle` (15), `gui_render_emit` (12) | all pass |
| `gui_render_faithfulness` (4, including the new `card_intake_faithfulness_is_non_vacuous`) | all pass |
| `card_intake_realcli` with `MNEMONIC_BIN` set vs unset | it really runs (it failed under mutation M3); unset, it prints `SKIP` |
| `rustfmt --check` on the five new files | clean |

### Mutations (each applied alone, then restored)

| # | mutation | caught by |
|---|---|---|
| M1 | rule 1 (CR/LF) off | `sort_refuses_multi_card_row_without_echo` |
| M2 | rules 1, 2 **and** 3 all off | `sort_refuses_multi_card_row_without_echo` only. **`sorted_public_fields_never_hold_ms1_content` (test 16) still passes** (I1) |
| M3 | `values.insert(0, …)` instead of append | `sort_appends_in_toolkit_merge_order`; `card_intake_realcli` |
| M4 | liveness check off | `sort_refuses_while_bundle_json_is_set` |
| M5 | scalar `--ms1`: `push` instead of filling `rows[0]` | `sort_into_scalar_ms1_fills_row0_never_adds_a_row` |
| M6 | no `forget_rows` on Sort | `sort_moves_the_ms1_widget_and_clears_the_reveal_latch` |
| M7 | no `forget_rows` / latch clear on ✕ | `removing_a_row_drops_the_moved_rows_undo_state` |
| M8 | `unsorted_count` always 0 | three `card_intake` tests (Run gate included) |
| M9 | no `trim_in_place` | `sort_stores_trimmed_original_case_bytes` |
| M10 | `trim_in_place` without the tail zeroize | **nothing** (M1 below) |
| M11 | `Ms1FieldFilled` check off | `sort_refuses_second_ms1_on_inspect_and_repair` |
| M12 | probe not lowercased | two `card_intake` tests |
| M13 | a blank intake row counts as unsorted | `secret_reveal_toggle::cell4a_auto_hide_on_run_dispatch` |

M13 shows that the `cell4a` expectation change (one eye becomes two) does not
hide a regression. The second eye is the blank intake row, and the test still
fails if that blank row blocks Run. The change is honest.

The restore step of my harness kept the original file's old mtime, so cargo
did not rebuild the restored source. I touched the files and re-ran the
baseline (all green). The working tree is clean (`git status` is empty).

## Confirmed sound (no finding)

- **No ms1 on argv, Preview or Copy through the intake.** The schema keeps
  `NO_POSITIONALS`. `assemble_argv` never reads `intake:cards`. `run_blocker`
  covers Run and `copy_commands_with` (`copy.rs:99`), and the Windows copy and
  the "reveals secret" copy both come from that same `CopyState`. The test 18
  ms1 legs assert the planned Linux argv carries no ms1.
- **State.json.** The rows live in `secret_widgets` (`serde(skip)`). The
  exit sweep walks them, and no `tracing` or `Debug` path prints row text
  (`SecretLineEdit` Debug prints only the length; `IntakeRefusal`'s `Display`
  is static text plus a row number, a flag name and a hint).
- **One-card rule against valid cards.** It is applied to the trimmed text.
  Edge Unicode whitespace (tab, NBSP, U+2028, U+0085) is trimmed by
  `str::trim`. Inner whitespace of any kind, glued cards, upper case and
  comma separators all add a second ASCII `1`, so they are refused.
  Nothing outside ASCII lowercases to `m`, `s` or `1`, so no lookalike makes
  `ms1` appear. A BOM or ZWSP prefix (not `White_Space`) fails closed
  (`Ms1NotAtStart` / `UnknownPrefix`). The probe is the toolkit's own
  `s.to_lowercase()` (`repair.rs:111-125` at v0.107.1). Rule 3 is redundant
  given rules 2 and 4, as R0-r2 said. The residual case is I2.
- **Liveness.** `live_targets` uses the conditional's first-rule-wins `find`,
  as `invocation.rs::visibility_of` does, and treats Disabled and Hidden as
  dead. `--bundle-json` is the only producer today.
- **Scalar `--ms1`.** `ms1_filled` counts every non-empty row (a hidden
  `rows[1]` included), so no second hidden `--ms1` row can arise. The slot
  `rows[0]` is replaced only when every row is empty, and the replaced widget
  zeroizes on drop (`Zeroizing`).
- **Moves, copies and `trim_in_place`.** The ms1 widget is moved.
  `classify_row`'s lowercased probe is a transient `Zeroizing` copy, as the
  toolkit rule requires. The planner holds ranges, not text. `trim_in_place`
  is correct by reading: `copy_within`, then zero `[len..old_len]`, then
  `truncate`. Truncation does not reallocate. The original case is kept
  (test 7, M9).
- **egui `TextEditState`.** `IdTypeMap::remove::<TextEditState>` drops the
  persisted entry. Sort forgets `0..n`, ✕ forgets `i..n`, and "+ add" forgets
  the new index. M6 and M7 bite.
- **Merge order.** The assembler emits a repeating flag's `state.values`
  rows in vec order (`invocation.rs:425-428`), so pushing at the end is
  "flags first, then positionals" (toolkit `repair.rs:317-330`). This holds
  when the field was pre-filled: test 1 covers mk1, md1 and verify-bundle ms1
  with an existing row, and the test 18 `repair` merge-order leg checks it
  against the binary (`repair --mk1 B --mk1 A` and `--mk1 A --mk1 B` give
  different stdout). The 2-of-2 verify-bundle leg bites on ms1 order (exit 0
  vs 4).
- **render_emit and the faithfulness gate.** The only changes are additions.
  `form_elements` gains `tab`, a `Raw` line, a `has_card_intake` projection,
  a presence comparison and a non-vacuity test. No existing comparison was
  loosened, and the intake's labels (`card`, `✕`, `Sort into fields`) collide
  with no flag-name presence probe.
- **#61 belt deferral.** It is honest in substance. On master,
  `text_holds_private_key` sees only `?prv` (`secrets.rs:216-220`), so the
  belt cannot work before #61. #61's version adds an `ms1` word-prefix probe
  (`address-of-seed:src/secrets.rs:249-255`). The FOLLOWUP names an owner (the
  second merge) and a test. One wording overstatement is M6 below.

## Critical

None.

## Important

### I1 — Test 16, the spec's net for C1, cannot fail on a C1 regression (false PASS)

- **Where:** `tests/card_intake.rs:299-316`.
- **Failure scenario.** Mutation M2 deletes the whole one-card rule (rules
  1-3), and `sorted_public_fields_never_hold_ms1_content` still passes. Both
  of its batches put the ms1 first: `"{MS_A}\n{MK_A}\n{MD}\n"`, then
  `[MS_A uppercase, MK_A, MD]`. With no rule at all, the multi-card block
  classifies as **Ms1**, because it starts with `ms1`. It then goes into the
  secret `--ms1` field, which is `serde(skip)`, and the persisted JSON never
  sees it.
- **Why it matters.** C1 (R5 in the spec) is a block that starts with a
  PUBLIC card, `mk1…\nms1…`. That routes to `--mk1` and persists. Only test 6
  covers C1 today, and test 6 is a model test of `plan_sort`. Spec §6 test 16
  also asks for the paste to be driven "through kittest". It is egui-free here,
  so the real `Event::Paste` into a singleline `TextEdit` is never exercised,
  and that path is the one the spec's CR/LF rule is premised on.
- **Fix.** Make the first batch `"{MK_A}\n{MS_A}\n{MD}"`, plus a
  space-joined `"{MK_A} {MS_A}"` and a glued uppercase `"{MK_B}{MS_A}"`
  (upper-cased), all with an mk1 FIRST. Drive at least one of them through
  `card_intake_widget::render` with `Event::Paste` in kittest, press Sort,
  then assert on `redact_for_persistence` under `to_ascii_lowercase`. Re-run
  M2 to confirm that the test now fails.

### I2 — A public-first row with a corrupted ms1 separator is sorted into the public `--mk1`/`--md1` in cleartext

- **Where:** `src/form/card_intake.rs:208-211` (rule 2 is the only
  multi-card test that bites on a public-first row; rule 3 cannot fire when
  the row starts `mk1`/`md1`).
- **Failure scenario.** A user on `repair` pastes
  `mk1qpzg… msl0entrsqqq…cj9sxraq34v7f` into one row: two cards, but the
  ms1's `1` was read as `l`. This is a classic OCR, handwriting or worn-plate
  confusion, and `repair` exists for damaged cards. Upper-case OCR gives
  `MSI…`. A fullwidth `１` or a superscript `¹` does the same. The row has
  exactly one ASCII `1` (the mk1's), and no `ms1` substring. It therefore
  classifies as Mk1 and is stored in `state.values` `--mk1`. From there the
  ms1's whole data part (the master secret, with one wrong HRP character)
  is:
  - shown unmasked in the form and in Preview;
  - put on argv when the user presses Run;
  - written to `state.json` at exit. On master nothing redacts a `--mk1` text
    value, and #61's belt would not catch it either: its probe is an
    alphanumeric word starting `ms1`.

  The toolkit then rejects the mk1, but by that point the exposure has
  happened. The spec's premise ("one card has exactly one separator") is true
  only for well-formed cards.
- **Fix (fail-closed, cheap).** For a row that classifies as Mk1 or Md1,
  refuse when any of the following holds:
  - (a) the trimmed row holds a non-ASCII character other than
    whitespace (cards are ASCII; this catches `１` and `¹`);
  - (b) any whitespace- or comma-separated group after the first, lowercased,
    begins with `ms`. This is a 1-in-1024-per-group false positive on a
    display-grouped mk1. The refusal can say "put one card per row; if this is
    one grouped card, remove the spaces";
  - optionally, (c) the row with separators stripped is longer than the
    longest valid card of its kind. This catches the glued `mk1…msl0…`, which
    has no space.

  Add the three cases to test 6 and to the fixed test 16.

## Minor

### M1 — `trim_in_place`'s zeroization is untested

- **Where:** `src/form/card_intake.rs:384-395`.
- **Failure scenario.** Mutation M10 deletes
  `zeroize(&mut self.buf[len..])`, and every test still passes. The trimmed
  length is right, so the bytes left in spare capacity (the shifted card
  bytes and the trailing whitespace) are invisible to the tests. The silent
  no-op on an out-of-range or non-boundary range is also untested, and it
  fails open: it stores the untrimmed text.
- **Fix.** Add a unit test in `card_intake.rs` (`#[cfg(test)]`, where
  `buf` is reachable). After `trim_in_place(2..6)` on `"  abcd  "`, assert
  `buf.as_slice() == b"abcd"` and read the spare capacity
  (`buf.spare_capacity_mut()` up to the old length; `assume_init` is fine
  for `u8` written earlier) to check it is all zero. Make the out-of-range
  branch a `debug_assert!` as well as the early return.

### M2 — The wrong refusal reason for a row with no `1`

- **Where:** `src/form/card_intake.rs:209-210`, `:172-174`.
- **Failure scenario.** Two inputs both get "holds more than one card":
  - a whitespace-only row (non-empty, so it is checked, and it also blocks
    Run);
  - a mistyped card such as `msl0entrs…`.

  The user is told the opposite of the truth, and the most likely real cause
  (a `1` typed as `l`) is hidden.
- **Fix.** Split the reason: `count == 0` becomes `NoSeparator` ("no `1`
  separator: not a card, or a `1` mistyped"), and a whitespace-only row
  becomes "blank row holds spaces; clear it".

### M3 — A stale refusal stays on screen after the rows change

- **Where:** `src/form/card_intake_widget.rs:96-123`.
- **Failure scenario.** Sort refuses "row 2: …". The user then presses ✕ on
  row 1 or edits the rows. The red "Sort refused — row 2" line stays until
  the next successful Sort, and it now names a different row. It carries no
  text, so this is not a leak.
- **Fix.** Remove the refusal from egui temp data on ✕, on "+ add", and when
  any row's response reports `changed()`.

### M4 — Test 18's merge-order leg proves nothing on `inspect`, and verify-bundle has no pre-filled leg against the binary

- **Where:** `tests/card_intake_realcli.rs:118-125`, `:146-206`.
- **Failure scenario.** I measured `inspect --mk1 A --mk1 B --md1 MD`
  against the swapped order: the stdout is byte-identical, exit 0 both. The
  `inspect` leg therefore cannot detect an inserted rather than appended card.
  Only `repair` pins the merge order against the binary. On `verify-bundle`,
  where the order is load-bearing (mk1[i] is cosigner @i), a pre-filled
  `--mk1`/`--ms1` plus sorted cards is pinned only by the model test 1.
- **Fix.** Add a verify-bundle leg: pre-fill `--ms1 MS_A`, sort `MS_C` plus
  the mk1/md1 cards, compare with `verify-bundle --ms1 MS_A -- MS_C …`
  (exit 0), and add the swapped pre-fill (exit 4). Note in the test that
  `inspect`'s leg is an equality check only.

### M5 — Spec §5 and §6 deviations are not declared

- **Where:** commit `6f6209b`, `tests/secret_channels_t2.rs`,
  `tests/secret_channels_t3prime.rs`.
- **Failure scenario.** Spec §5 says T2/T3' "gain cases where `--ms1` is
  filled BY a sort and `--mk1` rows were appended by it". There are none.
  Test 18 covers one channel per form, but not T2b's corpus variants. Spec §6
  test 16 is kittest-driven; here it is not (I1). Neither deviation appears in
  the commit message, the CHANGELOG or a FOLLOWUP.
- **Fix.** Add the T2/T3' cases, or record the deviation (and why test 18
  suffices) in the spec's status or in a FOLLOWUP.

### M6 — The belt FOLLOWUP overstates what #61 detects

- **Where:** `FOLLOWUPS.md:254`.
- **Failure scenario.** It says #61's `text_holds_private_key` "flags any
  `ms1` word" and that the belt "covers an ms1 hand-pasted straight into
  `--mk1` too". #61 (`src/secrets.rs:249-255` on `claude/address-of-seed`)
  splits on non-alphanumerics and tests each word's FIRST three characters.
  It therefore misses:
  - a glued `mk1…ms1…` hand-pasted into `--mk1`;
  - every I2 shape.

  The deferral itself is honest, but a reader may think the belt closes
  hand-paste fully.
- **Fix.** Reword it as "flags a word beginning `ms1`; it does not catch a
  glued `mk1…ms1…` or a corrupted ms1 separator (one-card rule and I2)". If
  the I2 hardening is adopted, consider giving the belt the same probe.

### M7 — Three form snapshots are stale, and no owed item is recorded

- **Where:** `CHANGELOG.md:10`; `tests/gui_form_snapshots.rs:83`.
- **Failure scenario.** The snapshot harness now renders the intake, but
  `mnemonic-inspect.png`, `mnemonic-repair.png` and
  `mnemonic-verify-bundle.png` were not regenerated. CI's `snapshots` job
  (`build.yml:107-170`, `GUI_SNAPSHOTS=1`) will diff on these three forms.
  The CHANGELOG discloses it, but no FOLLOWUP or PR checklist owes the
  re-render before merge.
- **Fix.** Regenerate them on a wgpu-capable runner
  (`UPDATE_SNAPSHOTS=1 GUI_SNAPSHOTS=1 cargo test --test gui_form_snapshots`),
  or record the re-render as a merge blocker.

### M8 — The Preview note and the app-level Run/Copy disabling have no test

- **Where:** `src/app_window.rs:1108-1113`, `:1094-1101`.
- **Failure scenario.** The gate is tested at the model level
  (`run_blocker`, `copy_commands`), but no app-window test checks that Run
  is disabled and the "N unsorted cards …" line is shown while a row holds
  text. `cell4a` covers only the blank-row case (M13). A refactor that
  computed `run_block` before the intake render, or that dropped the note,
  would go unnoticed.
- **Fix.** In `app_on_sub("inspect")`, put a card in the intake and assert:
  - the `Run` node is disabled;
  - the label `1 unsorted card is not part of this command` exists;
  - the Copy buttons are disabled.

## Round 2: scoped re-review of the fold `94c090b`

**Scope.** Two questions: did each round-1 finding get fixed, and did the fold
add a defect? I read the fold diff. I checked the length caps against the
codecs the pinned `mnemonic` v0.107.1 links: `mk-codec` 0.4.1 from crates.io,
and `md-codec` at git rev `cf35d61` (both from the toolkit's `Cargo.lock` at
tag `mnemonic-toolkit-v0.107.1`). I re-ran the tests and 14 new mutations by
the same method. This time every restored file was `utime`-touched, the
baseline was re-run after the mutations, and `git status` is clean apart
from this report.

**Verdict: 0 Critical, 0 Important, 4 Minor.** Every round-1 finding is
fixed, or (M7) recorded as a merge blocker. The fold adds no safety
defect. The new Minors are a residual scoped too narrowly, three
fail-closed false refusals, a length boundary no test pins, and one
overstated claim in the commit message.

### Baseline

| run | result |
|---|---|
| `card_intake` (14), `card_intake_realcli` (1), `card_intake_widget` (7), `gui_render_emit` (15), `gui_render_faithfulness` (4), `secret_reveal_toggle` (13) | all pass |
| lib `form::card_intake::tests` (2) | pass |

### Per-finding check

| finding | fixed? | evidence |
|---|---|---|
| I1 | yes | Test 16 now uses public-first rows only, plus a kittest `Event::Paste` test. With rules 1-3 **and** rule 5 removed (R13), both fail. See N4 for the claim in the commit message. |
| I2 | yes, with a residual | Rule 5 (`card_intake.rs` `public_row_checks`). R1, R2, R3 and R12 each bite. The caps are right (below). The residual is honest, but narrower than the real gap (N1). |
| M1 | yes | `trim_in_place` returns `#[must_use] bool`, and every range is checked before anything moves. A lib test reads the vacated tail through the raw pointer. R11 (no tail zeroize) bites. |
| M2 | yes | `NoSeparator` reason added. Whitespace-only rows are blank for both `plan_sort` and `unsorted_count`. R6 bites. |
| M3 | yes | `show_with_id` returns `changed`, and the refusal clears on edit, ✕ or "+ add". R7 (edit) and R8 (✕ / add) bite. |
| M4 | yes | Test 18 gains a pre-filled verify-bundle `--ms1` leg. The oracle confirms exit 0 vs 4, so an insert in place of an append is caught. R14 bites (an earlier leg may catch it first). |
| M5 | yes, by record | FOLLOWUP `card-intake-t2-t3prime-sorted-cases`, plus `sorted_state_plans_exactly_like_the_typed_state` on linux, macos and windows. |
| M6 | yes | The belt FOLLOWUP now states #61's word-prefix probe and what it misses. |
| M7 | recorded | FOLLOWUP `card-intake-form-snapshots-rerender`, marked as a merge blocker. Still open, as it should be. |
| M8 | yes | `unsorted_intake_card_disables_run_and_copy_and_notes_preview` on the real app window. R9 (the `run_blocker` clause off) bites, and so does `preview_and_copy_never_read_the_intake`. |

### The length caps against the codecs

- **mk1: 111 is right.**
  - `mk-codec` 0.4.1 `string_layer/bch.rs:117-121`: `bch_code_for_length`
    accepts a data part of 14..=93 (regular) or 96..=108 (long). The max is
    therefore 3 + 108 = 111.
  - The fixture's first chunks are exactly 111.
- **md1: 96 is right.**
  - `md-codec` `cf35d61` `codex32.rs:20-33`: `REGULAR_CODE_SYMBOLS_MAX` is
    80 + 13 = 93. Strings over it are refused by `unwrap_string`
    (`:174`) and by `chunk::decode_with_correction` (`:541`). md1 has no
    long code at this rev.
  - The max is 3 + 93 = 96.
- **What is counted.** The cap counts characters other than separators.
  md-codec skips `is_whitespace()` and `-`. The GUI also skips `,`; no valid
  card contains a comma, so this can only loosen the cap, never refuse a
  valid card.

### Can rule 5 refuse a valid card?

An ungrouped, valid card in either case is never refused: it is ASCII, has
one group, and is within the cap. These are the fail-closed false refusals
(N2):

- **(b) grouped cards.** A later group starting `ms` is refused by design.
  The code says "about once in 1024 groups". Per card, that is about
  27/1024 ≈ 2.6% for a 111-character mk1 in groups of 4 (28 groups), and
  about 2% for a max-length md1. A valid card that starts `mk1 ms…` (HRP as
  its own group) is refused the same way. The refusal says how to fix it
  (remove the spaces). The test's grouped fixture card has no such group
  (checked), so its acceptance check really runs.
- **(a) NBSP grouping.** An md1 grouped with NBSP (from a PDF or HTML copy)
  is refused as "not plain ASCII". md-codec would accept it (it skips
  `is_whitespace()`), and so would a typed `--md1`. The test pins this as
  intended fail-closed behaviour.
- **(c) indel repair input.** A max-length chunk with ONE inserted character
  (112 / 97) is a normal `repair --max-indel` input; the toolkit's indel
  path covers mk1 and md1. It is refused as "longer than any card of its
  kind; put one card per row". The fixture's 111-character chunks are
  max-length, so this is not rare. The toolkit positional would accept it.
  This is a new §2.2 divergence that the spec does not name.

### Is the residual honest, and is it the only bypass left?

The honest part: the residual needs a damaged `1` on the ms1, and the
toolkit then rejects the public card. It is still too narrow in two ways
(N1):

- **mk1 is affected too, not only md1.** mk-codec 0.4.1 splits the stream
  into fixed 53-byte fragments (`string_layer/chunk.rs:72-84`), so the LAST
  chunk carries the remainder (1..53 bytes). With an 8-symbol chunked
  header and a 13-symbol checksum, a last chunk can be about 3 + 8 + 2 + 13
  = 26 characters. Such a chunk glued to a 48-character `msl0…` ms1 is 74,
  under 111.
- **"Glued, with no space" is not the only join.** Rule (b) splits on
  whitespace, `,` and `-`, then tests `starts_with("ms")`. A group that
  starts with any other punctuation passes, for example:
  - `md1…;msl0…`, `md1…|msl0…`, `md1… (msl0…)`;
  - a JSON-style `"md1…", "msl0…"`, whose second group is `"msl0…"`.

  The length cap is then the only check left, which is the same bound as
  the glued case.

The space-joined case needs two damaged characters (`ms` and `1`), because
an intact `1` trips rule 2. That is the only other shape I found, and it is
also bounded by the cap.

### Mutations (round 2)

| # | mutation | caught by |
|---|---|---|
| R1 | (a) ASCII check off | `sort_refuses_public_row_hiding_a_damaged_ms1`, test 16 |
| R2 | (b) `ms` group check off | `sort_refuses_public_row_hiding_a_damaged_ms1` |
| R3 | (c) length cap off | `sort_refuses_public_row_hiding_a_damaged_ms1`, test 16 |
| R4 | cap test `> max + 4` | **nothing** (N3) |
| R5 | `MD1_MAX_CHARS` 96 → 95 | `sort_refuses_public_row_hiding_a_damaged_ms1` |
| R6 | whitespace-only row not blank again | `empty_rows_are_ignored` |
| R7 | refusal kept on edit | `a_stale_refusal_clears_when_the_rows_change` |
| R8 | refusal kept on ✕ / add | `a_stale_refusal_clears_when_the_rows_change` |
| R9 | `run_blocker` intake clause off | `unsorted_intake_card_disables_run_and_copy_and_notes_preview`, `preview_and_copy_never_read_the_intake` |
| R10 | rules 1-3 off (rule 5 kept) | test 6 and the damaged-ms1 test; **test 16 and the kittest paste test pass** (N4) |
| R11 | no tail zeroize | `trim_in_place_zeroizes_the_vacated_tail` |
| R12 | rule 5 off (rules 1-3 kept) | the damaged-ms1 test, test 16 |
| R13 | rules 1-3 **and** rule 5 off | test 6, the damaged-ms1 test, test 16, the kittest paste test |
| R14 | verify-bundle `--ms1` insert(0) | `card_intake_realcli` |

### Round 2 Minor

#### N1 — The residual FOLLOWUP is scoped narrower than the real gap

- **Where:** `FOLLOWUPS.md` `card-intake-glued-short-public-ms1-residual`;
  `src/form/card_intake.rs` `is_group_separator` / `public_row_checks` (b).
- **Failure scenario.** Either of these is sorted into the cleartext public
  field and persisted:
  - a short final mk1 chunk (about 26+ characters) glued to `msl0…`;
  - `"md1…", "msl0…"` pasted from a JSON-like list.

  The FOLLOWUP names only "a short md1 glued, with no space".
- **Fix.**
  - Make rule (b) split groups on any character that is not ASCII
    alphanumeric. Valid card groups are pure alphanumeric, so this refuses
    no additional valid card, and it closes every punctuation join. The
    residual is then only the truly glued shape.
  - Widen the FOLLOWUP to "a short md1, or a short final mk1 chunk, glued to
    an ms1 whose `1` is damaged".
  - The FOLLOWUP's BCH-check fix remains the real closure.

#### N2 — Fail-closed false refusals, with misleading messages, undeclared in the spec

- **Where:** `src/form/card_intake.rs` `public_row_checks`; spec §2.2.
- **Failure scenario.** Three valid inputs are refused (see "Can rule 5
  refuse a valid card?" above):
  - about 2-3% of grouped max-length cards (b);
  - NBSP-grouped cards, which the codec accepts (a);
  - a max-length chunk with one insertion, which `repair --max-indel`
    exists to fix (c).

  The user is told "put one card per row" or "a fullwidth `1`?" in cases
  where neither applies. Nothing leaks, and typing the card into the field
  still works.
- **Fix.**
  - Add the three cases to the spec's §2.2 table as deliberate divergences.
  - Extend the `TooLong` and `NotAscii` messages: "…or, for a damaged card
    to repair, type it into `--mk1`/`--md1` directly"; "…a non-breaking
    space? use plain spaces".
  - Correct the code comment's "once in 1024 groups" to state the per-card
    rate.

#### N3 — No test pins the cap boundary

- **Where:** `tests/card_intake.rs`
  `sort_refuses_public_row_hiding_a_damaged_ms1`.
- **Failure scenario.** R4 (`> max + 4`) survives. The over-length cases
  are 129 and 101 characters long, and the only at-cap case is the 111-char
  fixture, which must pass. A cap that drifts upward by a few characters
  widens the N1 residual unnoticed.
- **Fix.** Add a 112-character mk1 row and a 97-character md1 row, each
  refused, beside the 111/96 rows that must sort.

#### N4 — The commit message's mutation claim no longer holds

- **Where:** commit `94c090b` message ("Both fail with rules 1-3 removed
  (checked, then restored)").
- **Failure scenario.** With rule 5 in place, R10 (rules 1-3 off) leaves
  test 16 and `pasted_public_first_block_never_reaches_a_public_field`
  green, because rule 5 refuses those rows. They fail only when rules 1-3
  and rule 5 are both off (R13). The tests still have teeth as a guard on
  the union of the two layers, and test 6 still pins rules 1-3 alone. A
  reader of the claim, though, would think test 16 pins rules 1-3.
- **Fix.** Reword the claim (and test 16's doc comment) as "fail with the
  one-card rule and rule 5 both removed; test 6 pins rules 1-3 on their
  own". No code change.
