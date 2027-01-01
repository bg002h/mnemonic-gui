# SPEC and build plan: the one-click wallet

Status: r5 (2026-12-28), two reviews of this text folded (0 Critical, 3 Important, 6 Minor, 2 Nit; then 0, 1, 3, 1) and three of the build (0, 2, 4, 3; then 0, 1, 0, 3; then 0, 0, 1, 0). Tree: mnemonic-gui `7a12883`. Tool: `mnemonic` 0.116.0, the version
that `pinned-upstream.toml` already names. No pin moves.

**For the implementer.** Every name, text and edge case is decided here. Where something is undecided or
wrong, stop and ask. Texts in quotes are exact. Tests first (section 10), in the order of section 11.

Marks: **[B]** = Brian's words of 2026-12-28. Everything else is a suggestion that was accepted into the
build request, or a detail decided here.

## 1. Goal

One click makes a complete wallet from a seed that lies in a default file **[B]**: mainnet, one signature,
native segwit (`bip84`) **[B]**, account 0, no passphrase. The result is every card string (`ms1`, `mk1`,
`md1`) **[B]** and a wallet file **[B]** for Bitcoin Core and one for Sparrow. Linux only.

The other forms do not change. No form gets a new starting value.

## 2. The three steps, as run with the real tool

Run on 2026-12-28 with `mnemonic` 0.116.0 and the published test words. All exits were 0, the check said
`ok`, the fingerprint was `73c5da0a` and the first address `bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu`.
With other words, or with cards of account 1, step 2 gave `"result":"mismatch"` and exit 1.

| Step | argv | Private input |
|---|---|---|
| 1 make the cards | `mnemonic bundle --network mainnet --scheme bip84 --account 0 --slot @0.phrase=- --json` | stdin: the seed words + `\n` |
| 2 check the cards | `mnemonic verify-bundle --network mainnet --scheme bip84 --account 0 --slot @0.phrase=- --bundle-json /dev/fd/3 --json` | stdin: the seed words + `\n`; fd 3: the stdout of step 1, unchanged |
| 3a Bitcoin Core file | `mnemonic restore --from phrase=- --network mainnet --scheme bip84 --account 0 --expect-fingerprint <fp> --format bitcoin-core --json` | stdin: the seed words + `\n` |
| 3b Sparrow file | as 3a with `--format sparrow` | the same |

`<fp>` is `master_fingerprint` of step 1. No seed is ever on a command line or in an environment variable.

## 3. New files

| File | Holds | Built without `gui`? |
|---|---|---|
| `src/seed_place.rs` | where the seed file lies (section 6) | yes |
| `src/no_swap.rs` | the program without swap (section 7) | yes |
| `src/one_click.rs` | reading the seed, the steps, writing the files (sections 4, 5) | yes |
| `src/one_click_view.rs` | the button, the lines beside it, the help window, the result (section 8) | no, `#[cfg(feature = "gui")]` |
| `src/help/seed_in_ram.rs` | the help text (section 9) | yes |

Declare them in `src/lib.rs` (`help::seed_in_ram` in `src/help/mod.rs`). Code that needs Linux is under
`#[cfg(target_os = "linux")]`, with a stub elsewhere that compiles on Windows and macOS without warnings.

## 4. `src/one_click.rs`: the seed file

```rust
pub const SEED_FILE: &str = "/run/seed/seed.txt";
pub const CORE_FILE: &str = "one-click-wallet-bitcoin-core.json";
pub const SPARROW_FILE: &str = "one-click-wallet-sparrow.json";
```

`pub struct Seed` holds the words, joined by one space, in a private `Zeroizing<String>`; its `Debug` prints
only `Seed`. Its pages are locked: after building the string call `libc::mlock` on its pointer and length,
ignore a failure, and in `Drop` zeroize the string first, then `libc::munlock` the same range. Allocate the
string once with `String::with_capacity(4096)` so that it never moves.

`pub fn read_seed(path: &Path) -> Result<(Seed, SeedPlace), String>`; the `String` is the whole message for the
user. The file is opened once. The order:

1. `std::fs::symlink_metadata(path)`. `NotFound` gives `"There is no file {path}. The ? button beside this one says how to make it."`. Another error gives `"The seed file cannot be read ({kind})."` with the `io::ErrorKind`. A symlink or a non-regular file gives `refused(LoadError::Symlink)` or `refused(LoadError::NotRegular)`, where `refused(e)` is `"The seed file was refused: {e}."` with the existing `Display` of `LoadError`.
2. `secret_file_read::open_regular_nofollow(path)`; an error goes through `refused`.
3. On the open handle: `mode & 0o077 != 0` gives `"Other users of this computer can read or change {path}. To mend that, run \"chmod 600 {path}\"."`. A `uid` that is not `libc::geteuid()` gives `"{path} belongs to another user. Make it again as yourself."`.
4. `seed_place::of_file(&file)`.
5. `read_capped(file)`, then `validate_loaded`; errors go through `refused`.
6. The words: split at ASCII whitespace.
   - The number is not 12, 15, 18, 21 or 24: `"The seed file holds {n} words. A seed has 12, 15, 18, 21 or 24."`
   - A word is not in `bip39::Language::English` (exact, lower case): `"Word {i} in the seed file is not in the English word list. Check its spelling; all letters must be small."` (`i` from 1, the first such word). Never print the word.
   - `bip39::Mnemonic::parse_in_normalized(English, joined)` fails: `"These words do not belong together: at least one is wrong or in the wrong place. Compare every word with your paper or steel copy. Do not just change the last word: that would make another seed."`

Nothing here writes, copies, changes or deletes the seed file.

## 5. `src/one_click.rs`: the run

```rust
pub struct Job { pub seed_file: PathBuf, pub folder: PathBuf, pub shown: SeedStatus }
pub struct Cards { pub fingerprint: String, pub ms1: Zeroizing<String>, pub mk1: Vec<String>, pub md1: Vec<String> }
pub struct Files { pub core: PathBuf, pub sparrow: PathBuf }
pub struct Outcome {
    pub seed_file: PathBuf,
    pub cards: Option<Cards>,
    pub first_address: Option<String>,
    pub files: Option<Files>,
    pub warnings: Vec<String>,
    pub error: Option<String>,
}
pub fn run(job: &Job, program: Result<PathBuf, String>) -> Outcome
```

`Outcome` and `Cards` have a hand-written `Debug` that prints no field. `run` does this, and every failure sets
`error` and returns:

1. **The folder.** `folder` is not an existing directory: `"The folder {folder} does not exist. Choose another one. Nothing was run."`. For each of the two files, in the order Core, Sparrow: if `symlink_metadata` succeeds (a dangling link counts as a file): `"{path} already exists, and this button never replaces a file. Choose another folder. Nothing was run."`. If it fails with anything but `NotFound`: `"The folder {folder} cannot be read ({kind}). Nothing was run."`
2. **The tool.** `program` is what `path_detect::detect("mnemonic")` gave, turned by the caller into `Err("`mnemonic` was not found on the search path. Nothing was run.")` when it is not `Found`. Then the version, once, before the seed is read: `cli_version::probe(program)` and `cli_version::check_reported(schema::mnemonic::SCHEMA.pinned_version, ..)`; an error `e` gives `"{e}. Install {pinned} or newer. Nothing was run."` All steps use this one file.
3. **The seed.** `read_seed`; its message plus `" Nothing was run."`. Then: the place warns (section 6) and `job.shown` is not `SeedStatus::Ready(that place)`: `"The place of the seed file has changed since the window looked. Read the line beside the button, then press it again. Nothing was run."`
4. **Step 1.** Exit 0 and JSON, else fail. Required: `network` = `mainnet`, `template` = `bip84`, `account` = 0, `mode` = `full`, `multisig` = null, `origin_path` = `m/84'/0'/0'`, `master_fingerprint` 8 lower-case hex digits, `ms1` exactly one string that starts with `ms1`, `mk1` and `md1` not empty and every string with its prefix. The stdout is at most 4096 bytes (it goes through a pipe).
5. **Step 2.** Exit 0, JSON, `result` = `ok`, `checks` holds each of `ms1_entropy_match`, `mk1_xpub_match`, `mk1_fingerprint_match`, `mk1_path_match`, `md1_xpub_match`, `md1_origin_match`, and every entry of `checks` has `status` = `ok`. Only now is `cards` set.
6. **Step 3a, 3b.** Exit 0 and JSON. Required in both: `network` = `mainnet`, `master_fingerprint` = the one of step 1, `passphrase_applied` = false, `verification.status` = `verified`, `wallets` has one entry with `wallet_type` = `bip84` and one `first_addresses` that starts with `bc1q`. The `descriptor` and the first address of 3a and 3b are equal. The descriptor starts with `wpkh([<fp>/84'/0'/0']xpub`; the xpub in it (to the next `/`) stands in both `import_payload` strings. Also: the
   Core payload is a JSON array of two entries: `desc` starts with `wpkh([<fp>/84'/0'/0']<xpub>/0/*)#` with `internal` false, and the same with `/1/*)#` and `internal` true. The Sparrow payload has `network` `mainnet`, `policyType` `SINGLE`, `scriptType` `P2WPKH`, and one keystore with `keyDerivation.masterFingerprint` = `<fp>`, `keyDerivation.derivationPath` = `m/84'/0'/0'` and `extendedPublicKey` = the xpub. With every occurrence of the xpub removed (a good xpub can hold `ms1` by chance), neither payload holds `xprv9`, `ms1` or three seed words in a row (`what` = `import_payload` for all of these). Set `first_address`.
7. **Write.** Only after both 3a and 3b are good. Content: `import_payload` plus one `\n` unless it ends in one. `OpenOptions::new().write(true).create_new(true)`, on Unix mode `0o600`, `write_all`, `sync_all`. If the second file or a write fails, remove only the files that this run created. `AlreadyExists`: `"{path} appeared during the run and was left as it is."`, else `"{path} could not be written ({kind})."`; then `" No wallet file was written. The cards below are made and checked."` Set `files` when both stand.

A failed step gives `"Step {n} of 3 failed ({name}): {why}"`, then `"."` unless it already ends in one, then the ending.
The names are `make the cards`, `check the cards`, `write the wallet files`. The endings:

- steps 1 and 2: `" No wallet file was written, and this run shows no card."`
- step 3: `" No wallet file was written. The cards below are made and checked."`

`why`, the first case that holds:

1. The program could not start: `"the program could not run ({kind})"`.
2. It was ended by a signal: `"the program was stopped"`. Exit 0, but the words were not taken whole: the note of `RunResult::notes`.
3. Step 2 with a readable `result` other than `ok`, whatever the exit code, and without stderr: `"the check says {result}"` (`result` cut to its letters and at most 20 characters), then, when there are any, `": "` and the names of the rows that are not `ok`, joined by `", "`; a name that is not `[a-z0-9_]+` is left out.
4. Not exit 0: `"exit {code}"`, then `": "` and the stderr as below, when there is any.
5. Not as required: `"its answer is not as expected ({what})"`. `what` is `length` when the stdout of step 1 is over 4096 bytes, and `JSON` when the stdout does not parse. Otherwise it is the JSON key of the first wrong or missing field, in the order of the list above (nested keys with a dot, such as `verification.status`), or the row name of `checks`. In the struct of step 1 every field is an `Option`, so that a missing one is named.

**Stderr.** `fn speakable(stderr: &[u8], seed: &Seed) -> Option<String>`: lossy text, control characters except
`\n` removed, trimmed, at most 2000 characters. `None` when it holds `ms1`, or any three seed words in their order
with single whitespace between them after folding whitespace. In place of `None` the message says
`"(the program's message is hidden, because it may hold the seed)"`.
`warnings` gets, from every step that ended well, each speakable stderr line that starts with `warning:` or holds
`UNVERIFIED`, except the line that starts with `warning: stdout carries private key material`; no line twice.

**How a step is run.** A `RunPlan` with `argv[0]` = `mnemonic`, a `mask` of `false`, `stdin` and `fds`, through
`runner::run_plan_decoded(&plan, &program)`, on the calling thread (the window's own: `die_with_the_window` needs
it). Build stdin in a `Zeroizing<Vec<u8>>` with its full capacity reserved, never with `format!`. Parse the JSON of
step 1 into a private `#[derive(Deserialize)]` struct, never into `serde_json::Value`, and move `ms1` into
`Zeroizing` with `mem::take`. `RunPlan` and `RunResult` wipe themselves. The stdin copy is dropped after each step. Bindings stay empty.
The seed is read once: a change of the file during the run changes nothing. `Seed` drops when `run` ends.

`pub fn default_folder() -> Option<PathBuf>`: `directories::UserDirs::new()`, its `document_dir()` when that is a
directory, else its `home_dir()`.

## 6. `src/seed_place.rs`

```rust
pub enum SeedPlace { EncryptedRam, NoSwapRam, PlainRam, Elsewhere }   // Clone, Copy, Debug, PartialEq, Eq
impl SeedPlace { pub fn warning(self) -> Option<&'static str> }
pub enum SeedStatus { Missing, Refused(String), Ready(SeedPlace) }     // Clone, Debug, PartialEq, Eq
pub fn of_file(file: &File) -> SeedPlace
pub fn look(path: &Path) -> SeedStatus
pub fn classify(mountinfo: &str, mount_id: u64, sys: &Path) -> SeedPlace
```

`of_file`: the mount id from `libc::syscall(SYS_statx, fd, c"".as_ptr(), AT_EMPTY_PATH, STATX_MNT_ID, ..)` (not `libc::statx`: the releases link an old glibc without it), `stx_mnt_id` when
`stx_mask` has that bit, otherwise `mnt_id:` from `/proc/self/fdinfo/<fd>` (closed to the program on kernels before
5.14, since it is not dumpable); `/proc/self/mountinfo`, and `classify(.., Path::new("/sys"))`.
Anything that cannot be read is `Elsewhere`.

`classify`: one line of mountinfo is `id parent major:minor root mountpoint options [tags..] - fstype source
superoptions`; the mount point has `\040`, `\011`, `\012`, `\134` for space, tab, line feed and backslash. For the
line with `mount_id`:

- `ramfs`: `NoSwapRam`.
- `tmpfs`: `NoSwapRam` when the super options, split at `,`, hold `noswap`, else `PlainRam`.
- otherwise `EncryptedRam` when all of these hold, else `Elsewhere`: `{sys}/dev/block/{major:minor}/dm/uuid` starts with `CRYPT-PLAIN-` or `CRYPT-LUKS`; `{sys}/dev/block/{major:minor}/slaves` has exactly one entry and its name starts with `loop`; `{sys}/block/{loop}/loop/backing_file` is an absolute path that does not end in ` (deleted)`; and the mount that holds that path is a `tmpfs` or `ramfs`. The mount that holds a path is the one with the longest mount point that is the path or a parent of it by whole components; of equal ones the last line wins.

`look` never reads the content: `open` with `O_PATH | O_NOFOLLOW | O_CLOEXEC`, then `metadata` on the handle.
`NotFound` gives `Missing`. The same refusals as section 4 steps 1 and 3 give `Refused(message)`. Else
`Ready(of_file(..))`.

`warning`: `EncryptedRam` and `NoSwapRam` have none.

- `PlainRam`: `"Warning: the seed file is in RAM, but not encrypted. When memory runs short, Linux may write it to the disk. The ? button says how to make a safe place."`
- `Elsewhere`: `"Warning: the seed file is not in an encrypted RAM folder. It may stay readable on a disk, even after you delete it. The ? button says how to make a safe place."`

## 7. `src/no_swap.rs`: the program without swap

The tools inherit the program's control group, so one setting serves all.

```rust
pub fn guarded() -> bool
pub fn guarded_in(cgroup: &str, root: &Path) -> bool
pub fn swap_is_on(swaps: &str) -> bool
pub fn start_without_swap()
pub fn needs_notice() -> bool
```

- `guarded_in`: the line of `/proc/self/cgroup` that starts with `0::`; its path must start with `/` and hold no `..`. From `{root}{path}` up to but not including `root`: one `memory.swap.max` that reads `0` after trimming gives true. `guarded` uses `/proc/self/cgroup` and `/sys/fs/cgroup`.
- `swap_is_on`: `/proc/swaps` has a line after its heading.
- `needs_notice`: `!guarded()` and `/proc/swaps` says that swap is on (or cannot be read).
- `start_without_swap`, on Linux only, called in `main` right after `silence_wayland_log()` and the parsing of the command line, before any thread, window or saved form:
  1. Return when `guarded()`, or when the variable `MNEMONIC_GUI_SWAP_TRIED` is set. Return too when it cannot work, so that no start waits for nothing: `/sys/fs/cgroup/cgroup.controllers` cannot be read or does not hold the word `memory` (`fn can_forbid_swap(controllers: &str) -> bool`, words split at whitespace), or the link `/proc/self/ns/pid` cannot be read or is not `pid:[4026531836]`, the kernel's fixed number of the first process-number space (`fn first_pid_space(link: &str) -> bool`; in a container the number of this process names another one outside). Both functions are `pub` for the tests. `NSpid:` in `/proc/self/status` does not do: a container with its own `/proc` shows one number.
  2. Run, with stdin, stdout and stderr null, killed after 3 seconds:
     `busctl --user --timeout=2 call org.freedesktop.systemd1 /org/freedesktop/systemd1 org.freedesktop.systemd1.Manager StartTransientUnit ssa(sv)a(sa(sv)) mnemonic-gui-<pid>.scope fail 2 PIDs au 1 <pid> MemorySwapMax t 0 0`
     (each word one argument). This moves the running program into a scope of its own; a failure changes nothing.
  3. If it ended with 0, look at `guarded()` every 20 ms for at most 2 seconds. Stop at once when the program is in the new scope (the `0::` line of `/proc/self/cgroup` ends in `/mnemonic-gui-<pid>.scope`) and that group has no file `memory.swap.max`.
  4. If guarded, set `MNEMONIC_GUI_SWAP_TRIED=1` and `exec` `std::env::current_exe()` with the same arguments, so that no memory from before the move is used. If `exec` returns, set SIGPIPE to `SIG_IGN` again (`Command::exec` has set it to the default) and go on.

Nothing is printed. The notice of section 8 says when it did not work.

## 8. The window: `src/one_click_view.rs` and `src/app_window.rs`

**Place.** On the `mnemonic` tab, form `bundle` (the form that a fresh start opens), first inside the form's scroll
area, before the flag widgets, in an `egui::Frame::group`. Nowhere else.

```rust
pub struct OneClick {
    pub seed_file: PathBuf,         // SEED_FILE; tests set another
    pub folder: Option<PathBuf>,    // default_folder()
    pub check_swap: bool,           // false in new_headless, true in new
    pub outcome: Option<Outcome>,
    pub refused: Option<Outcome>,   // a newer press that made no cards (see "The result")
    pub help_open: bool,
    // private: the status, the swap notice, when they were taken, the folder answer
}
pub enum Asked { Run(Job) }
impl OneClick { pub fn new() -> Self }
impl Default for OneClick   // calls new()
pub fn show(ui: &mut egui::Ui, one: &mut OneClick) -> Option<Asked>
pub fn show_help(ctx: &egui::Context, one: &mut OneClick)
pub fn show_outcome(ui: &mut egui::Ui, outcome: &Outcome, reveal: &mut bool) -> Option<Zeroizing<String>>
```

`show` fills the `Job` of `Asked::Run` from `seed_file`, `folder` and the status that it drew in this frame.
`OneClick::new()` sets `seed_file = SEED_FILE`, `folder = default_folder()`, `check_swap = false`, the rest empty.
`MnemonicGuiApp` gets `pub one_click: OneClick`; `new_headless` calls `OneClick::new()`, and `new` then sets
`check_swap = true` on the result.

The parts of the group, from the top:

1. A row: `ui.strong("One-click wallet")`, the button `"Make the wallet"`, a small button `"?"` whose accessible name and hover text are `"How to keep the seed file in RAM"`, and the button `"Change folder…"`.
2. `"Mainnet, native segwit, one signature, account 0, no passphrase. Seed from {seed_file}."`
3. `"If your seed has a passphrase, don't use this button: it would make a different wallet."`
4. `"The two wallet files go to {folder}. They hold no seed. An existing file is never replaced. The form below is not used."`, or without a folder `"Choose a folder for the two wallet files first."` (then the button is off).
5. The status of the seed file: `Missing`: weak, `"There is no seed file yet. The ? button says how to make one."`; `Refused(m)`: amber, `m`; `Ready(p)` with a warning: amber, the warning; without: weak, `"The seed file is there, in RAM only."`
6. Only when `check_swap` and `needs_notice()`: amber, `"This program could not switch swap off for itself. When memory runs short, the seed could reach the disk from its memory. To prevent that, run: sudo swapoff -a"`

Amber is `Color32::from_rgb(220, 165, 0)`. Status and swap notice are taken at the first frame and again when more
than one second has passed. All lines wrap.

**Not Linux** (`!secret_file::secrets_enabled(ctx)`): the button is off, its disabled hover text and a weak line in
place of 5 and 6 are `"This button works on Linux only for now."`; `"Change folder…"` is off too.

**Change folder.** `path_picker::picker_for(ctx).pick(PickRequest { dialog: PathDialog::Directory, flag: "wallet files", start_dir: folder.clone(), file_name: None, purpose: PickPurpose::Browse }, ..)`. The answer goes into an `Arc<Mutex<Option<Option<PathBuf>>>>` and asks for a repaint; the next frame takes it. A private `folder_waiting: bool` keeps `"Change folder…"` off until any answer came, a cancel too. A cancelled dialog changes nothing.

**The click.** One click runs; no confirm window (lines 2 and 3 take its place, for this button only). In
`app_window.rs`, after the central panel: `drop_questions()`, `self.stopped_run = None`, `clear_result()`, then
`form_now = None` (so that `result_of` stays empty), `one_click::run` in the same frame, `outcome = Some(..)`, `result_no += 1`, and `ctx.request_repaint()`.
`secret_widget::clear_revealed_field(ctx)` as in Run.
**A second click of a double-click** comes in the frame after the run and must not wipe the result: after the run
`app_window.rs` calls `self.one_click.run_ended()`, which stores `Instant::now()` in a private
`ended: Option<Instant>`. In `show`, a click on `Make the wallet` counts only when `ended` is `None` or more than
`const DEAF: Duration = Duration::from_secs(1)` ago. The button does not change its look.

**The result** stands in the result area, in place of `last_run`. When a press makes no cards and an earlier outcome with cards is on the screen, the earlier one stays whole (moved, never copied; its seed card hidden again), and above it stand the new error in red, the warnings of that press in amber (both from `refused`) and `"The result of the earlier run is still below."`; a further such press replaces that error and those warnings. A new outcome with cards replaces both, and whatever drops the result drops both. `clear_result()` also sets
`one_click.outcome = None`. `has_result`, the `Clear result` button, and the copy question also count the outcome;
an outcome shows before the `last_run_error` and `last_run` branches and in place of `"(no run yet)"`. A normal run
clears it, since it calls `clear_result()`. The switches `show command-line`, `show stdout` and `show stderr` do not
change it. `on_exit` wipes it through `clear_result()`. Nothing of `OneClick` is in `PersistedState`.

`show_outcome`, from the top; parts that are `None` are left out:

1. `error`: red (220, 60, 60). Without an error: green (60, 180, 75), `"Done. The cards are made and checked, and the wallet files are written."`
2. Each of `warnings`: amber.
3. When there are cards: the line 2 of the group again, then `"Fingerprint: {fp}"`, and with an address `"First address: {address}"`.
4. With files: `"Wallet file for Bitcoin Core: {core}"` with the button `"Copy the command for Bitcoin Core's console"` beside it, `"To use it, make a new wallet in Bitcoin Core with private keys disabled. Then paste the copied command in Window > Console, with that wallet chosen. In a terminal it is: bitcoin-cli -rpcwallet=NAME importdescriptors \"$(cat 'FILE')\""` (`NAME` stays as written; `FILE` is the path of `{core}`, with each `'` written `'\''` and each `\` written `'\\'`, so that bash, zsh and fish read one word), `"Wallet file for Sparrow: {sparrow}"`, `"To use it, choose File > Import Wallet in Sparrow. Scroll down to \"Sparrow\" and press its \"Import File...\" button."`, `"Neither file holds the seed. Whoever has one can see all your addresses and amounts, but cannot spend."`
5. When there are cards: `"Key card (mk1)"` with the button `"Copy mk1"` and the strings, one per line, monospace, selectable; `"Wallet card (md1)"` with `"Copy md1"` in the same way; then `"Seed card (ms1): whoever has it can spend everything"` with the check box `"reveal"` and the button `"Copy ms1"`. Masked it is `output_secrecy::mask_text`; revealed it is monospace and not selectable.
6. When a seed was read or not, always last: `"This program did not change or delete the seed file {seed_file}."`

`Copy the command for Bitcoin Core's console` copies at once `importdescriptors "`, then the payload without its line breaks and leading blanks, with a `\` before each `"` and each `\`, then `"`.
`Copy mk1` and `Copy md1` copy at once, lines joined by `\n`. `Copy ms1` returns the text; the caller puts it into
`copy_warn`, so that the existing question is asked first. `reveal` is the app's `reveal_output`.

`show_help`: an `egui::Window` with the title `"Keep the seed file in RAM"`, closable, scrolling, at most the screen
less 48 points each way. Paragraphs are labels, command blocks are monospace with a `"Copy"` button each. It needs no
network. It is drawn whenever `help_open`, and closes when the form is left.

## 9. The help text: `src/help/seed_in_ram.rs`

`pub enum Part { Text(&'static str), Commands(&'static str) }` and `pub const PARTS: &[Part]`. The text **[B asked for
it]** is the draft of the build request, step 4 fitted to the button:

T: `Keep your seed file in memory only (Linux)`
T: `These steps make a small encrypted folder that exists only in memory. Its key is random and never shown or saved, so nobody can open the folder again once it is closed or the power is off. Keep your seed on paper or steel too. You need administrator rights and the cryptsetup program.`
T: `1. Make the folder.`
C:
```
sudo mkdir -p -m 700 /run/seedbox /run/seedbox/ram
sudo mount -t tmpfs -o size=64m,mode=0700 tmpfs /run/seedbox/ram
sudo truncate -s 48M /run/seedbox/ram/box
sudo cryptsetup open --type plain --cipher aes-xts-plain64 --key-size 512 --key-file /dev/urandom /run/seedbox/ram/box seedbox
sudo mkfs.ext4 -q /dev/mapper/seedbox
sudo mkdir -p /run/seed
sudo mount -o nosuid,nodev,noexec /dev/mapper/seedbox /run/seed
sudo chown "$USER": /run/seed
sudo chmod 700 /run/seed
```
T: `2. Check it. The source should read /dev/mapper/seedbox. If nothing shows, stop and do not write the seed.`
C: `findmnt /run/seed`
T: `3. Write the seed file. First switch swap off, so that the words cannot reach the disk from the memory of the terminal. Swap comes back at the next start.`
C: `sudo swapoff -a`
T: `If it reports an error, close other programs and run it again before you type the words. Then run this and type the words twice, each time on one line with Enter at the end. They do not show while you type, and they do not go into your shell's history.`
C:
```
sh -c 'umask 077; trap "stty echo" EXIT; trap "exit 1" INT; stty -echo
echo "Type the words on one line:"; read -r a
echo "Type them again:"; read -r b
if [ -z "$a" ] || [ "$a" != "$b" ]; then echo "The two lines are empty or differ. Nothing was written."
else printf "%s\n" "$a" > /run/seed/seed.txt && echo "Written."; fi'
```
T: `The button finds most mistakes in the words, but not every one. If you know the fingerprint or the first address of this wallet, compare it with the result.`
T: `4. Press "Make the wallet". Save anything that holds the seed, such as the ms1 seed card, only in /run/seed. The wallet files hold no seed, so they can go to a folder that lasts.`
T: `5. Press "Clear result". If you copied the ms1 seed card, copy something else and delete the card from your clipboard history if you have one. Then close the folder. Everything in it is gone for good. If a command says the folder is busy, close the programs that use it and run all three again.`
C:
```
sudo umount /run/seed
sudo cryptsetup close seedbox
sudo umount /run/seedbox/ram
```
T: `Do not hibernate while the folder is open. Hibernation copies memory to the disk, with the seed and the key in it. Some laptops do that by themselves after a while with the lid closed. Ordinary sleep keeps everything in memory.`

## 10. Tests

Only the published test words (`abandon` eleven times, `about`; for "other words" the published
`legal winner thank year wave sausage worth useful legal winner thank yellow`).

**`tests/one_click.rs`** (Linux; a fake `mnemonic` = a shell script in a temporary folder that answers
`--version`, `--help` and the four calls from files beside it, and logs its argv, environment and a line per call):

1. Good run: 4 calls in order with exactly the argv of section 2; both files with the exact payloads, mode 0600; cards, address and fingerprint set; no error.
2. Step 2 says `mismatch` with exit 1; says `mismatch` with exit 0; says `ok` without `mk1_xpub_match`; says `ok` with one row `fail`: each names step 2, no file is written, `cards` is `None`, step 3 is not called.
3. Step 1, 3a and 3b end with exit 2; step 3b gives another first address, another descriptor, `passphrase_applied` true: the step is named, no file; for step 3 the cards are there. The same for a Core payload with `pkh(`, a Sparrow payload with `scriptType` `P2PKH`, and a payload with an added `xprv9` text. A made-up xpub text that holds `ms1`, the same in all answers: the run succeeds.
4. The Core file exists; the Sparrow file exists; it is a dangling link: refused, no call at all, its bytes unchanged.
5. The Sparrow file appears during step 3b (the script makes it): it is left, and the Core file of this run is gone.
6. Refused before step 1, each with its exact message: no file, empty file, two lines, a misspelled word, a wrong last word, 11 words, a link, a directory, mode 0644, mode 0640. The misspelled word is not in the message.
7. The seed file is replaced by the other words during step 1 (the script does it): all four stdins hold the first words.
8. `mnemonic 0.1.0`, and a program that is not `mnemonic`: refused, only `--version` was called, and no seed is read (the seed file is missing and the message is still the version's).
9. After a good run and after every failing one: no three seed words in a row are in any argv, environment, written file, `Outcome` message or `Debug` text. A fake that prints the seed, and one that prints an `ms1`, to stderr with exit 2: the message is hidden.
10. A place that warns while `shown` said something else: refused before step 1.

**`tests/seed_place.rs`**: `classify` on made-up mountinfo and a made-up `sys` tree for: the help text's folder, `noswap`, plain tmpfs, ramfs, ext4 on a disk, LUKS on a disk, a `CRYPT-VERITY-` device over a loop on tmpfs, dm-crypt over a loop whose file is on ext4, a deleted backing file, a mount point with a space, two mounts on one point, an unknown id. `look` for: missing, link, directory, mode 0644, a good file.

**`tests/no_swap.rs`**: `guarded_in` for `0` in the own group, `0` in a parent, `max`, no file, a version 1 group file, a path with `..`; `swap_is_on` with and without a device.

**`tests/one_click_realcli.rs`** (needs `MNEMONIC_BIN`; it panics with a clear message when it is unset, as `tests/secret_file_realcli.rs` does; no `#[ignore]`, since CI's schema-mirror job runs every test with it set): the whole run with the real tool. Fingerprint `73c5da0a`, first address `bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu`. With the `bitcoin` crate only, and without the tool: the xpub from the Core file, from the Sparrow file and derived from the seed (`Seed` for the test words is the constant hex from BIP-39's vectors with an empty passphrase, `5eb00bbddcf069084889a8ab9155568165f5c453ccb85e70811aaed6f6da5fc19a5ac40b389cd370d086206dec8aa6c43daea6690f20ad3d8d48b2d2ce9e38e4`) at `m/84'/0'/0'` are equal, and `0/0` as P2WPKH on mainnet is the address. The `mk1` card is decoded with the `mk_codec` crate and holds the same xpub.

**`tests/one_click_window.rs`** (kittest, the pattern of `tests/hunt_common`): the group stands on `mnemonic bundle` and on no other form; lines 2 and 3 show before and after a run; one click on `Make the wallet` runs without `Confirm secret-bearing run` (fake tool on a `PATH` set for that test process only, all such cases in one test function); `mk1` and `md1` show, `ms1` does not until `reveal`; `Copy ms1` asks first; `Clear result`, another form and another tab remove the result; the help window opens and holds every part; with the OS override `windows` the button is off and says why; the saved state (`build_persisted_state` through a save) holds no word of the seed, no `ms1`, no path of this button; without a folder the button is off; existing `journey_i1_run_bar` stays green.

Also (from the review of the build): (a) two clicks on `Make the wallet` in frames that follow each other: the good result stands and the tool got one run of calls; after 1.1 s a click runs again; (b) the line of each status: a 0600 seed file in a temporary folder on a disk or tmpfs shows the exact warning that `look` of that file gives (never `"The seed file is there, in RAM only."`), mode 0644 the exact refusal, no file the `Missing` line; (c) the swap notice shows when it should: `pub notice: fn() -> bool` in `OneClick`, `no_swap::needs_notice` in `new()`, is what `show` calls when `check_swap` is set, and the test puts in a function that gives true, then one that gives false; (d) a click while a `Confirm secret-bearing run` window is open closes that window, and nothing of it runs later.

**`tests/no_swap.rs`** also holds `can_forbid_swap` and `first_pid_space`, each true and false (`first_pid_space` also for `pid:[4026532302]` and an empty text), and two process tests. The first: the program (`env!("CARGO_BIN_EXE_mnemonic-gui")`) with `--version` and a fake `busctl` first on `PATH` that writes a file: the file is not there afterwards. The second: the program without arguments, with the same fake `busctl` (it ends with 1), with `HOME` and the `XDG_*` folders in a temporary folder and without `DISPLAY`, `WAYLAND_DISPLAY`, `WAYLAND_SOCKET` and `MNEMONIC_GUI_SWAP_TRIED`, so that it opens no window and ends by itself: the file is there. Where `guarded()` holds or one of the two functions says no for this system, the second test prints why and returns. A child that has not ended after 30 seconds is killed and the test fails.

**`tests/one_click_vm.rs`**, all `#[ignore]`, run by hand in a virtual machine as an ordinary user with a systemd session: `vm_places` (the four places from the environment variables `VM_ENCRYPTED`, `VM_NOSWAP`, `VM_PLAIN`, `VM_DISK`), `vm_no_swap` (`start_without_swap` then `guarded()`), `vm_run` (the whole run with `MNEMONIC_BIN`), and `vm_swap_scan`: needs `VM_SWAP_DEVICE`, readable by the user. It is
started twice by hand, with `VM_GUARD=1` (it calls `start_without_swap`) and `VM_GUARD=0` (it does not, as the
control). The seed file lies in
`VM_ENCRYPTED`, copied there with `install -m 600` so that no shell or editor holds the words. It holds a `Seed` and
does one whole run; then a child process outside the scope (`systemd-run --user
--scope --quiet` of `python3`, holding pages that each start with the marker `one-click-filler-`) fills memory until
`/proc/swaps` shows at least 200 MB used; then it reads the whole device and prints how often it finds the filler
marker, three seed words in a row, and the `ms1` string. Guarded: marker found, the other two never. The control run
is only reported, since what Linux swaps out is its own choice. Before each run the swap device is overwritten with
zeros and made again.

Snapshots: the tutorial harness sets `app.one_click.folder = Some("/home/user/Documents".into())`. The pictures that show the `bundle` form change; regenerate only those, look at each. The steps `tut-j1-01` and `tut-j2-07` get a scroll of -600, so that the slot rows, now lower, stand in a second picture.

## 11. Order of the build

1. `seed_place`, `no_swap`, with their tests. 2. `one_click` with `tests/one_click.rs` and the real-tool test.
3. `help/seed_in_ram`, `one_click_view`, the changes in `app_window.rs` and `main.rs`, the window tests.
4. The virtual machine tests. 5. Snapshots. 6. `CHANGELOG.md` under `Unreleased`, `design/FOLLOWUPS.md`.
After each: `cargo clippy --all-targets -- -D warnings`, `cargo clippy --no-default-features -- -D warnings`.
At the end: the whole test suite, and `cargo check --locked` with Rust 1.88.0. Do not touch `README.md`,
`.github/`, `Cargo.toml`, `Cargo.lock` or `pinned-upstream.toml`.

CHANGELOG lines: `- **New on Linux: "Make the wallet" on the Bundle form.** One click reads a seed from /run/seed/seed.txt and makes a mainnet, native segwit, single-signature wallet (account 0, no passphrase): the three kinds of card strings, checked, and a wallet file each for Bitcoin Core and Sparrow. The ? button beside it says how to keep the seed file in an encrypted folder in RAM.` and `- On Linux the program asks systemd to run it without swap, so that a seed in its memory does not reach the disk. It says so beside the button when that did not work.`

FOLLOWUPS: `gui-one-click-manual` (grade M, docs): the toolkit's GUI manual has no page on the button yet. With a `Companion:` line; the toolkit's own entry is filed separately.

## 12. Left out

A passphrase, another network, scheme or account, another seed file, other languages than English, deleting the
seed file, Windows and macOS, and the change of the forms. The short-lived read buffer and stdin copies are wiped but
not locked; section 7 covers them. The help text's commands are run as printed in the virtual machine, not on a
desktop: no desktop is at hand, and the pull request says so.
