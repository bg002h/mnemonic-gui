# FIX seed-visible (gui): a typed seed is always shown; passphrase fields unchanged

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-12-09. Track: small. Class: A (holder-visible behaviour and text, §11).
Base: mnemonic-gui `origin/master` 35a0762. Toolkit (GUI manual) citations: mnemonic-toolkit `origin/master` 3484cc22.
Source: Brian 2026-12-09, verbatim: "A user must be able to see a seed they type anywhere and everywhere. Otherwise
they will make a mistake." Coordinator rulings, S1-S3 added 2026-12-09, provisional pending Brian (coordinator `memory/seed-input-always-visible-1209.md`): Q1 the ms
hashlock phrase counts (shown); Q2 a pasted xprv counts (shown); Q6 (superseded by S3) a hide toggle may stay; S3 removes it. Passphrase fields are not covered and stay
exactly as they are. Recon: coordinator `agent-reports/recon-seed-visible-1209.md` §A rows 7-9, §E, §F.


**Status: no open product points.** S1-S3 are ruled by the coordinator (provisional, on Brian's MORNING LIST; §3). The whole
document is decided and the build may start.

## 1. What a holder sees today (35a0762)

Every secret-class input in the GUI is an egui password field (dots) on load. Seed fields and passphrase fields use the
same widget, so a typed BIP-39 phrase, an ms1 card or a share is masked exactly like a passphrase. The reveal eye
(v0.57.0) unmasks one field only while it is held (pointer) or latched (keyboard/AccessKit), and re-masks on blur,
window-focus loss, Run and tab/subcommand switch. Fields that mask a private key by content (a pasted xprv or WIF in a public
field) mask without an eye.

## 2. Sites (re-measured at 35a0762 by `git grep -n '\.password(' -- src`: 6 sites, 7 lines)

The recon listed 3 (H1-H3). The grep finds 3 more (H4-H6); all of them can mask a typed seed or key.

| Hide point | Line @35a0762 | What it masks | Callers |
|---|---|---|---|
| H1 `SecretLineEdit::show_inner` | `src/form/secret_widget.rs:272` `.password(!reveal)` | every value-bearing secret flag (27 seed flags, 18 passphrase flags; below), secret positionals, the `stdin_secret` multi-line field (mt, me), card-intake rows | `widget.rs:123` (scalar flag), `:176` (repeating rows), `:325` (secret positional), `stdin_field.rs:60`, `card_intake_widget.rs:116` |
| H2 slot value | `src/form/slot_editor.rs:133` `.password(!reveal)` when `row.subkey.is_secret_bearing()` (`:115`) | `@N.phrase`, `seedqr`, `entropy`, `ms1`, `xprv`, `wif` | slot editor (mnemonic tab) |
| H3 md positional | `src/app_window.rs:978` `.password(masked)` | a private key (xprv, ms1, WIF shape: `secrets.rs:249` `text_holds_private_key`) pasted into `md decompose` `descriptors` | app window positional row |
| H4 Text flag by content | `src/form/widget.rs:661` `.password(is_secret_value && !reveal)` | a plain Text flag whose value is `<secret node>=...` (`restore --from ms1=...`) or holds a private key in a `PRIVATE_KEY_CONTENT_FIELDS` field (`md descriptor --key`, `md shape-key --descriptor`, xpub-search fields) | `widget::render` Text arm |
| H5 composite value | `src/form/widget.rs:846` `.password(is_secret_node && !reveal)` | the value cell of `--from <node>=` / `--share phrase=` when the node is in `SECRET_NODE_TYPES_ARGV` (phrase, entropy, xprv, wif, ms1, bip38, electrum-phrase, seedqr, minikey) | `widget::render` NodeValueComposite arm |
| H6 tree key | `src/form/tree_form.rs:717`, `:741` `.password(key_is_xprv)` / `.password(k_is_xprv)` | an xprv-shaped key in the build-descriptor tree `pk`/`pkh` key and `multi` key rows | tree form |

Census of value-bearing secret flags (SV-12 / SV-P1 print it; `flag_is_secret && FlagKind::Text` over
`render_emit::all_forms()`): 27 seed flags (`mnemonic` `--ms1` on verify-bundle, repair, inspect, import-wallet and
four xpub-search verbs; `--phrase` on four xpub-search verbs; `--digits` on seedqr-decode; `--share` on slip39-combine
and ms-shares-combine; `ms` `--phrase` on encode, verify, derive, split; `--hex` on encode, derive, split, hashlock;
`--ms1` on repair; `--hashlock-phrase` on hashlock; and `mnemonic --secret` on nostr and silent-payment, ruled shown by S1), 18 passphrase flags
(`--passphrase`, `--bip38-passphrase`, `--decrypt-password`).

## 3. Product points (ruled; no open point)

The three points the first draft stopped on are ruled by the coordinator on 2026-12-09 (provisional, on Brian's MORNING
LIST; they bind this document; coordinator `memory/seed-input-always-visible-1209.md`). Each ruling and what it does here:

- **S1 — WIF, Casascius minikey, BIP-38 and the mixed `mnemonic --secret` field are SHOWN like an xprv** (no
  content-dependent masking). So H2 `@N.wif`, H3/H4 a WIF-shaped key in a public field, H5 `wif=`, `minikey=`, `bip38=`,
  and the two `--secret` flags (`mnemonic nostr`, `mnemonic silent-payment`) draw plain text. `--secret` does not switch by
  content: it is one always-plain field. A WIF pasted into a public field is still never saved and still refuses Run with
  `private-key-in-public-field` (only the masking goes). Rows: SV-13, SV-14; SV-12 now covers the `--secret` flags (27 seed
  flags). Tests: `t5_secret_composite_minikey_renders_as_password_field`, `aos_cosigner_widget_renders_a_private_key_masked`
  (WIF case), §5.
- **S2 — the `mt` input field (a transaction or an `mt1` string) is SHOWN**, the same widget and text as `me`. The stdin
  field's hover text (T1) is one text for both tabs. Row: SV-15. Test: `the_stdin_field_is_a_masked_password_input` (§5).
- **S3 — seed fields have NO eye toggle** (always visible; no hide option). Passphrase fields keep masking and their eye
  exactly as today. So the reveal eye, its hover text, its latch and its ` [reveal]` render marker exist for passphrase
  fields only. Row: SV-16. Tests: the S3 set of §5; the tutorial harness (§5); the manual's reveal section and the
  `.gui` renders (§8).

## 4. Spec delta

### 4.1 Rules (decided)

- R1. A field where the holder types or pastes a seed shows the typed text on load and while typing: its AccessKit
  role is `TextInput` (single line) or `MultilineTextInput` (the stdin field), never `PasswordInput`, and its value is
  the typed text. Seed fields are: the 27 seed flags of §2 (the 25 plus the 2 `mnemonic --secret`); every secret
  positional (`PositionalArgSchema.secret`, the ms tab: ms1 cards and shares); the card-intake rows; the `me` and `mt`
  stdin fields; slot values `@N.phrase`, `seedqr`, `entropy`, `ms1`, `xprv`, `wif`; composite values `phrase=`,
  `entropy=`, `ms1=`, `xprv=`, `electrum-phrase=`, `seedqr=`, `wif=`, `minikey=`, `bip38=`; a Text flag whose value is one of
  those nodes (`restore --from ms1=...`); a pasted xprv, ms1 or WIF in a public field (H3, H4); an xprv-shaped tree key (H6).
- R2. Passphrase fields are unchanged: `--passphrase` (all verbs, all tabs), `--bip38-passphrase`,
  `--decrypt-password` stay `PasswordInput` on load with today's reveal eye, hold/latch and auto-hide.
- R3. Nothing else changes for a seed field: never persisted, undo history scrubbed every frame, paste-warn modal,
  "Load from file...", off-Linux read-only and cleared, argv mask (`••••`) in the run-confirm modal, the `argv:`
  echo and the copy-command text, the copy buttons' "reveals secret" labels, output masking, on-exit zeroize, and the
  `private-key-in-public-field` refusal at Run.
- R4 (technical, the builder's): the masking decision moves from "is secret" to "is a passphrase". One predicate in
  `src/secrets.rs` names the passphrase-class flags (the three of R2); `SecretLineEdit`'s show functions take the
  decision from their caller; H2-H6 stop masking seed, xprv and WIF content. A prototype of exactly this (passphrase test
  by flag name inside H1; H2-H6 plain; eye kept) passed the 15 rows SV-1..SV-12 and SV-P1..SV-P3 as they stood before the
  rulings (`proto2-sv.log`); SV-13..SV-16 were added with the rulings and were run RED on master only (§6), with no prototype.
- R5 (S3). A seed field draws no reveal eye: no button, no hover text, no latch, no ` [reveal]` render marker.
  `render_emit::flag_has_reveal_eye` and the slot, composite, positional, card-intake and stdin-field equivalents are true
  for passphrase fields only. The reveal latch, the single-revealed-field rule and the auto-hide triggers stay as they are,
  for passphrase fields. Every test that drives an eye drives a passphrase field (`mnemonic convert`'s `--passphrase` and
  `--bip38-passphrase`; `mnemonic bundle --passphrase`).

### 4.2 Holder-visible texts in this repo

- T1 (`src/form/stdin_field.rs:63-64`, the stdin field's hover text, shared by the `me` and `mt` tabs). The source splits the
  string with a Rust `\` continuation, so the old text is the two source lines (each matches once, `grep -c -x -F`, after removing the 6-space markdown indent: 1/1). Old:

              "The verb reads this from stdin when no --in file is named. It is masked, never saved, \
               and never on the command line.",

  New (decided, both tabs; the same two-line shape, the runtime string is below):

              "The verb reads this from stdin when no --in file is named. It shows what you type, is \
               never saved, and is never on the command line.",

  Runtime text, old: `The verb reads this from stdin when no --in file is named. It is masked, never saved, and never on the command line.`
  New: `The verb reads this from stdin when no --in file is named. It shows what you type, is never saved, and is never on the command line.`

- T2 (`src/form/render_emit.rs`, the structural form render). Old (every secret row, flag, composite and positional):
  `-> <masked> [reveal]` then `[load]` where the row has the Load button. New for a seed row (R1, S1): `-> <shown>` and no
  ` [reveal]`; ` [load]` is unchanged. Passphrase rows keep `-> <masked> [reveal] [load]` (`MASKED`, `:39`). The `(secret)`
  marker stays on both (the value is still never saved). Examples, old -> new:

      --ms1  text  (required, secret) -> <masked> [reveal] [load]  ->  --ms1  text  (required, secret) -> <shown> [load]
      ms1  positional  (secret) -> <masked> [reveal] [load]  ->  ms1  positional  (secret) -> <shown> [load]
      --share  composite[phrase]  (required, secret, repeating) -> <masked> [reveal]  ->  --share  composite[phrase]  (required, secret, repeating) -> <shown>
      --passphrase  text  (secret) -> <masked> [reveal] [load]  (unchanged)

  `[ stdin field ]` (a `Raw` row) is unchanged. The `reveal_marker` rules (`render_emit.rs:675-679`, `:806`) become "a
  passphrase row"; `ControlClass::Secret` (`:389`) is predicted only for passphrase rows; seed rows predict `TextInput`.
  The toolkit's `verify-examples-gui.sh` secret-hygiene grep must accept `<shown>` (§8).
- T3 (`src/form/secret_widget.rs:166`, the eye's hover text "Hold to reveal (masked by default; keyboard/AT: click to
  latch)"): unchanged, on passphrase fields. Seed fields draw no eye, so no hover text (R5).
- T4 (`CHANGELOG.md`, a new `## Unreleased` section above `## mnemonic-gui [0.70.0]`, `:6`):

      ## Unreleased

      - **Typed seeds are shown** (Brian 2026-12-09: "A user must be able to see a seed they type anywhere and everywhere. Otherwise they will make a mistake."). Every field where you type or paste a seed shows what you type: BIP-39 words, an `ms1` card or share, entropy hex, a SeedQR digit string, the `ms hashlock` phrase or preimage, a WIF, a minikey, a BIP-38 string, the `--secret` field of `mnemonic nostr` and `silent-payment`, the `me` and `mt` stdin fields, and an xprv or WIF pasted into a public field or a tree key. Seed fields have no reveal button. Passphrase fields (`--passphrase`, `--bip38-passphrase`, `--decrypt-password`) stay masked with the hold-to-reveal eye. Nothing else changes: a seed is still never saved, never on the command line on Linux, never shown in the run-confirm modal, the `argv:` echo or a copied command, and is wiped on exit; a private key pasted into a public field still refuses Run.

- T5 (`src/schema/md.rs`, three field help texts, shown as the label hover `ui.label(flag.name).on_hover_text(flag.help)`,
  `widget.rs:624`). Each says a pasted xprv "is masked and never persisted"; after R1/S1 it is drawn as typed. Three exact
  one-line replacements; each old line matches once (`grep -c -x -F`: 1/1/1 at 35a0762). "refuses Run" is true for all
  three (`refuse_private_key_in_public_field`, `src/form/channels/mod.rs:1182-1219`, covers `md shape-key --descriptor`,
  `md descriptor --key` and the `positional:descriptors` field of `md decompose`; `tests/part_b_forms.rs:347-351` pins it):

  - `md shape-key --descriptor` (`:826-827`). Old: `           is masked and never persisted). Mutually exclusive with phrases.",`
    New: `           is shown as typed, never saved, and refuses Run). Mutually exclusive with phrases.",`
  - `md descriptor --key` (`:869-870`). Old: `               keys only (a pasted xprv is masked and never persisted).",`
    New: `               keys only (a pasted xprv is shown as typed, never saved, and refuses Run).",`
  - `md decompose` positional `descriptors` (`:1121-1122`). Old: `           xprv is masked and never persisted). Mutually exclusive with --in.",`
    New: `           xprv is shown as typed, never saved, and refuses Run). Mutually exclusive with --in.",`

- T6 (`design/DESIGN_secret_channels_and_new_forms.md:890`, the `*` paragraph "One divergence across B2-B4", which says the
  classifier "should mask and redact these Text/positional values"; cited by `secrets.rs:192` and `app_window.rs:971`). The
  builder adds one line directly under that paragraph (blank line between):

      > Superseded 2026-12-09 for the masking half by `design/FIX_seed_visible.md` (a typed or pasted seed, xprv or WIF is shown as typed, everywhere; it is still never saved and still refuses Run). The "never persisted" and "refuse at Run" parts stand.

- Code comments that state the old rule (`secret_widget.rs:1-14`, `:46-66`, `:145`, `:254-256`;
  `stdin_field.rs:1-5`; `render_emit.rs:20-24`, `:670-674`, `:804-805`; `widget.rs:636-643`, `:800-815`;
  `tree_form.rs:713-716`, `:737-738`; `app_window.rs:971-972`, `:1042-1043`; `src/form/channels/copy.rs:72`;
  `src/form/channels/mod.rs:1176`; `secrets.rs:192-195`; `tests/part_b_forms.rs:8` (the doc comment "a pasted xprv is masked
  and never persisted"); `tests/ui_harness/mod.rs:494-497`) are rewritten by the builder (not holder-visible).
  `README.md:44-51` stays: it is release history, and `:50` (the v0.67.0 entry, "a masked stdin field") records what that
  release did, so it is not rewritten; the rest of the range is about masked OUTPUT (recon §E).

## 5. Tests that change

Found by running the whole suite on master and on the R4 prototype (`cargo +stable nextest run --locked`, wrapped,
`XDG_CONFIG_HOME` empty, logs `/scratch/cache/fix-seed-visible-1209/{master,proto}-all.log`): master 1110 pass / 17
fail, prototype 1085 / 42. The 11 SV rows fail on master only; 6 fail on both only because `*_BIN` was unset
(`b_real_every_new_form_runs_at_exit_zero`, two `t2_*`, `t3prime_*`, `t6_*`, `t9_*`: with `*_BIN` set to the pinned
versions in `~/.cargo/bin` all 6 pass on both, `env6-{master,proto}.log`). 42 - 6 = 36 change (list A). The prototype
predates the rulings and left the render emit and the tutorial harness alone, so lists B and C were found afterwards by
`git grep` (not by a run); the build's whole-suite run (G2) is the check on all three lists.

Each test changes from "seed field is `PasswordInput`" to R1 (`TextInput`, typed value shown), or, for paste/focus
helpers, from focusing the `PasswordInput` to focusing the `TextInput`. Every test that drives an eye now drives a
passphrase field (R5).

### A. The 36 measured

- `card_intake_widget`: `a_stale_refusal_clears_when_the_rows_change`, `pasted_public_first_block_never_reaches_a_public_field`,
  `removing_a_row_drops_the_moved_rows_undo_state`; S3: `intake_rows_render_masked_with_reveal_eye` (becomes
  `intake_rows_render_shown_with_no_eye`: 0 `PasswordInput`, 2 `TextInput`, 0 eyes),
  `sort_moves_the_ms1_widget_and_clears_the_reveal_latch` (becomes `sort_moves_the_ms1_widget`: the latch half goes; the
  widget move and the undo scrub stay).
- `fold1_review`: `m2_window_labels_copy_and_confirms_run_without_claiming_privacy` (xprv in `md shape-key`).
- `gui_render_faithfulness`: `gui_render_emit_is_faithful_to_real_form_for_all_61_forms`,
  `load_control_faithfulness_is_non_vacuous` (T2 control class and the eye prediction, R5).
- `paste_warn_wiring_v0_40_0`: `t_b2_over_threshold_paste_into_focused_secret_sets_bus_flag`,
  `t_b2b_under_threshold_paste_does_not_set_bus_flag`.
- `repeating_secret_rows`: `cell_live_path_import_wallet_two_typed_ms1_rows_reach_argv_in_row_order`,
  `cell_live_path_slip39_share_required_seed_typed_reaches_argv`.
- `restore_from_secret_node`: `site4_secret_node_value_renders_as_password_field`,
  `site4_typing_into_the_mask_keeps_focus_and_every_character`.
- `secmn_gui_1`: `gui_slot_field_paste_warn_uncovered_over_threshold_paste_raises_flag`,
  `gui_slot_field_paste_warn_uncovered_under_threshold_paste_no_flag`.
- `secret_file_widget`: `codex_gui_child_argv_env_off_linux_every_secret_field_is_disabled_with_its_load`,
  `load_fills_every_site_kind`, `no_load_button_off_scope`; S3: `load_clears_reveal_latch_and_undo_state` (drives
  `mnemonic convert --passphrase` instead of `ms encode --phrase`: latch armed, Load, latch gone, undo ring gone, the
  loaded value masked again).
- `secret_reveal_toggle` (all S3, each drives a passphrase field): `cell1_masking_is_the_unactuated_default` (a
  `mnemonic convert --passphrase` field is `PasswordInput` with 1 eye on load; an `ms encode --phrase` field is
  `TextInput` with 0 eyes), `cell3_single_revealed_field_invariant` (`convert --passphrase` and `--bip38-passphrase`),
  `cell4b_auto_hide_on_field_blur`, `cell4c_auto_hide_on_window_focus_loss`, `cell5_accesskit_latches_pointer_tap_does_not`
  (all on `convert --passphrase`), `cell8a_slot_secret_arm_has_eye_path_arm_does_not` (becomes
  `cell8a_slot_arms_have_no_eye`: a `phrase` slot value is `TextInput` with 0 eyes; a `path` slot value is unchanged),
  `cell8b_composite_eye_tracks_is_secret_node_and_clears_stale_latch` (becomes `cell8b_composite_has_no_eye_for_any_node`:
  `phrase=` is `TextInput` with 0 eyes; switching to `xpub` leaves 0 eyes and no latch).
- `slot_secret_mask_v0_38_0`: `t2_secret_slot_value_renders_as_password_field`.
- `stdin_field_ui`: S2 `the_stdin_field_is_a_masked_password_input` (drives `mt decode`; becomes
  `the_stdin_field_is_a_text_input_that_shows_typed_text`: `MultilineTextInput`, value shown).
- `widget_secret_mask_cycle15g`: `t5_secret_composite_value_renders_as_password_field`,
  `t5_secret_composite_minikey_renders_as_password_field` (S1: becomes shown), `t5b_secret_composite_paste_warn_still_co_fires_after_mask_swap`,
  `t6_composite_masking_gate_is_a_single_hoisted_source_with_paste_warn`, `t7_tree_key_field_masks_when_xprv_shaped`,
  `t7_tree_keyquorum_field_masks_when_xprv_shaped`.
- `xpub_search_address_of_seed`: `aos_cosigner_widget_renders_a_private_key_masked` (xprv, ms1 and WIF cases all shown, S1).

### B. Found by grep after the rulings (render emit and two more eye tests)

- `gui_render_emit` (T2): `exact_render_secret_bearing_form_masks_secret` (`mnemonic inspect`: the `--ms1` row becomes
  `-> <shown> [load]`), `secret_positional_is_masked` (`ms inspect`: `ms1     positional  (secret) -> <shown> [load]`),
  `secret_row_carries_load_marker` (`ms encode --phrase` ends `-> <shown> [load]`; the "no `[load]` on a row without
  `<masked>`" filter becomes "without `<masked>` or `<shown>`"; the `[reveal]` census asserts ` [reveal]` for passphrase
  rows only), `every_secret_flag_renders_masked_never_cleartext` (becomes `..._renders_a_sentinel_never_cleartext`:
  `<masked>` for the three passphrase flags, `<shown>` for every other secret flag and positional).
  `slot_form_renders_slot_editor_placeholder` (its `--passphrase` row) is unchanged.
- `secret_reveal_toggle`: `cell4a_auto_hide_on_run_dispatch` and `cell4d_auto_hide_on_subcommand_switch` drive the eye of
  `mnemonic inspect --ms1`, a seed field; they drive `mnemonic convert` (eyes: `--passphrase`, `--bip38-passphrase`)
  instead. `cell2_accesskit_click_reveals_and_buffer_is_unchanged` drives the bare `SecretLineEdit` (`secret_field_harness`); under R4
  the widget gets its mask decision from the caller, so the one shared `secret_field_harness` passes the passphrase-class (masked)
  choice, in whatever form R4 gives; every cell that uses it keeps its assertions.

### C. The tutorial harness (`tests/gui_tutorial_snapshots.rs`, `tests/tutorial/{mod,manifest}.rs`; always-run tests and the gated journey test)

- The `reveal` marker goes: `Step.reveal` and its four `reveal: true` steps in `manifest.rs`, `revealed_value`,
  `reveal_marked_stems`, `reveal_marker_violations` and `reveal_last_secret_field` are deleted, since no seed field has
  an eye (R5). The always-run test `reveal_markers_are_rule_derived` is deleted; `reveal_in_scope_fields_are_checker_classified`
  keeps only its slot-subkey loop (the widget-mask gate equals the checker taxonomy for every slot subkey) and loses its
  `reveal`-marked-step loop.
- The journey test's expected roles follow R1: a typed seed value is `TextInput` (`slot_value_role`, the `TypeComposite`
  arm and the assertions at `:956-967` and `:1267-1271` use `TextInput` for a seed drive, `PasswordInput` for a passphrase
  drive). The filled-form hygiene check (step 4, `assert_no_plaintext` on every secret drive) keeps its strict form for the
  confirm-modal, populated-pane and `Preview:` checkpoints and for passphrase drives; for a seed drive the filled-form
  checkpoint now asserts the opposite: the seed value is present in its field and is allowlisted (`check_allowlist`
  already gates every typed seed to the public demo vectors).

Not run here (CI jobs `snapshots` and `tutorial-snapshots`, software rasterizer): `gui_form_snapshots` (86 PNGs,
`tests/snapshots/forms`) and `gui_tutorial_snapshots` (50 PNGs, `tests/snapshots/tutorial`). The build regenerates both
sets (`GUI_SNAPSHOTS=1 UPDATE_SNAPSHOTS=1 cargo +stable test --locked --test gui_form_snapshots` and
`PATH=$HOME/.cargo/bin:$PATH GUI_TUTORIAL_SNAPSHOTS=1 UPDATE_SNAPSHOTS=1 cargo +stable test --locked --test
gui_tutorial_snapshots -- --include-ignored --nocapture`, as `build.yml:123-124` and `:202`; the tutorial one adds
`-- --include-ignored`, as `build.yml:263`). The journey test is `#[ignore]`d; without `-- --include-ignored` the run passes
and writes nothing. It needs the pinned CLIs (`pinned-upstream.toml`) first on PATH (here: in `~/.cargo/bin`). Run as given at
845ac4b with the RED patch applied: exit 0, `12 passed; 0 failed; 0 ignored`, `test gui_tutorial_snapshots ... ok`, 43.6 s. Every form with a seed field loses its eye (the form PNGs); every tutorial step that
types the public demo phrase now shows its words and the `reveal`-marked steps stop holding an eye.

## 6. RED rows (run on 35a0762)

The test file is `design/FIX_seed_visible.red.patch` (adds `tests/seed_visible.rs`; the builder applies it first).
Command (`/scratch/cache/fix-seed-visible-1209/run-sv.sh`, run again for the fold as `/scratch/cache/fold-sv-1209/run-sv.sh`):
from the worktree, `PATH=$HOME/.cargo/bin:...`, `TMPDIR=/scratch/cache/tmp/fix-seed-visible-gui-1209`, the standard `CARGO_*` set,
`. ~/bin/jobserver-env && env -u DISPLAY -u WAYLAND_DISPLAY build-at-const-path cargo +stable nextest run --locked
--build-jobs 6 -j 6 --no-fail-fast --success-output immediate --failure-output immediate --test seed_visible`. Vectors:
BIP-39 all-`abandon`, BIP-93 ms1 entropy vector, BIP-32 test vector 1 master xprv/xpub, passphrase `TREZOR`, plus (S1) a
WIF, a Casascius minikey and a BIP-38 string, and (S2) a transaction hex for `mt`. Each row prints
`<what>: masked=<n> shown=[<values of every plain text input>]` (SV-16 prints `eyes=<n>`). SV-16 in the RED patch checks only
`ms encode --phrase`, `nostr --secret`, a `phrase` slot, a `phrase=` composite (eyes=0) and `bundle --passphrase` (eyes=1). The builder adds
five eyes=0 cases in its first commit, each copied from its template, and sees them RED at 35a0762: the `me` stdin field (template SV-4), a
card-intake row (SV-5), the `ms decode` secret positional (SV-3), `restore --from ms1=<MS1>` (SV-8) and `verify-bundle --ms1` with two rows
(SV-2). SV-6 adds a `seedqr` slot row and SV-7 adds `seedqr=` and `electrum-phrase=` composite rows, each with the SeedQR digit string and
the Electrum phrase taken from the toolkit's own test vectors (SeedQR digits `DIGITS_12` and its phrase `PHRASE_12` in
`crates/mnemonic-toolkit/tests/cli_seedqr.rs`; Electrum phrase `STANDARD_PHRASE` in
`crates/mnemonic-toolkit/tests/cli_convert_electrum.rs`) and printing `masked=<n> shown=[...]` like its neighbours.

| Row (test fn) | Field | RED output at 35a0762 (expected after fix) |
|---|---|---|
| SV-1 `sv_1_secret_flag_phrase_shows_typed_text` | ms encode `--phrase` | `masked=1 shown=[]` FAIL (`masked=0 shown=["abandon ... about"]`) |
| SV-2 `sv_2_repeating_ms1_rows_show_typed_text` | mnemonic verify-bundle `--ms1`, 2 rows | `masked=2 shown=[]` FAIL (`masked=0`, both ms1 shown) |
| SV-3 `sv_3_secret_positional_shows_typed_text` | ms decode positional | `masked=1 shown=[]` FAIL |
| SV-4 `sv_4_me_stdin_field_shows_typed_text` | me seal stdin field | `masked=1 shown=[]` FAIL |
| SV-5 `sv_5_card_intake_row_shows_typed_text` | mnemonic inspect card row | `masked=1 shown=[]` FAIL |
| SV-6 `sv_6_slot_seed_values_show_typed_text` | slot `@0.phrase`, `ms1`, `entropy`, `xprv`, `seedqr` | `slot @0.phrase: masked=1 shown=[]` FAIL |
| SV-7 `sv_7_composite_seed_nodes_show_typed_text` | convert `--from` phrase, ms1, entropy, xprv, `seedqr=`, `electrum-phrase=` | `convert --from phrase=: masked=1 shown=[]` FAIL |
| SV-8 `sv_8_text_flag_seed_content_shows_typed_text` | restore `--from ms1=...`; md descriptor `--key @0=xprv...` | `restore --from: masked=1 shown=[]` FAIL |
| SV-9 `sv_9_md_positional_pasted_xprv_shows_typed_text` | md decompose positional (full app) | `masked=1 shown_has_typed=false` FAIL |
| SV-10 `sv_10_tree_key_pasted_xprv_shows_typed_text` | tree `pk` key | `masked=1 shown=[]` FAIL |
| SV-11 `sv_11_ms_hashlock_inputs_show_typed_text` | ms hashlock `--hashlock-phrase`, `--hex` | `masked=1 shown=[]` FAIL |
| SV-12 `sv_12_every_seed_flag_shows_typed_text` | the 27 seed flags (§2, incl. both `--secret`) | `seed flags: 27` / `masked seed flags: 27: [...]` FAIL (`masked seed flags: 0: []`) |
| SV-13 `sv_13_wif_minikey_bip38_show_typed_text` (S1) | slot `@0.wif`; convert `--from` `wif=`, `minikey=`, `bip38=` | `slot @0.wif: masked=1 shown=[]` FAIL |
| SV-14 `sv_14_secret_flag_and_wif_content_show_typed_text` (S1) | `mnemonic nostr --secret` and `silent-payment --secret`; WIF pasted in a public field and in a tree key | `mnemonic nostr --secret: masked=1 shown=[]` FAIL |
| SV-15 `sv_15_mt_stdin_field_shows_typed_text` (S2) | mt decode stdin field | `mt decode stdin field: masked=1 shown=[]` FAIL |
| SV-16 `sv_16_seed_fields_have_no_eye_passphrase_keeps_it` (S3) | eye on a seed field (ms encode `--phrase`, a `phrase` slot value, a `phrase=` composite, the `me` stdin field, a card-intake row, the `ms decode` secret positional, a `restore --from ms1=...` Text-by-content field, a repeating seed row (`mnemonic verify-bundle --ms1`)) absent; on `convert --passphrase` and `--bip38-passphrase` present | `ms encode --phrase: eyes=1` FAIL (`eyes=0`; passphrase `eyes=1` unchanged) |
| SV-P1 `sv_p1_every_passphrase_flag_stays_masked` (pin, §C) | the 18 passphrase flags | `passphrase flags: 18` / `unmasked passphrase flags: 0: []` PASS, stays PASS |
| SV-P2 `sv_p2_mnemonic_bundle_passphrase_stays_masked` (pin, §C) | mnemonic bundle `--passphrase` | `masked=1 shown=[]` PASS, stays PASS |
| SV-P3 `sv_p3_public_xpub_composite_stays_plain` (pin, §B) | convert `--from xpub=` | `masked=0 shown=["xpub661My...cet8"]` PASS, stays PASS |

RED tally (this fold, on 35a0762; `/scratch/cache/fold-sv-1209/red3.log`): `Summary 19 tests run: 3 passed, 16 failed`. The 16
failures are SV-1..SV-16, every one seen to fail with the output printed above; the 3 passes are SV-P1..SV-P3. The earlier
runs (`red1.log`, `red2.log`: SV-1..SV-12 and the pins, 12 failed) are superseded. The oracle bites both ways: with every
`.password(...)` forced to `false` the 11 original seed rows pass with the typed text as the AccessKit value and the
passphrase pins fail with `masked=0 shown=["TREZOR"]` (`proto-allvisible.log`); with the R4 prototype SV-1..SV-12 and
SV-P1..SV-P3 all pass (`proto2-sv.log`: `masked seed flags: 0: []`, `unmasked passphrase flags: 0: []`). SV-13..SV-16 have
been run RED on master only; the build is their GREEN run (G1). Source reverted after each.

Pins outside this file that already hold §B/§C and must keep passing: `surface_iii_negative_control_xpub_paste_does_not_raise_warn`,
`surface_i_negative_control_xpub_composite_value_token_is_not_masked` (public composite plain); every persistence,
argv-mask, run-confirm and output-masking test (they passed under the prototype).

## 7. GREEN rows and gate

- G1: SV-1..SV-16 pass; SV-P1..SV-P3 pass. G2: the tests of §5 (lists A, B, C) pass as rewritten, and the whole suite
  passes. G3: `git grep -n '\.password(' -- src` shows only the passphrase decision (H1); no site masks a seed, xprv, WIF
  or `--secret` value. G4: regenerated snapshot sets committed (`GUI_SNAPSHOTS=1 UPDATE_SNAPSHOTS=1`, §5 end); tk
  manual lockstep PR per §8.
- Gate: every job of `build.yml` and `schema-mirror.yml`, as `FIX_gui_deadcode_g3.md` §5 (clippy `-D warnings`,
  headless build and clippy, `cargo +1.88.0 check --locked`, `GUI_SNAPSHOTS=1` snapshots, whole `cargo nextest run
  --locked` with `XDG_CONFIG_HOME` empty and the pinned `*_BIN` set, `cargo test --locked --test schema_mirror`);
  `tutorial-snapshots` as green CI on the head. Use `cargo +stable` (the machine's rustup default is nightly).

## 8. Manual lockstep (mnemonic-toolkit `docs/manual-gui`, a separate tk PR)

The tk PR pins the GUI tag that carries this fix and applies everything below. The tag sits at five tk sites at `3484cc22`: `scripts/install.sh:71`, `docs/manual-gui/pinned-upstream.toml:172` (the renderer and figure pin), and the install pages `docs/manual-gui/src/20-install/21-linux.md:67`, `22-macos.md:53`, `23-windows.md:58`. Measured at tk
`3484cc22` by running every edit against the pristine tree (script `/scratch/cache/fold-sv-1209/apply.py`, each old text
counted exactly as listed). Three parts: (a) the text edits, as a patch that applies; (b) the regenerated sets, each with
its command; (c) the one script edit.

### 8a. Text edits: `design/FIX_seed_visible.manual.patch`

`design/FIX_seed_visible.manual.patch` is the exact change to 55 files under `docs/manual-gui` (50 `src`, 4 `tutorial`, 1
`tests`), made against tk `3484cc22`. Check: from a tk checkout at `3484cc22` (or a later commit that did not touch these
lines), `git apply --check <this repo>/design/FIX_seed_visible.manual.patch`, exit 0 (run here on a pristine extract of tk `3484cc22`: exit 0,
and applying it gives the tree the edit lists give; review r1 I2 added 12 edits and `4c-import-wallet.md`, regenerated by
applying the old patch to the extract, making the 12 replacements below, and diffing against the pristine tree; the new
patch differs from the old only by added lines. After it, `grep -rn -E 'never drawn on|drawn on screen|drawn on$' docs/manual-gui`
prints nothing). The table below lists every edit once, as
page, line at `3484cc22`, old text -> new text (the changed span, widened to whole words; the patch has the full context;
`⏎` is a line break). The reveal section of `14-secret-handling.md` (`## The reveal toggle`, the anchor
`#secret-reveal-toggle` stays) is rewritten as a whole: it keeps the passphrase-only model (hold-to-reveal, keyboard
latch, auto-hide, single-revealed-field, display-only) and states that a seed field is always shown and has no reveal
button; the patch holds its full text.


`src/10-foundations/12-relation-to-cli.md`

- line 34: `masked⏎text field).` → `text field⏎that shows a typed seed and masks a passphrase).`

`src/10-foundations/14-secret-handling.md`

- line 150: `a masked` → `every`
- line 373: `masks the key on screen` → `shows the key as typed`
- line 532: `mask, the` → `passphrase mask and`
- line 568: `masked field**` → `field that shows what you type**`
- line 606: ``typed secrets back to you in plaintext by⏎  default. Secret text fields render as masked dots; the passive⏎  confirmation is the count of characters typed. The one exception is the⏎  deliberate, opt-in [reveal toggle](#secret-reveal-toggle) — a⏎  hold-to-reveal affordance you actuate on a single field; it is⏎  display-only and never widens any other surface (the run-confirm modal,⏎  the `argv:` echo / copy-command, persistence, and the exit sweep all⏎  stay masked regardless).`` → ``a typed passphrase back to you in plaintext by⏎  default. Passphrase fields render as masked dots; the passive⏎  confirmation is the count of characters typed. The one exception is the⏎  deliberate, opt-in [reveal toggle](#secret-reveal-toggle) — a⏎  hold-to-reveal affordance you actuate on a single field; it is⏎  display-only and never widens any other surface (the run-confirm modal,⏎  the `argv:` echo / copy-command, persistence, and the exit sweep all⏎  stay masked regardless). A typed seed is the opposite case, by design:⏎  every seed field shows what you type, so you can see a typing mistake. A⏎  seed is still never saved, never on the command line, never shown in the⏎  run-confirm modal, the `argv:` echo or a copied command, and is wiped on⏎  exit.``

`src/40-mnemonic/42-bundle.md`

- line 17: `secret-bearing rows — is never drawn on screen: on Linux` → `secret-bearing rows — is never drawn in the Preview or the run-confirm modal: on Linux`
- line 611: ``masked `SecretLineEdit`).`` → `` `SecretLineEdit` that shows what you type). ``

`src/40-mnemonic/43-verify-bundle.md`

- line 17: `own-seed — is never⏎drawn on screen: on Linux` → `own-seed — is never⏎drawn in the Preview or the run-confirm modal: on Linux`
- line 28: `masked rows` → `rows (they show what you type)`
- line 393: `checksum; the secret is never drawn on screen (a private reference in` → `checksum; the card is never drawn in the Preview or the run-confirm modal (a private reference in`

`src/40-mnemonic/4c-import-wallet.md`

- line 187: `subprocess spawn. The seed is never drawn on screen, and on Linux it` → `subprocess spawn. The seed is never drawn in the Preview or the run-confirm modal, and on Linux it`
- line 369: `     seed is never drawn on screen. Confirm.` → `     seed is never drawn in the Preview or the run-confirm modal. Confirm.`

`src/40-mnemonic/4d-restore.md`

- line 28: `is never drawn on screen: on Linux both go to` → `is never drawn in the Preview or the run-confirm modal: on Linux both go to`

`src/40-mnemonic/4d-seedqr-encode.md`

- line 20: `is never drawn on screen: on Linux it reaches` → `is never drawn in the Preview or the run-confirm modal: on Linux it reaches`
- line 45: ``masked `SecretLineEdit` because the⏎phrase is secret-bearing;`` → `` `SecretLineEdit` that shows what you type; the⏎phrase is secret-bearing, so ``
- line 103: `masked value editor:` → `value editor (it shows the words):`

`src/40-mnemonic/4d-xpub-search-account-of-descriptor.md`

- line 14: ``masked `SecretLineEdit` widgets, and the literal seed is never⏎drawn on screen`` → `` `SecretLineEdit` widgets that show what you type, and the literal seed is never⏎drawn in the Preview or the run-confirm modal ``
- line 51: ``masked `SecretLineEdit`;`` → `` `SecretLineEdit` that shows what you type; ``
- line 67: ``masked `SecretLineEdit`.`` → `` `SecretLineEdit` that shows what you type. ``

`src/40-mnemonic/4e-seedqr-decode.md`

- line 15: `The secret is never drawn on screen — a private reference` → `The secret is never drawn in the Preview or the run-confirm modal — a private reference`
- line 44: ``masked `SecretLineEdit`;`` → `` `SecretLineEdit` that shows what you type; ``
- line 86: `` masked `SecretLineEdit` `` → `` `SecretLineEdit` that shows what you type ``

`src/40-mnemonic/4e-xpub-search-passphrase-of-xpub.md`

- line 14: ``secret inputs as masked `SecretLineEdit` widgets, and the literal⏎secret is never drawn on screen`` → ``seed inputs as `SecretLineEdit` widgets that show what you type, the passphrase input as a masked one, and the literal⏎secret is never drawn in the Preview or the run-confirm modal``
- line 51: ``masked `SecretLineEdit`.`` → `` `SecretLineEdit` that shows what you type. ``
- line 63: ``masked `SecretLineEdit`.`` → `` `SecretLineEdit` that shows what you type. ``

`src/40-mnemonic/4f-ms-shares-split.md`

- line 21: `The secret is never drawn⏎on screen — a private reference` → `The secret is never drawn⏎in the Preview or the run-confirm modal — a private reference`
- line 70: ``masked `SecretLineEdit`;`` → `` `SecretLineEdit` that shows what you type; ``
- line 180: `masked value editor:` → `value editor (it shows the words):`

`src/40-mnemonic/4f-xpub-search-path-of-xpub.md`

- line 14: ``masked `SecretLineEdit` widgets, and the seed is never drawn⏎on screen`` → `` `SecretLineEdit` widgets that show what you type, and the seed is never drawn⏎in the Preview or the run-confirm modal ``
- line 48: ``masked `SecretLineEdit`.`` → `` `SecretLineEdit` that shows what you type. ``
- line 60: ``masked `SecretLineEdit`.`` → `` `SecretLineEdit` that shows what you type. ``

`src/40-mnemonic/4g-ms-shares-combine.md`

- line 17: `The shares are never drawn on⏎screen — private references` → `The shares are never drawn in⏎the Preview or the run-confirm modal — private references`
- line 59: ``masked `SecretLineEdit` fields`` → `` `SecretLineEdit` fields that show what you type, ``
- line 62: `are masked⏎because` → `are⏎secret fields because`
- line 172: `masked value editors.` → `value editors (they show the shares).`

`src/40-mnemonic/4g-xpub-search-address-of-seed.md`

- line 12: `(masked,` → `(shown as you type,`
- line 60: `is masked.` → `shows what you type.`
- line 71: `is masked.` → `shows what you type (it is never saved).`

`src/40-mnemonic/4h-addresses.md`

- line 20: ``masked `SecretLineEdit`,`` → `` `SecretLineEdit` that shows what you type, ``
- line 53: ``a masked⏎`SecretLineEdit`.`` → ``a⏎`SecretLineEdit` that shows what you type.``

`src/40-mnemonic/4h-inspect.md`

- line 30: `The card is never drawn on screen — on Linux it` → `The card is never drawn in the Preview or the run-confirm modal — on Linux it`
- line 38: `masked rows` → `rows (they show what you type)`
- line 55: ``masked `SecretLineEdit` because an `ms1` card is⏎secret-bearing;`` → `` `SecretLineEdit` that shows what you type; an `ms1` card is⏎secret-bearing, so ``
- line 98: `masked field:` → `field (it shows the card):`

`src/40-mnemonic/4i-repair.md`

- line 21: `The card is never drawn on⏎screen — on Linux it` → `The card is never drawn in⏎the Preview or the run-confirm modal — on Linux it`
- line 71: ``masked `SecretLineEdit` because`` → `` `SecretLineEdit` that shows what you type; ``
- line 212: `masked field:` → `field (it shows the chunk):`

`src/40-mnemonic/4i-silent-payment.md`

- line 21: ``masked `SecretLineEdit`;`` → `` `SecretLineEdit` that shows what you type; ``
- line 127: ``masked `SecretLineEdit`.`` → `` `SecretLineEdit` that shows what you type. ``

`src/40-mnemonic/4j-nostr.md`

- line 20: `` a masked⏎`SecretLineEdit` `` → ``a⏎`SecretLineEdit` that shows what you type,``
- line 115: ``a masked⏎`SecretLineEdit`.`` → ``a⏎`SecretLineEdit` that shows what you type.``

`src/40-mnemonic/4p-verify-nonce.md`

- line 63: `is⏎masked,` → `shows⏎what you type,`

`src/50-md/51-overview.md`

- line 69: `masked,` → `shown as typed,`

`src/50-md/5D-shape-key.md`

- line 34: `is masked,` → `shows it as typed,`

`src/50-md/5E-descriptor.md`

- line 73: `masked` → `shown as typed`
- line 259: `masks it` → `refuses the run`

`src/50-md/5F-decompose.md`

- line 118: `masks the field,` → `shows the field as typed,`
- line 156: `masks it` → `refuses the run`

`src/60-ms/63-encode.md`

- line 81: `(masked text field).` → `(a text field that shows what you type).`
- line 224: `(masked):` → `(it shows the words):`
- line 253: `(masked):` → `(it shows the digits):`

`src/60-ms/65-verify.md`

- line 30: `(masked text⏎field).` → `(a text⏎field that shows what you type).`
- line 160: `(masked):` → `(it shows the words):`

`src/60-ms/67-split.md`

- line 78: `(masked text field);` → `(a text field that shows what you type);`
- line 215: `(masked):` → `(it shows the digits):`

`src/60-ms/6a-repair.md`

- line 110: `(masked):` → `(it shows the card):`

`src/60-ms/6c-hashlock.md`

- line 12: `masked and` → `they show what you type, are`

`src/30-tour/31-first-launch.md`

- line 20: `secret` → `seed fields shown, passphrase`

`src/73-mt/731-overview.md`

- line 20: `**masked** field` → `field that shows what you type`

`src/73-mt/732-encode.md`

- line 94: `**masked** field` → `field that shows what you type`

`src/73-mt/733-decode.md`

- line 49: `**masked** field` → `field that shows what you type`

`src/73-mt/734-verify.md`

- line 49: `**masked** field` → `field that shows what you type`

`src/73-mt/735-inspect.md`

- line 49: `**masked** field` → `field that shows what you type`

`src/74-me/741-overview.md`

- line 24: `**masked** field` → `field that shows what you type`

`src/74-me/742-ndef.md`

- line 49: `**masked** field` → `field that shows what you type`

`src/74-me/744-seal.md`

- line 44: `**masked** field` → `field that shows what you type`

`src/74-me/745-sysw-pack.md`

- line 94: `**masked** field` → `field that shows what you type`

`src/75-gui-forms/751-mnemonic.md`

- line 9 (×34: every caption line of the page): `(secret` → `(seed fields shown, passphrase`
- line 3: `` `(required)`, `` → `` `<shown>`, `(required)`, ``

`src/75-gui-forms/752-md.md`

- line 9 (×13: every caption line of the page): `(secret` → `(seed fields shown, passphrase`
- line 3: `` `(required)`, `` → `` `<shown>`, `(required)`, ``

`src/75-gui-forms/753-ms.md`

- line 9 (×11: every caption line of the page): `(secret` → `(seed fields shown, passphrase`
- line 3: `` `(required)`, `` → `` `<shown>`, `(required)`, ``

`src/75-gui-forms/754-mk.md`

- line 9 (×8: every caption line of the page): `(secret` → `(seed fields shown, passphrase`
- line 3: `` `(required)`, `` → `` `<shown>`, `(required)`, ``

`src/75-gui-forms/755-mr.md`

- line 9 (×10: every caption line of the page): `(secret` → `(seed fields shown, passphrase`
- line 3: `` `(required)`, `` → `` `<shown>`, `(required)`, ``

`src/75-gui-forms/756-mt.md`

- line 9 (×4: every caption line of the page): `(secret` → `(seed fields shown, passphrase`
- line 3: `` `(required)`, `` → `` `<shown>`, `(required)`, ``

`src/75-gui-forms/757-me.md`

- line 9 (×6: every caption line of the page): `(secret` → `(seed fields shown, passphrase`
- line 3: `` `(required)`, `` → `` `<shown>`, `(required)`, ``

`src/75-gui-forms/750-overview.md`

- line 22: ``secret row (`… -> <masked> [reveal]`) and stands for the reveal button beside that field in the live GUI — it is a control, not part of the value.`` → ``passphrase row (`… -> <masked> [reveal]`) and stands for the reveal button beside that field in the live GUI — it is a control, not part of the value. A seed row ends `-> <shown>` and has no `[reveal]`: a seed field shows what you type and has no reveal button.``
- line 24: ``follows `[reveal]` on a secret row`` → ``ends a secret row (after `[reveal]` on a passphrase row, after `<shown>` on a seed row)``
- line 27: `Secret fields are masked (with a deliberate reveal)` → `Seed fields are shown, passphrase fields are masked`
- line 29: ``flag the schema classifies secret renders its value as `<masked>` — never`` → ``passphrase flag (`--passphrase`, `--bip38-passphrase`, `--decrypt-password`) renders its value as `<masked>`; any other secret flag or positional (a seed, an `ms1` card or share, a key) renders `<shown>`, because the live GUI shows what you type there. Neither sentinel is``
- line 31: ``secret row also carries a trailing `[reveal]` marker in the render (`--passphrase text (secret) -> <masked> [reveal]`). That marker depicts the **reveal toggle** the live GUI draws beside every on-load-masked secret field: a deliberate, hold-to-reveal affordance for checking what you typed. It is display-only and does not change the masked default — see [Secret handling §14](#secret-reveal-toggle) for the full reveal model (hold-to-reveal, keyboard latch, auto-hide, and why every other surface stays masked regardless). The marker is the control's depiction; the value itself is still `<masked>`.`` → ``passphrase row also carries a trailing `[reveal]` marker in the render (`--passphrase text (secret) -> <masked> [reveal]`). That marker depicts the **reveal toggle** the live GUI draws beside every on-load-masked passphrase field: a deliberate, hold-to-reveal affordance for checking what you typed. It is display-only and does not change the masked default — see [Secret handling §14](#secret-reveal-toggle) for the full reveal model (hold-to-reveal, keyboard latch, auto-hide, and why every other surface stays masked regardless). The marker is the control's depiction; the value itself is still `<masked>`. A seed row (`--ms1 text (required, secret) -> <shown> [load]`) has no `[reveal]` marker: the live GUI draws no reveal button beside a seed field.``
- line 35: `masked rows:` → `rows (they show what you type):`
- line 35: `channel, mask` → `channel`

`src/80-troubleshooting/81-overview.md`

- line 21: `an unmasked value.` → `a typed seed or an unmasked passphrase.`

`src/80-troubleshooting/84-secrets-and-os.md`

- line 6: `masks them in⏎the form (with` → `shows a typed seed⏎and masks a passphrase in⏎the form (a passphrase field has`
- line 63: ``the `SecretLineEdit` widget`` → `a seed field is a plain text input, so a screenreader reads the⏎  typed seed aloud; a passphrase field`
- line 82: `` `SecretLineEdit`'s `` → `passphrase field's`
- line 85: `toggle**,` → `toggle** (a seed field⏎  is always drawn in plaintext),`

`src/90-appendices/91-glossary.md`

- line 122: ``Wraps egui's⏎`TextEdit::password(true)` to mask the rendered characters; the`` → ``A seed field shows⏎what you type; a passphrase field wraps egui's⏎`TextEdit::password(true)` to mask the rendered characters. The``
- line 178: ``The `SecretLineEdit` widget⏎advertises itself as a password-input via AccessKit;`` → ``A passphrase field of the `SecretLineEdit` widget⏎advertises itself as a password-input via AccessKit (a seed field is a plain text input);``

`src/40-mnemonic/4d-restore.md`

- line 658: `(masked) value field:` → `value field (it shows the words):`

`tutorial/00-frontmatter.md`

- line 40: `masks it in⏎> every field,` → `shows it as you type, in the⏎> input field only, and masks it in every`

`tutorial/10-ch0-orientation.md`

- line 96: ``off the screen. Watch for four masking surfaces, all visible in the⏎Journey 1 shots:⏎⏎- **Masked fields.** A seed typed into a phrase slot or a `--from⏎  phrase=` composite renders as `••••` in the input box, never as⏎  words — unless you deliberately hold the **reveal** button beside⏎  the field to check what you typed (hold-to-reveal; it re-masks the⏎  moment you release, click **Run**, switch fields, or leave the⏎  window). Several filled-form shots in this book hold that toggle on⏎  purpose (see *Revealed demo phrases* below).`` → ``out of every place but the field you type it in. Watch for four⏎surfaces that never show it, all visible in the⏎Journey 1 shots:⏎⏎- **Seed fields show what you type.** A seed typed into a phrase slot or a `--from⏎  phrase=` composite appears as words in the input box, so you can⏎  see a typing mistake (there is no reveal button on a seed field; a⏎  passphrase field still masks what you type, with a hold-to-reveal⏎  button). The words stay in that box only: see *Demo phrases in this⏎  book* below.``
- line 143: `` Revealed demo phrases in this book⏎⏎A few filled-form shots in Journeys 1 and 2 show the demo seed phrase in⏎plaintext, not `••••`. That is deliberate: those steps hold the **reveal** toggle so you can see exactly what to type into the field. Every⏎phrase shown that way is one of the three **public** test vectors — safe⏎to print, never to fund. With your *own* seed, use the reveal only to⏎verify against a paper backup, then release it (or Alt-Tab away) to⏎re-mask before anyone can read the screen; the reveal is display-only, so⏎it never puts the phrase into the preview, the confirm modal, the⏎`argv:` `` → `` Demo phrases in this book⏎⏎Every filled-form shot in Journeys 1 and 2 shows the demo seed phrase in⏎plaintext in its field, because a seed field always shows what you⏎type. Every⏎phrase shown is one of the three **public** test vectors — safe⏎to print, never to fund. With your *own* seed the field shows it the⏎same way, so check it against your paper backup and take care who can⏎read the screen; the field never puts the phrase into the preview, the⏎confirm modal, the `argv:` ``

`tutorial/20-j1-single-sig.md`

- line 21: ``masks it as `••••` by default;⏎the filled-form shot below holds the row's **reveal** toggle so you⏎can read the exact public phrase to type (it re-masks the instant you⏎release, or click **Run**). Notice`` → `shows the words as you type;⏎the filled-form shot below shows the exact public phrase to type.⏎Notice`
- line 29: `The reveal is display-only and` → `Showing the words in the field`

`tutorial/30-j2-multisig.md`

- line 37: ``(masked `••••` by default; the⏎filled-form shot below holds the composite's **reveal** so you can⏎read`` → `(the field shows the words; the⏎filled-form shot below shows`
- line 49: `on screen unless you deliberately reveal it in` → `anywhere on screen but`
- line 70: `is revealed` → `shows the words`
- line 218: ``the **last** row holds its **reveal** so you can read that⏎public seed; the other two rows stay masked `••••` — a live picture of⏎the single-revealed-field rule, where revealing one secret field⏎re-masks any other. The filled`` → `all three rows show their public seeds as typed. The⏎filled`

`tutorial/20-j1-single-sig.md`

- line 28: `on screen.` → `in the Preview.`

`tests/verify-examples-gui.sh`

- line 25: ``sentinel (or be the always-disabled secret⏎#      `*-stdin` checkbox). The renderer masks by construction;`` → ``or `<shown>` sentinel (or be the always-disabled secret⏎#      `*-stdin` checkbox). The renderer never prints a value;``
- line 92: `sentinel,` → `or <shown> sentinel,`
- line 96: `'<masked>|\[disabled\]'` → `'<masked>|<shown>|\[disabled\]'`
- line 98: `<masked>/[disabled]` → `<masked>/<shown>/[disabled]`

### 8b. Regenerated sets (commands; run in the tk PR after the pin bump)

- **The 86 `transcripts/gui/*.gui` renders** (byte-compared by `make verify-examples-gui`): regenerate with the pinned
  `gui-render --emit-all docs/manual-gui/transcripts/gui` (the same call the script makes into a temp dir). Measured
  effect at `3484cc22` against the new renderer (T2): 31 files hold a ` [reveal]` marker (52 rows); 18 rows are passphrase rows
  (`--passphrase`, `--bip38-passphrase`, `--decrypt-password`) and stay `-> <masked> [reveal] [load]`; 34 rows in 23 files are
  seed rows and change from `-> <masked> [reveal] [load]` to `-> <shown> [load]` (or from `-> <masked> [reveal]` to
  `-> <shown>` for a repeating composite row such as `mnemonic-seed-xor-combine.gui:2`); the other 55 files are unchanged.
- **The 86 `figures/gui/*.png`** (byte-compared by lint phase 9, `verify-figures-gui`): copy the regenerated
  `tests/snapshots/forms/*.png` of the GUI tag (GUI side: `GUI_SNAPSHOTS=1 UPDATE_SNAPSHOTS=1 cargo +stable test --locked
  --test gui_form_snapshots`). Every form that has a seed field changes (the eye button and the dots go).
- **The 50 `figures/tutorial/*.png`** (lint phase 10, `verify-tutorial-figures`): copy the regenerated
  `tests/snapshots/tutorial/*.png` (GUI side: `PATH=$HOME/.cargo/bin:$PATH GUI_TUTORIAL_SNAPSHOTS=1 UPDATE_SNAPSHOTS=1 cargo +stable test --locked --test
  gui_tutorial_snapshots -- --include-ignored --nocapture`; the journey test is `#[ignore]`d, so without `-- --include-ignored`
  the run passes and writes nothing; it needs the pinned CLIs first on PATH). Steps that type a seed show its words; the four former `reveal` steps lose their held eye.
- **`transcripts/tutorial/*`** (lint phase 11, `verify-tutorial-transcripts`): rerun that target against the new pin. The
  files hold the CLI's stdout, stderr and exit codes, which this change does not touch; expect no change, and the lint
  decides.

### 8c. Script edit (in the patch)

`tests/verify-examples-gui.sh` (4 edits, lines 25, 92, 96, 98 at `3484cc22`): the secret-hygiene check accepts the
`<shown>` sentinel as well as `<masked>`: `grep -vE '<masked>|\[disabled\]'` becomes `grep -vE '<masked>|<shown>|\[disabled\]'`,
and the comment and message lines name `<shown>` too. Without this the check would fail on every seed row. The tk PR runs its `manual` job.

## 9. WORDING_REVIEW rows (proposed)

- **SEEDVIS-W1** (`src/form/stdin_field.rs:63-64` me and mt hover text, and the three `src/schema/md.rs` field helps of T5; status: PROPOSED): T1 new text and the three T5 new texts.
- **SEEDVIS-W2** (`src/form/render_emit.rs` seed-row sentinel and dropped ` [reveal]`; status: PROPOSED): `<shown>` (T2).
- **SEEDVIS-W3** (`CHANGELOG.md` Unreleased; status: PROPOSED): T4 text.
- **SEEDVIS-W4** (tk `docs/manual-gui`, `FIX_seed_visible.manual.patch`; status: PROPOSED): §8 texts.

## 10. FOLLOWUPS lines (proposed; direct-pushed after merge, not in the PR)

The first draft's line `gui-seed-visible-manual-lockstep` is withdrawn: §8 now holds the exact texts and the patch, and the
tk PR is the work (no separate line). One line remains:

    - [gui-phrase-in-public-text-field] status=open grade=M kind=secret owner=none filed=2026-12-03 src=coordinator/agent-reports/review-gui92-s1-1203.md refs=codex-gui-child-argv-env repo=mnemonic-gui :: a BIP-39 phrase typed bare into a public Text field is saved and sent on argv; no phrase detector exists (2026-12-09: the seed-visible ruling removes "mask" from the options; no persist and refuse at Run remain).

## 11. Review class and SECRET

A: holder-visible behaviour (what a seed field shows) and texts. Review: one Opus slice on R1-R3 against the ruling
(every seed path shown, every passphrase path unchanged, no other surface widened) and a Sonnet tests-can-fail slice
(SV rows bite both ways). `.github/`: no change.

SECRET none (the change shows seeds on screen by the holder's ruling; it widens no stored, logged or argv surface).
