# R0 round 2 (scoped fold check): SPEC_gui_positional_intake.md

**Scope.** The fold commit is `1cc9d68`, which cites code at `ab23bf7`. I checked two things: whether each
round-1 finding (C1, I1-I3, M1-M7) is fixed, and whether the fold itself introduced a new defect. I did
not re-audit what round 1 confirmed. Toolkit citations are at `mnemonic-toolkit-v0.107.1`.

**Verdict: GREEN — 0 Critical, 0 Important, 4 Minor (new, introduced by the fold).**

## Per-finding check

| finding | fixed? | evidence |
|---|---|---|
| C1 | yes | §2's one-card rule is applied to the trimmed text `t`. The batch is refused on CR/LF, on any count of `1` other than exactly one, or on `ms1` anywhere but offset 0. The data charset has no `1`, so a single card, grouped or not, has exactly one separator. Every multi-card shape fails: newline-, space- or comma-joined rows, and glued `mk1…ms1…`. Rule 3 is redundant given rule 2, but harmless. The belt (§3) is correctly deferred to #61: on #61 `refuse_private_key_in_public_field` reads `state.values` Text for listed fields, so `--mk1`/`--md1` entries take effect. #61's WIF-shape probe skips bech32-shaped words, so valid mk1/md1 cards in either case do not false-positive. Tests 6 and 16 cover it. |
| I1 | yes | §2 "targets must be live" plus §7. Disabling comes only from `--bundle-json` (`conditional.rs:419-422`). `three_way_card_at_least_one` only sets Required (`:982-984`), so inspect/repair are never blocked by mistake. The `any_card → --bundle-json Disabled` push (`:429-430`) is harmless after a sort. Test 8 covers it. |
| I2 | yes | The scalar rule is now stated: write `rows[0]` only if `is_empty()`, never push, refuse on whitespace or a second ms1, and `ms1_already` = non-empty rows. Test 10 covers it. (One sub-point is open, see N2.) |
| I3 | yes | Classification uses a lowercased copy; storage is the trimmed text in its original case. It cites `src/repair.rs:105-110`, and the edge-whitespace divergence is named in §2.2. Test 7 covers it. |
| M1 | yes | §1.1 table, R1 and OQ-4 now cite F-352 and its wider scope (verify-bundle and xpub-search give no advisory). `repair` exiting 0 on a valid card is corrected. |
| M2 | yes | The §2.2 table is correct. `src/repair.rs:364-373` is the post-merge strip (verified). Test 18 uses unbroken fixtures. |
| M3 | yes | §8 is rewritten, and the plan is to build on #61. |
| M4 | yes | Spot-checked at `ab23bf7`. These are all correct: `run_blocker` (`conditional.rs:1262`), its use at `app_window.rs:1018` and `:1090-1108`, `PRIVATE_KEY_CONTENT_FIELDS` `secrets.rs:199`, `zeroize_form_state` `:349`, schema entries `:4615`, `:4803`, `:4812`, `:4839`, and the secret-positional loop `app_window.rs:813-815`. |
| M5 | yes | Rows are rendered with `SecretLineEdit::show` directly. |
| M6 | yes | `run_blocker(cli, sub, state) -> Option<&'static str>` fits the intake check as-is. "Unsorted" is defined as `!is_empty()`. `clear_revealed_field` is called on Sort. Test 11 covers it. |
| M7 | yes | The near-vacuous test is replaced by test 16. Test 18 gains the pre-filled `--mk1`, uppercase and verify-bundle ms1-order cases. |

## New Minors (introduced by the fold)

- **N1 — `plan_sort(…, targets_live: bool, …)` is the wrong shape.** Which targets are live depends on
  which kinds the batch holds, and the caller only learns that by classifying. Today all three fields
  disable together, so a single bool happens to work, but it bakes in that coincidence. Fix: pass
  per-kind liveness (for example `live: [bool; 3]` for ms1/mk1/md1), and let `plan_sort` refuse only
  for a kind that the batch actually routes to a dead target.
- **N2 — "the moved widget's buffer is set to `t` in place" needs an API that does not exist.**
  `SecretLineEdit` exposes only `new`, `from_text`, `as_string`, `is_empty` and `zeroize`
  (`src/form/secret_model.rs`). Fix: say so in the spec. Either add a zeroizing `set_text`, or
  replace the widget with `from_text(&t)` and zeroize the original. Also note that moving the
  object does not move egui's per-Id TextEdit memory: the undo ring stays with the intake row's
  auto-Id, so a later intake row at the same index can Ctrl+Z the old text back. This is the residue
  class already documented as `gui-secret-buffer-allocator-residue`, not a new leak. It is masked and
  never persisted, but the spec's "zeroized and removed" should not imply otherwise. Clearing the
  TextEdit state for those Ids on Sort would close it.
- **N3 — Test 16's probe should be case-insensitive.** Assert that no persisted value contains `ms1`
  under `to_ascii_lowercase`, so an uppercase `MS1` regression is caught too. Add one glued uppercase
  case (`MK1…MS1…`) to test 6.
- **N4 — Test 8's "Hidden target" case has no real producer.** No conditional hides these fields
  today, so the case needs a synthetic visibility. Say so in the test, so it is not read as a live
  path, or drop it in favour of N1's per-kind unit cases.

None of these blocks implementation. N1 and N2 should be folded into the spec text before the
implementer starts. No re-review is needed for that fold, because it changes wording and an API name
only.
