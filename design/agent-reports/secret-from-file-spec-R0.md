# R0 — SPEC_gui_secret_from_file.md (d5b3f43)

Reviewer: adversarial R0 architect pass. Read-only apart from this file.
Tree: mnemonic-gui `d5b3f43` (spec-only over `06d60d7`). egui 0.31.1,
eframe 0.31.1 (features `wgpu, default_fonts, wayland, x11, accesskit`; no
`persistence`), rfd 0.17.2 (`xdg-portal` only), zeroize 1.8.2, libc 0.2.186.
Pinned binaries at the scratchpad `rel/pinned/bin` (mnemonic 0.107.1).

**Verdict: NOT GREEN — 0 Critical / 4 Important / 13 Minor.** The design
(read in the GUI, one rule, refuse instead of guess) is sound and most
citations hold. The defects are in the stale-answer guard, Run during a
pending load, the residue claims, and tests that cannot fail.

## Checked and true

These need no re-check in the next round.

- **Inventory.** `gui-render --emit-all` at this tree writes 66 forms, and 29
  of them carry `[reveal]`. Adding export-wallet (slots) and the four
  composite-only forms (final-word, ms-shares split, seed-xor split, seedqr
  encode) gives 34, as the spec says.
- **Citations.** widget.rs:103-122, 125-169, 513 and 675-715 hold. So do
  app_window.rs:814-880; slot_model.rs:87 and 103; secrets.rs:175, 252, 263
  and 349; path_picker.rs:59, 155, 181, 202 and 305; channels/mod.rs:429,
  460 and 478; lookalike.rs:381; and channel_policy.json:3 and 25.
- **Newline rule.** The strip-one-`\r?\n` rule equals the toolkit's
  `--passphrase-stdin` rule (bundle.rs:57, derive_child.rs:97,
  verify_bundle.rs:56, convert.rs:275). It also equals ms-cli's stdin and
  `@env` rule (`passphrase_input.rs:9-11`, `hashlock_phrase.rs:57`). For
  BIP-39 passphrases, a loaded value therefore equals what `--passphrase -`
  would get from the same bytes.
- **Edge whitespace.** Keeping edge spaces is consistent with typed values.
  The planner's `is_clean` then keeps only the terminated channels
  (mod.rs:568-577), exactly as for a typed value.
- **nostr.** `nostr --secret-file` trims all edge whitespace (`nostr.rs:206-211`,
  `.trim()`). A BOM is not whitespace to `trim()`, so `decode_nsec` refuses
  it. This is consistent with the spec's measurement.
- **`--in`.** `ms decode/derive/inspect/verify/hashlock/repair/encode/split/combine`
  all have `--in <FILE>`. silent-payment has `--secret-file`; import-wallet
  and electrum-decrypt have `--decrypt-password-file`.
- **Real-binary tests in CI.** CI's `cargo-test-full-suite` step sets all
  four `*_BIN` variables (schema-mirror.yml:192-199), so tests 19/20 would
  run there.

## Important

### I1 — The edit generation misses every mutation that is not the field's own TextEdit

**Evidence.**
- §3.2 bumps the generation only on `response.changed()` and on an applied
  load. Browse…'s value snapshot (path_picker.rs:285) catches *any* change
  to the value, whatever caused it. The generation does not.
- Mutations it misses, all reachable while the Linux portal dialog is open
  (it is not modal) or while a read is stalled:
  - **Slot editor ✕ and "+ Add slot".** §3.1 disables add/✕ only for
    "a repeating flag, positional or intake". The slot editor is not in
    that list, and its ✕ (`slot_editor.rs:87`, `remove_row`) shifts rows.
    Example: click Load on row 0 (`@0.phrase`), then ✕ row 0. The former
    row 1 (`@1.phrase`) now sits at position 0, its generation key is
    untouched, and the answer lands there. Cosigner @1's phrase is replaced
    by @0's file, in a bundle flow.
  - **The `@N` DragValue** (`slot_editor.rs:37`) changes which slot the
    row is, with no TextEdit change.
  - **Subkey or node switches between two secret kinds.** For example
    `phrase` → `ms1` on a slot, or `phrase` → `xprv` on a composite. §3.5
    checks only "still secret-bearing", so the answer applies.
  - **Card intake "Sort into fields"** (`card_intake_widget.rs:117`)
    removes `intake:cards` wholesale and re-seeds row 0. It is not
    disabled while a load is pending. It also pushes rows into `--ms1`
    (`card_intake.rs:465-473`).
- **Unstable key.** The generation is "keyed by the field" in temp data.
  The slot, composite and `show()` sites only have `ui.unique_id()`-derived
  Ids, which move when layout above them changes. The pending slot, by
  contrast, is keyed by (bin, sub, field, row). The spec does not say which
  key the generation uses.

**Fix.**
1. Replace the counter with a click-time fingerprint that is not a copy:
   - row position, the `@N` index, subkey or node, and value length;
   - a keyed 64-bit hash of the value bytes, using
     `std::collections::hash_map::RandomState::new()`, which is randomly
     keyed per process.

   At apply time, compare the fingerprint again. This catches every
   mutation path, as Browse… does, with no secret copy.
2. Additionally, while any row has a load pending, disable:
   - slot ✕, "+ Add slot" and the `@N` DragValue;
   - intake "Sort into fields".
3. On removal, `forget` pending slots, as path_picker.rs:191 does.
4. Key everything by the stable (bin, sub, field, row) id.

### I2 — Run during a pending load silently uses the old value

**Evidence.** Nothing in §3/§4 blocks Run while a load is pending.
- **How it happens.** A field holds passphrase A and the user clicks Load
  for B. On Linux the portal dialog is not modal. If the user returns to
  the window and presses Run, or the reader is slow, the run uses A. The
  run-confirm modal shows only masked values (secrets.rs:263), so the user
  cannot see this.
- **The harm.** In `bundle`, `restore` and `export-wallet`, a wrong BIP-39
  passphrase is a *valid, different* wallet. There is no error. A
  "Loading…" label is not a gate.
- **Precedent.** The card intake already makes Run wait until its rows are
  sorted (`card_intake_widget.rs` HELP, "Run waits until they are sorted").

**Fix.**
- Treat any pending load on the active form as a Run blocker (and a Copy
  blocker), with a visible reason. Mirror the intake's unsorted-rows gate.
- Add a test: `run_waits_for_a_pending_load`.

### I3 — The "copy-free" and "strict improvement" residue claims are false; fix the composite writeback

**Evidence.**
- **Composite values** are not edited in place.
  - `render_with_dispatch` clones the stored value every frame
    (widget.rs:220-223, `state.values[i].1.clone()`). It renders the clone,
    then assigns it back (widget.rs:225-228). That assignment drops the
    previous `String` **without zeroize**.
  - So on the frame after a load, the 4097-capacity buffer the spec
    "moved" in is cloned and then freed un-scrubbed. The same happens on
    every later frame: one un-zeroized copy per frame, while the form is
    shown.
  - The "old String is zeroized" step in §3.5 zeroizes only the per-frame
    clone. The previously stored secret is dropped unzeroized at writeback.
- **egui copies every TextEdit's text every frame,** password or not:
  `prev_text = text.as_str().to_owned()` (egui `text_edit/builder.rs:507`),
  plus two `feed_state(.., text.as_str().to_owned())` calls (builder.rs:905-908
  and 1116-1119). The undo-ring copies are the accepted class (FOLLOWUPS:866-868),
  but they happen **on every frame the field is drawn**, not "when the user
  edits it" (§3.5).
- **The load-time lookalike check** (`normalize_for_lookalike`,
  lookalike.rs:373-376) builds an NFKC copy and a casefold copy of the
  secret in plain `String`s.
- **R6** ("One `Vec`, never grown") is true of the reader only. It is not
  true of the field the value lands in.
- The FOLLOWUPS precedent at line 867 explicitly rejects shipping a
  hygiene claim that over-claims.

**Fix.**
- Change the writeback at widget.rs:225-228 to swap the old value out and
  zeroize it:
  `let mut old = std::mem::replace(&mut state.values[i].1, value);` then
  zeroize the `Text`, `Path` and `NodeValueComposite` arms of `old`. Better
  still, zeroize the per-frame clone path entirely. This also fixes typed
  values.
- Wrap the lookalike normalization's intermediates in `Zeroizing`.
- Rewrite §3.5 and R6 to say plainly that:
  - the move avoids one copy at apply time;
  - egui then copies the text every frame (prev_text and the undoer),
    under the accepted `gui-secret-buffer-allocator-residue` class;
  - this is the same as for typed values, not an improvement on them.
- Also, `String::from_utf8(take(buf))` must zeroize `e.into_bytes()` on
  `Err`, even though it is unreachable after validation. Otherwise use a
  validated `from_utf8_unchecked`, with the SAFETY note pointing at §3.4's
  UTF-8 check.

### I4 — Several named tests cannot fail for the defence they name; test 17 cannot pass

**Evidence.**
- **Test 7 never reaches the race defences.** Every case it lists is
  refused at step 1's `symlink_metadata`: a directory, a symlink,
  `/dev/null`, `/dev/zero` and a FIFO. So none of these is ever exercised:
  - `O_NOFOLLOW`;
  - `O_NONBLOCK`;
  - the post-open `file.metadata().is_file()` check;
  - step 4's "read MAX+1 means the file grew".

  Delete all four and test 7 still passes. These are exactly the defences
  for R1 and R3.
- **Test 17 cannot pass as written.** It says "egui's persisted memory has
  no entry for any field `Id`". But `TextEditState::store` is
  `insert_persisted(id, self)` (egui `text_edit/state.rs:67-68`), so every
  drawn TextEdit has a persisted entry under its own Id. The clause is
  therefore false by construction. Separately, eframe is built without
  `persistence` (Cargo.toml:47), so egui memory is never written to disk
  anyway, and the clause guards nothing. §3.6's "only `insert_temp` is
  used, which eframe never writes" has the same confusion.
- **Test 8 skips as root.** It skips as root, and this cloud runs as root,
  so it is vacuous here. It covers only one of the many `ReadFailed`
  sources.
- **Test 12 is missing the I1 paths:** slot ✕, a secret→secret node or
  subkey switch, and Sort.
- **Missing seams.** No test shows that a blocked *reader* (not picker)
  leaves the UI responsive and Cancel-able. The reader has no seam to
  inject a blocking read.
- **Test 18** does not include the content-masked fields (OQ-1:
  `restore --from ms1=…`, the md positionals masked by
  `field_masks_private_key_content`), where the button must also be absent.

**Fix.**
- Split the reader into two parts:
  - `open_regular_nofollow(&Path) -> Result<File, LoadError>`, with no
    pre-lstat;
  - `read_capped(impl Read) -> Result<Zeroizing<Vec<u8>>, LoadError>`.

  Test the first directly: on a FIFO with no writer it must return
  `NotRegular` at once (watchdog), and on a symlink it must give
  `ELOOP`→refused. Test the second with a reader that yields MAX+1 bytes.
- Replace test 17's egui clause with two checks:
  - no `insert_persisted` call in `secret_file*.rs` (a source grep test);
  - a Cargo.toml assertion that eframe's `persistence` feature stays off.
- Add a nonexistent-path case to test 8 that runs as root.
- Add the I1 and I2 cases.
- Inject the reader as a `Context`-installed fn, as the picker is, so
  widget tests are synchronous and a blocking read can be simulated.

## Minor

- **M1 — The path is "recorded" by the reply, yet "never stored in egui
  data".** §3.3 says the reply "only records the path". The obvious
  implementation puts the `PathBuf` into the egui-temp `PickSlot`, which
  contradicts §3.3's own last sentence. **Fix:** the reply spawns the reader
  itself, with the `PathBuf` moved into the thread. The slot only ever holds
  `Waiting | Read(Result<Zeroizing<Vec<u8>>, LoadError>)`. If the spawn
  fails, it answers `ReadFailed`, like `on_thread`'s `None`.
- **M2 — Cancel while the dialog is still open still reads the file.** On
  the Linux portal, Cancel ✕ can be pressed before the dialog answers. The
  reply then spawns a reader and reads the secret file into memory for
  nothing, which also bumps atime and hydrates cloud files. **Fix:** share a
  `cancelled: AtomicBool` and check it in the reply before spawning, and in
  the reader before `read`.
- **M3 — Exit sweep of pending slots is not implementable as written.**
  eframe 0.31 `on_exit(&mut self)` has no `&egui::Context`
  (app_window.rs:1265; FOLLOWUPS:867 already records this). Pending slots
  live in ctx temp data, so §4.7's "the exit sweep also clears every
  pending slot" cannot run. **Fix:** keep a registry
  (`Arc<Mutex<Vec<Weak<..>>>>`) on `MnemonicGuiApp`, shared via ctx, and
  drain it in `on_exit`. Otherwise drop the claim; the buffers are
  `Zeroizing` and drop at process exit anyway.
- **M4 — The cap disagrees with the pipe limit.**
  `channel_policy.json` `pipe_payload_max` is 4096, and it counts the
  value plus its terminator (`channel_data`, mod.rs:95; check at
  mod.rs:679-690). So a 4096-byte loaded value refuses at Run
  (`payload-too-large`) on every fd channel. A repeating group shares
  4096 in total. **Fix (OQ-5):** keep the raw-file cap at 4096, but refuse
  a *post-strip* value over 4095 at load. Also say in the spec that groups
  can still refuse at Run.
- **M5 — "Seven fields with a CLI file flag" (§2.2, §4.9, OQ-2) does not
  match §2.1.** §2.1 lists 13 GUI fields with a same-value file flag. Count
  them: nostr, silent-payment, 2× decrypt-password, 4 ms positionals,
  ms repair, ms hashlock, ms encode/split `--phrase`, ms combine shares.
  §2.1 itself says "about 14". **Fix:** name the list once, in a table the
  hover text and test 20 both use.
- **M6 — R9's "refuses rather than guess" is not accurate.**
  - **electrum-decrypt / import-wallet `--decrypt-password-file`.** These
    strip only `\n` (`electrum_decrypt.rs:131`, `strip_suffix('\n')`). A
    CRLF file therefore gives `pw\r` to the CLI and `pw` to the GUI.
  - **nostr.** It trims everything, so a file with a trailing space gives
    `x` to the CLI and `x ` to the GUI.

  So the hover's recommended sibling flag can read the same file
  differently, and test 20 (one `\n` only) hides this. **Fix:** state the
  per-flag differences in §2.1. Add a CRLF case and a trailing-space case
  to test 20 as *expected-difference* rows, so the divergence is pinned
  rather than discovered later.
- **M7 — Windows no-follow is available; R3's residual is unnecessary.**
  `std::os::windows::fs::OpenOptionsExt::custom_flags(FILE_FLAG_OPEN_REPARSE_POINT /*0x0020_0000*/)`
  opens the reparse point itself. Then
  `metadata().file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT (0x400)` on
  the handle refuses it. No new crate is needed. Spell out "any reparse
  point" as that attribute test. Note that it refuses OneDrive
  Files-On-Demand placeholders, which is a UX surprise worth a message.
  Note too that test 7 has no Windows counterpart, so `NotRegular` on
  Windows is untested.
- **M8 — Unbounded parked readers.** Repeated Load→Cancel on a stalled
  NFS/FUSE mount parks one thread each time, possibly in D state, which can
  delay process exit. **Fix:** allow at most one outstanding reader per
  field (Load stays disabled until the parked thread returns, saying so), or
  set a global cap.
- **M9 — `show()` sites expose neither the Id nor `changed`.**
  `SecretLineEdit::show` returns `()` and computes its Id internally
  (secret_widget.rs:168, 198). This applies to the scalar, repeating and
  positional sites. §3.5's "the field's egui `Id` is in hand" is true only
  for `show_with_id`. **Fix:** move these sites to `show_with_id` with the
  stable (bin, sub, field, row) Id, as the intake did.
- **M10 — The title needs a `PickRequest` change.** `dialog_title`
  (path_picker.rs:98) derives the title from `PathDialog` only, so "Choose
  the file holding <flag>" needs a new field. Do not add a `PathDialog`
  variant: that is a schema type. **Fix:** add `purpose: PickPurpose` or
  `title: Option<&'static str>` to `PickRequest`, and update Browse…'s tests
  in the same change. Give the slot types their own id namespace
  (`"secret_load"`) and their own type. Never reuse `PickSlot` or
  `field_id("path_browse", …)`, so `flag_has_waiting_dialog` cannot see the
  other control's slots.
- **M11 — The out-of-scope list is incomplete.** Other content-masked
  fields hold private keys: the md positionals masked by
  `field_masks_private_key_content` (app_window.rs:888-893), and the
  build-descriptor tree `key`/`keys[i]` (masked by `is_xprv_like`;
  FOLLOWUPS:866). Name them under OQ-1 alongside `restore`/`verify-bundle
  --from`, so "every secret field" is not read as covering them.
- **M12 — R4's mitigation is not in place at ship.** R4 says "documented in
  the hover text and the manual", but the manual is only a FOLLOWUP (§8).
  Hover text is not seen before the click, and not at all by keyboard or AT
  users. **Fix:** the post-load note in OQ-4 (below) carries the
  recent-files sentence. For Windows, the GUI already links `windows-rs`
  (B.2 occlusion). A direct `IFileOpenDialog` with `FOS_DONTADDTORECENT`
  is a bounded follow-up, and should be filed as an option next to "ask
  rfd".
- **M13 — "Never in any log line" holds for the GUI's own code only.**
  `RUST_LOG` overrides the filter (main.rs:76). With `zbus=trace`, D-Bus
  portal traffic, which carries the chosen file's URI, may be logged. This
  is unverified and affects Browse… equally. Scope the claim to "the GUI
  logs nothing about it".

## Platform notes (no defect beyond the items above)

- **Unix.** `O_NOFOLLOW` covers only the last component, as the spec
  intends. `O_CLOEXEC` is redundant, since std already sets it. On Linux,
  `O_NONBLOCK` is ignored for regular files.
- **`/proc` files.** `/proc/self/environ` and `cmdline` report size 0 and
  pass steps 1-3. They are then refused by NUL or multi-line, which is
  harmless.
- **macOS.** macOS is covered by the `cfg(unix)` arm. iCloud "dataless"
  files hydrate on read, so they block like a network mount; Cancel
  handles that.
- **The TOCTOU between dialog and open.** It needs write access to the
  user's directory, which already allows changing the file before the
  pick. It adds no new exposure.
- **Recent files (R4) severity.** It is low to moderate. It discloses a
  secret file's path and name, not its contents, and the entry outlives the
  file if the user deletes it. The Windows MRU (`OpenSavePidlMRU`), Quick
  Access and GNOME's recently-used.xbel are the likely carriers. The macOS
  behaviour is unmeasured.

## Open questions — recommendations

- **OQ-1: leave content-masked Text fields out for v1** (agree). Name the
  full out-of-scope list (M11), and pin it with test 18.
- **OQ-2: hover only** (agree), but on macOS and Windows make it a visible
  inline line, not a hover. Do **not** auto-fill the sibling file flag: its
  strip rules differ (M6), and filling it would flip conditionals.
- **OQ-3: refuse for v1** (agree), with a message pointing at "one card or
  share per row". Any later split must feed rows through the same §3.4
  rules per line, and through the intake sort.
- **OQ-4: yes.** Show one transient line after a load: "Loaded. The file is
  still on disk, and your system may list it under recent files." This
  carries R4 and R5, which hover text does not reliably deliver.
- **OQ-5: 4 KiB is right for the raw file.** Refuse a post-strip value over
  4095 bytes, so a load never accepts what Run must refuse (M4).

---

## Round 2 (scoped: fold check + new defects), spec at `43048d3`

**Scope.** Round 2 asked two questions only. Did each fold fix its finding?
Did the fold add a defect? It is not a fresh audit.

**Re-checked against the tree:**
- citations `app_window.rs:870`, `secret_widget.rs:174/214`,
  `path_picker.rs:92/116`, `conditional.rs:1262` (`run_blocker`) and
  `channel_policy.json:30`;
- the channel table's terminators;
- the CI workflows.

**Verdict: NOT GREEN — 0 Critical / 2 Important / 6 Minor.** All 17
round-1 findings are addressed in substance. Two new Important defects come
from the fold itself:
- the undefined "pending" predicate (N1);
- a soundness hole in the `from_utf8_unchecked` choice (N2).

Both have small fixes. After they are folded, a sonnet-tier mechanical
re-check of N1-N8 should be enough.

### Fold check

| finding | fixed? | note |
|---|---|---|
| I1 | yes | The fingerprint covers key, `@N`, subkey or node, length and a keyed hash. The locks now include the slot editor and Sort. Tests 12c-12f and 14 target each mutation path. |
| I2 | yes, with a gap | Run and Copy are blocked (§3.6, test 23). The predicate is undefined; see N1. |
| I3 | yes, with a gap | The writeback uses `mem::replace` plus zeroize, the lookalike intermediates are `Zeroizing`, and §3.7 now states the residue honestly. `from_utf8_unchecked` brings in N2. |
| I4 | yes | `open_regular_nofollow` and `read_capped` split the reader. Tests 7a-7c now fail when their defence is removed. Test 17 is a grep plus a Cargo check, test 8 runs as root, and 15a/15b are added. 7d never runs; see N4. |
| M1 | yes | The path moves into the reader thread, and the slot never holds it. |
| M2 | yes | `cancelled` is checked in the reply and the reader. |
| M3 | yes | `LoadRegistry` is drained in `on_exit`; test 24. |
| M4 | partly | The value cap of 4095 assumes a one-byte terminator, which is wrong; see N3. |
| M5 | yes | `SIBLING_FILE_FLAGS`, 13 fields. |
| M6 | yes | The per-flag rules are stated, and test 20 has expected-difference rows. |
| M7 | yes, with caveats | See N4 and N5. |
| M8 | yes, with a gap | One parked reader per field. Its interaction with the Run block is undefined; see N1. |
| M9 | yes | These sites move to `show_with_id`. |
| M10 | yes | `PickRequest.purpose`, and its own type and namespace. |
| M11 | yes | §1.2 lists the fields; test 18. |
| M12 | yes | The post-load note, and a `FOS_DONTADDTORECENT` FOLLOWUP. |
| M13 | yes | The claim is scoped, with R15. |

### Important (new)

#### N1 — "A load is pending" is undefined, and both obvious readings are harmful

**Evidence.**
- §3.6 blocks Run and Copy, and §3.2 locks add, ✕, `@N` and Sort, "while
  ANY load is pending on a form". The registry holds `Weak<SecretLoadInner>`
  (§3.1).
- §3.2/M8 says that after a Cancel, a parked reader keeps that field's Load
  button disabled until the reader returns. Something must therefore stay
  alive per field after the Cancel. In practice the reader thread holds an
  `Arc` to store its result into.
- If "pending" means "the `Weak` upgrades", one Cancel on a stalled
  NFS/FUSE/iCloud file locks the whole form. Run, Copy, add, ✕ and Sort stay
  disabled until the blocked read returns, which may be never. R2 and test
  15b say Cancel ends the wait, but 15b checks only the Load button, not Run.
- If "pending" means "state is `Waiting`", an answer that has arrived but
  not yet been applied counts as not pending. This happens on a form that is
  not drawn. Run would then be enabled while the field still holds its old
  value. That is safe only by draw-order accident.

**Fix.** Define the predicate in one place. Pending means:
- not `cancelled`;
- and the state is `Waiting`, or `Read` and not yet applied or dropped.

A cancelled slot whose reader is parked is "parked". It disables only that
field's Load button. Extend test 15b so that, after Cancel with the reader
still blocked, Run, Copy, add and ✕ are enabled. Extend test 23 so that an
answer that arrived but was not applied still blocks Run.

#### N2 — The `from_utf8_unchecked` SAFETY argument rests on a swappable seam

**Evidence.**
- §3.3 makes the reader a ctx-installed
  `Arc<dyn Fn(PathBuf) -> Result<Zeroizing<Vec<u8>>, LoadError>>`
  (`install_secret_reader`). Kittest integration tests can only reach it if
  it is `pub`.
- §3.4 puts the §3.5 rules inside `read_secret_file`, the default reader. A
  fake reader therefore returns bytes that were never validated, whether in
  tests or in any later caller.
- §3.7 then calls `String::from_utf8_unchecked` on whatever the reader
  returned. Its SAFETY note claims "§3.5 already validated the bytes, on
  this buffer". That holds only for the default reader. A safe public fn
  that can lead to UB is an unsound API.
- Two-byte terminators: see N3. They are not a factor here.

**Fix.** Make the seam return raw bytes only. Apply the §3.5 rules in the
GUI after the seam, so the rules cannot be swapped out. Carry the result as
a private-constructor newtype `ValidatedSecret(Zeroizing<String>)` built
inside the validator.

Alternatively, drop `unchecked`:
`String::from_utf8(v).unwrap_or_else(|e| { let mut b = e.into_bytes(); b.zeroize(); String::new() })`
is safe, copy-free and needs no SAFETY note.

The first option also makes the widget tests (10, 12) exercise the real
rules, instead of a fake that skips them.

### Minor (new)

- **N3 — The terminator can be two bytes, so a 4095-byte value can still
  refuse at Run.** `channel_table.json` has 95 channels with terminator
  `"\r\n"`, 4 with `"\n"`, 41 with `""` and 29 with `null`.
  `channel_data` appends the terminator (`channels/mod.rs:95`), so a
  4095-byte value on a `\r\n` channel is 4097 bytes, over
  `pipe_payload_max` 4096. The rationale "plus its one-byte terminator" in
  §3.5 is false. **Fix:** set `VALUE_MAX = pipe_payload_max - 2 = 4094`, or
  derive it from the longest terminator in the table. Update test 6's
  boundary to match.
- **N4 — Test 7d has no CI job to run on.** It says "CI windows job", but
  no workflow runs tests on Windows. build.yml's windows and macOS matrix
  rows only `cargo build --release`. As written, the Windows reparse and
  `NotRegular` refusal is untested. **Fix:** add a
  `cargo test --test secret_file_read` step to the windows row, or record
  7d as manual-only with a FOLLOWUP. Do not claim it as CI coverage.
- **N5 — The Windows reparse check is wider than the spec assumes
  (unmeasured).**
  - Refusing *any* `FILE_ATTRIBUTE_REPARSE_POINT` likely refuses every
    OneDrive cloud file, hydrated and "always keep on this device" ones
    included, since they keep their cloud reparse tag. It also refuses
    dedup-volume files. The advice "make the file available offline first"
    may not help.
  - Opening `\\.\NUL` may make `metadata()` fail rather than report
    not-a-file. Test 7d would then see `ReadFailed`, not `NotRegular`.
  - **Fix:** refuse only name-surrogate tags (symlink, junction; via
    `GetFileInformationByHandleEx(FileAttributeTagInfo)`, windows-rs is
    already linked), or measure before promising the message. Map a failed
    handle-metadata call to `NotRegular`.
- **N6 — Dropping the pre-`lstat` in production now opens device nodes.**
  "No pre-lstat; the open itself is the check" is right for the *tested*
  function. But `read_secret_file` now `open`s every non-regular pick, and
  on some devices opening has a side effect: a tape rewind, a serial line
  change, a watchdog being armed. **Fix:** in `read_secret_file`, keep a
  `symlink_metadata` refusal ahead of `open_regular_nofollow`. That makes
  the common case open nothing, and the open-time checks stay the race
  defence, tested directly by 7a-7c.
- **N7 — §3.7 leaves "or `FlagValue` gains zeroize-on-drop" open.** Adding
  `Drop` to `FlagValue` forbids moving fields out of it by pattern, which
  breaks destructuring across the crate. **Fix:** choose the
  `mem::replace` + zeroize-`old` route outright; it alone closes I3. Test 22
  must check the zeroed bytes *before* the buffer is freed, by testing the
  zeroize helper on the value it returns. Reading freed memory would be UB.
- **N8 — Test 6's "growth" bullet does not test growth.** `read_capped`
  takes `impl Read` and has no metadata, so "more bytes than its metadata
  length" is the same as the 4097 case. **Fix:** drop the bullet, or move
  growth to a `read_secret_file`-level test.

### Not defects (checked)

- **The fingerprint's hash.** `RandomState` gives SipHash-1-3 with a random
  per-process key. A 64-bit digest of a secret already held in the same
  process adds no exposure.
- **Identical empty rows.** Their fingerprints can be equal, but the locks
  make a row shift impossible, and the outcome would be the same anyway.
- **`mem::replace` writeback.** Each frame's previous stored value is now
  zeroized before it is dropped. No new un-scrubbed drop appears in the
  writeback.
- **The UTF-8 claim across the strip.** Truncating trailing ASCII CR/LF
  keeps valid UTF-8, so the validation's claim holds across the strip. N2 is
  about the seam, not the strip.

## Round 3 (fold check of round 2) — supplied by the whole-diff review

**Gate order broken.** No separate round 3 was dispatched. The round-2
verdict above was NOT GREEN and asked for a re-check of its fold, but the
implementation commit `f357a86` landed first, against the rule "no code
before R0 is GREEN". The round-3 question, whether N1-N8 were folded, was
answered afterwards by the independent whole-diff review of `482dff0` and
`f357a86`, in its section "R0 round 2 fold check (N1–N8)"
(`design/agent-reports/secret-from-file-whole-diff-review.md`).

**Verdict (taken from that review): GREEN — all of N1-N8 folded.** One
stale sentence remained in the round-1 table (the `from_utf8_unchecked`
mention, the review's M7), corrected with the review's fold. The spec's
status line says GREEN r2 and records the same order.
