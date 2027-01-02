# mnemonic-gui

> **Not version 1 yet.** This software has not reached v1 and has not been
> formally released. Every version published so far is an early build, including
> those that GitHub or this page calls a release. Backward compatibility is not
> guaranteed: a later build may change commands, file formats and card formats,
> and may not read what an earlier one made. Nor is it guaranteed that the
> software and its downloads stay available.

Cross-platform GUI overlay for the m-format constellation CLIs (`mnemonic`,
`md`, `ms`, `mk`, `mr`, `mt`, `me`). Built with [`egui`](https://github.com/emilk/egui); a
single binary per platform (Linux x86_64/aarch64, macOS x86_64/ARM,
Windows x86_64). The Linux builds are gnu builds and link
the system glibc dynamically (2.34 or newer: RHEL 9, Ubuntu
22.04, Debian 12).

`mnemonic-gui` is a strict overlay — it assembles command-line invocations
from form input, runs the underlying CLI as a subprocess, and renders stdout
+ stderr verbatim. It does NOT parse, transform, or interpret CLI output
beyond display. The CLI remains the byte-exact source of truth.

## Status

The latest release is `mnemonic-gui-v0.78.0` (2027-01-01). This checkout tracks
`mnemonic-toolkit-v0.119.0`. The GUI is a mature cross-platform overlay for
all seven constellation CLIs (`mnemonic` / `md` / `ms` / `mk` / `mr` / `mt` / `me`): every
subcommand is form-driven from a hand-maintained `gui-schema` mirror, guarded
by a schema flag-name/defaults/choices drift gate plus `egui_kittest`
render-snapshot tests across the form surface. CI runs on every push to
`master`, on release tags, daily at 08:30 UTC and by manual dispatch.
On pull requests only the `schema-mirror`
workflow runs, so the other gates run after a merge.

Recent releases:

- **v0.78.0** — pins `mk` 0.26.0, `mt` 0.7.0 and `me` 0.19.0. **`mt encode`
  makes no strings when no node can check the signatures, unless `--offline`
  is ticked, and this window never saves that tick.** `mk encode` has a box
  `--short-path`, and `mt encode` and `me sysw-pack` a field `--parent`. See
  CHANGELOG.
- **v0.77.0** — pins `mnemonic` 0.118.0. **`md1` cards with keys hold the parent
  fingerprint of each key. The programs that this window names do not read such
  cards made by earlier releases, and earlier releases do not read the new
  ones.** The window reads key cards (`mk1`) whose path is in the short form.
  Earlier releases refuse such a card. See CHANGELOG.
- **v0.76.0** — pins `mnemonic` 0.117.0. On Linux, **"Make the wallet"** on the
  Bundle form makes a single-signature wallet from a seed file in one click.
  **Earlier versions let `--taproot-internal-key @N` give one person the whole
  wallet without saying so, and could put a private key on a command line:
  read the top of the CHANGELOG if you used Export wallet with a taproot
  multisig, "Edit as tree…", `ms decode` or `ms derive`.** See CHANGELOG.
- **v0.75.0** — pins 2026-12-26's releases of `mnemonic`, `md`, `mk` and `me`.
  **Key cards (`mk1`) made by earlier releases are not read any more**: every
  key card now names the wallet that it belongs to, so make your key cards again
  and keep the old cards and programs until the new ones are checked. See
  CHANGELOG.
- **v0.74.0** — pins 2026-12-25's releases of all seven tools. **Earlier
  versions could send account 0 for the account you entered, and could drop a
  multisig key after a restart: compare the first address of a bundle made with
  another account, and the number of keys of a multisig, with your wallet. The
  `tiered-recovery` scheme now makes other addresses from the same keys.** See
  CHANGELOG.
- **v0.73.1** — no form chooses a part of your wallet any more: the network,
  the scheme, the address type, the path family and the number of signatures
  wait for you. **A number of signatures entered before the keys was lowered
  without a word (3-of-3 could become 1-of-3); if you made a wallet of several
  keys with an earlier version, check how many signatures it needs.** See
  CHANGELOG.
- **v0.73.0** — pins 2026-12-23's releases of all seven tools. **`md1` and
  `mr1` cards made by earlier releases are not read any more**, so install all
  seven tools before you make any card, and keep your old cards and old
  programs until the new cards are made and checked. Export wallet and Restore
  write with `--out`; "Replace it?" now does what it says. See CHANGELOG.
- **v0.72.0** — md-cli v0.24.0 and mk-cli v0.20.0 pins; see CHANGELOG.
- **v0.71.0** — seeds you type are now shown as you type them, in every field
  that takes a seed (BIP-39 words, `ms1` cards and shares, entropy hex, SeedQR
  digits, WIF, minikey, BIP-38 strings, the `me` and `mt` stdin fields and the
  rest), with no reveal button on those fields. Passphrase fields
  (`--passphrase`, `--bip38-passphrase`, `--decrypt-password`) stay masked with
  the hold-to-reveal eye. A seed is still never saved, never on the command
  line on Linux and never shown in the run-confirm modal, the `argv:` echo or a
  copied command. No pin, form, flag or default changes.
- **v0.70.0** — re-pinned to toolkit `v0.111.0` (md `v0.23.0`, ms `v0.24.0` and
  mk `v0.19.0` stay), so a secret-bearing Run now refuses a `mnemonic` older
  than 0.111.0 and the label reads `Pinned: mnemonic 0.111.0`. No form, flag or
  default changes. The new `mnemonic` refuses to overwrite an existing
  `--output` / `--json-out` file, refuses a wallet id it cannot check, and
  reads `--ms1 @env:VAR` in Inspect. The GUI's linked toolkit library now
  resolves `ms-codec` 0.10.3, and the pinned `mnemonic` 0.111.0 carries the
  ms-shares split fix.
- **v0.69.0** — re-pinned to ms `v0.24.0` (toolkit `v0.110.0`, md `v0.23.0`
  and mk `v0.19.0` stay), so a secret-bearing Run now refuses an `ms` older
  than 0.24.0. No form, flag or default changes; the one change you see is that
  the `ms hashlock` card names ms-cli 0.24.0. `serde_json` is updated to 1.0.157
  for two security advisories (RUSTSEC-2026-0649, RUSTSEC-2026-0650).
- **v0.68.0** — security fixes; no pin changes. No secret goes on any child's
  command line, on any OS. On Linux a secret goes by stdin, else a pipe fd,
  else a child-only environment entry. On macOS and Windows every secret field
  on every tab is disabled, so a run that needs a secret cannot be done there;
  public forms still run, and a field that has a sibling file flag points to
  it. A phrase typed under a public label is no longer saved or sent. Private
  output of the `ms` verbs that print secrets and of the mnemonic verbs the toolkit calls private
  is masked until "reveal", and a "Clear result" button drops it at once.
- **v0.67.0** — three new tabs, `mr` (step 1 only), `mt` and `me`, so seven CLIs
  in all; a masked stdin field for the `mt` and `me` verbs that read a secret
  from stdin; masked output for `mt encode`, `mt decode`, `me ndef --hex` /
  `--base64` and `me sysw show`; an identity probe at launch for all seven
  tabs. New pins: mt `mt-cli-v0.4.0`, me `v0.15.0`, mr `mr-cli-v0.1.0-alpha.3`;
  the other four are unchanged. `mr` has no public install (see Install).
- **v0.66.0** — re-pinned to ms `v0.23.0` (toolkit `v0.110.0`, md `v0.23.0`
  and mk `v0.19.0` stay), so a secret-bearing Run now refuses an `ms` older
  than 0.23.0; a "Replace?" question at Run when an output file already
  exists; "Load from file…" beside every secret field; a "Browse…" button
  beside every path field; "Cards (any kind)" on `inspect`, `repair` and
  `verify-bundle`.
- **v0.65.0** — re-pinned to toolkit `v0.110.0`, md `v0.23.0`, ms `v0.22.0`,
  mk `v0.19.0`; the `md repair`, `mk repair` forms and the `mk encode`
  `--force-chunked` / `--force-long-code`, `md encode --force-long-code` and
  `mnemonic export-wallet --language` flags are gone because the CLIs hide
  them, so 66 forms in all; `md compose --path` is now `--spend-path`.
  The `mnemonic repair` form gained mt1 support and file input and output
  with toolkit 0.109.0.
- **v0.64.0** — re-pinned to toolkit `v0.108.0`, md `v0.22.1`, ms `v0.22.0`,
  mk `v0.18.0`; each md1, ms1 and mk1 string printed once; `mk inspect --in`
  surfaced; `mk encode --separator` is `space` only; two new forms
  (`mnemonic xpub-search address-of-seed` and `mnemonic verify-nonce`), so 68
  in all; `md address` and `md descriptor` gain `--allow-invalid-miniscript`,
  a checkbox that asks you to confirm.
- **v0.63.1** — the first release whose `SHA256SUMS` is minisign-signed (key
  EF2B8D34D8409754); no functional change, pins unchanged.
- **v0.63.0** — every secret goes to the CLI over a private channel on Linux
  (`@env:`, stdin or a pipe fd, chosen from measured data); five new forms
  (`md compose` / `shape-key` / `descriptor` / `decompose`, `ms hashlock`);
  re-pinned to toolkit `v0.105.1` and ms `v0.20.1` (F-687).
- **v0.60.0** — **SECURITY**: re-pins the toolkit `v0.75.0` → `v0.91.0`, which
  fixes a BIP-322 signature-verification flaw where `verify-message` reported
  VALID for a key that does not control the challenged address. The GUI was
  exposed transitively via the old pin (`bip322` 0.0.10, now yanked upstream).
- **v0.59.0** — a distinct amber **VERIFY-ME** badge for the toolkit's exit-4
  class (a bundle/seed mismatch, a bounded-distance BCH repair candidate, or a
  pathless/dead-card partial decode whose origin is unspecified) + test-hardening.
- **v0.58.0** — constellation-eval funds-safety fixes for the recovery-form run
  surface: nested-subcommand argv routing (F5) and an inference-dropdown
  false-negative on `xpub-search address-of-xpub` (F6).
- **v0.57.0** — secret reveal-toggle, `restore --template (none)`, and a tutorial
  re-drive.

See [`CHANGELOG.md`](CHANGELOG.md) for full release notes and
[`design/agent-reports/`](design/agent-reports/) for phase-by-phase build logs.

## Install

The fastest path is the constellation installer in the toolkit repo,
which installs the GUI + six sibling CLIs (`mnemonic`, `md`, `ms`, `mk`,
`mt`, `me`) at a pin-coherent set of tags. It does not install `mr`, which
has no release archive: install it with the `cargo install` line below. The
`mr` tab stays disabled until an `mr` that passes the identity probe is on
`PATH`:

```sh
sh -c "$(curl -fsSL https://raw.githubusercontent.com/bg002h/mnemonic-toolkit/master/scripts/install.sh)"
```

See `scripts/install.sh --help` (after `git clone bg002h/mnemonic-toolkit`)
for per-component flags.

**Verifying a downloaded release by hand.** Every GUI release publishes one
`SHA256SUMS` covering all five archives (Linux x86_64 and aarch64, macOS
x86_64 and aarch64, Windows). Releases up to 0.63.1 also carried
`*-linux-musl` archives; they cannot open a window (a static musl binary cannot
load the X11 or Wayland libraries) and are no longer built.
From the first release built by the signing workflow on, it is signed with
[minisign](https://jedisct1.github.io/minisign/) as `SHA256SUMS.minisig`, by the
m-format constellation's release key (key id `EF2B8D34D8409754`):

```text
RWRUl0DYNI0r72HYC0ou+T/7pHEf0km3a8RWHwqGwZmIEMWtiSd4k0B5
```

```sh
minisign -Vm SHA256SUMS -P RWRUl0DYNI0r72HYC0ou+T/7pHEf0km3a8RWHwqGwZmIEMWtiSd4k0B5
sha256sum -c SHA256SUMS --ignore-missing
```

**Look at the version too.** `minisign` prints a line
`Trusted comment: mnemonic-gui mnemonic-gui-v<ver> SHA256SUMS`. Check
that `<ver>` is the release you meant to download. Every signed release uses the
same key, so an older one offered in its place passes both commands. If the line
names another version, or none, do not use the files.

On macOS, where `sha256sum` is usually absent, use
`shasum -a 256 -c SHA256SUMS --ignore-missing`; on Windows, compare
`Get-FileHash <archive>` with the matching line of `SHA256SUMS`.

The signature proves who published the checksums; the checksum alone proves
only that the download is intact. Releases from before signing began have no
`SHA256SUMS.minisig`. The constellation installer runs these two commands for you when
`minisign` is installed.

**Requirements:** the GUI needs **rustc ≥ 1.88** (its locked dependency MSRV
since v0.40.0); the sibling CLIs `mnemonic`, `md`, `ms`, `mk`, `mr` and `mt` build on **rustc ≥ 1.85**. The
constellation installer skips the GUI with a warning on an older toolchain
rather than failing the whole install.

To install just the GUI from source at the latest release:

```sh
cargo install --locked --git https://github.com/bg002h/mnemonic-gui --tag mnemonic-gui-v0.78.0 mnemonic-gui
```

The GUI runs seven command-line programs. The commands below install the
versions pinned by this checkout. For a released GUI, see `pinned-upstream.toml`
at its release tag for the minimum versions it accepts.

```sh
cargo install --locked --git https://github.com/bg002h/mnemonic-toolkit     --tag mnemonic-toolkit-v0.119.0                           mnemonic-toolkit
cargo install --locked --git https://github.com/bg002h/descriptor-mnemonic  --tag descriptor-mnemonic-md-cli-v0.30.0  --features cli-compiler md-cli
cargo install --locked --git https://github.com/bg002h/mnemonic-secret      --tag ms-cli-v0.29.0                                      ms-cli
cargo install --locked --git https://github.com/bg002h/mnemonic-key         --tag mk-cli-v0.27.0                                      mk-cli
# mr: no release archive; cargo builds it from the source
cargo install --locked --git https://github.com/bg002h/mnemonic-refugium    --tag mr-cli-v0.1.0-alpha.11                              mr-cli
cargo install --locked --git https://github.com/bg002h/mnemonic-transaction --tag mt-cli-v0.7.0                                       mt-cli
# me: prefer the release archive (it carries the me-preview sidecar that `me bundle --preview` needs)
cargo install --locked --git https://github.com/bg002h/mnemonic-engrave     --tag v0.20.0                                             mnemonic-engrave
```

**Upgrading the GUI alone is not enough.** Before every Run, the GUI asks the
CLI for `--version` and refuses the run unless it is the pinned version above
or newer: an older CLI can make cards that the current releases do not read,
and can read the GUI's `@env:`/stdin reference as the secret itself and derive
the wrong wallet. The copied command has the same requirement. Validate and
"Edit as tree…" in the descriptor builder, and "Make the wallet", check it too.
After a Run with a program newer than the pinned one, a line under the exit code
says so.

**Exit codes.** The output panel decodes each CLI's exit status by the
constellation's exit codes: 0 done, 64 bad command line, 101 internal error,
130 stopped by the operator, and otherwise a sum (1 to 63) of 1 a check said
no, 2 an input is invalid, 4 verify the result before trusting it, 8 refused,
16 a correction was applied, 32 a file, device or helper failed; the badge
names each one. A CLI speaks these codes when its `--help` ends with that
legend; the GUI asks each binary once (cached until the file changes). A
CLI whose help has no exit-status legend at all was released before the
change and is read by its old codes (for example `md descriptor
--verify-against` 5 = NOT spend-equal, `ms repair` 4 = VERIFY-ME); one whose
legend differs from the GUI's is shown undecoded.
The GUI's own exit status is 0, 32 (cannot start: no display), 64 (bad
command line), 101 (internal error), or 130 when a signal's clean shutdown
times out.

Each of those CLIs also ships **man pages** — the [constellation installer](https://github.com/bg002h/mnemonic-toolkit) installs them automatically (`man mnemonic`, `man md`, `man ms`, `man mk`); the GUI itself has none.

Tabs for CLIs not present on `$PATH` are greyed at launch.

## Screenshots

`mnemonic bundle` (the seed-engraving primary flow):

![mnemonic bundle](screenshots/01-mnemonic-bundle.png)

`mnemonic export-wallet` — Sparrow multisig descriptor with 3 cosigner xpubs in the SlotEditor:

![mnemonic export-wallet](screenshots/02-mnemonic-export-wallet.png)

`mnemonic convert` — `--from <node>=<value>` composite widget showing the BIP-39 phrase → entropy conversion:

![mnemonic convert](screenshots/03-mnemonic-convert.png)

## First launch (unsigned binaries)

The macOS and Windows binaries are not code-signed (no Apple Developer ID,
no Authenticode certificate). Code-signing is an open follow-up with no
target release (`FOLLOWUPS.md` `gui-code-signing-mac-developer-id` and
`gui-code-signing-windows`). Integrity comes from the minisign-signed
`SHA256SUMS` (see "Verifying a downloaded release by hand" above).
First-launch instructions:

- **macOS:** see [`docs/onboarding/macos-gatekeeper-walkthrough.md`](docs/onboarding/macos-gatekeeper-walkthrough.md)
- **Windows:** see [`docs/onboarding/windows-smartscreen-walkthrough.md`](docs/onboarding/windows-smartscreen-walkthrough.md)

## Session restore (v0.35.0)

The GUI persists window geometry, the selected CLI tab + per-tab subcommand,
the output-pane toggles, and **non-secret** form values to
`<config_dir>/mnemonic-gui/state.json` (e.g. `~/.config/mnemonic-gui/state.json`
on Linux), written on exit and autosaved every ~30 s (atomic per-process
temp + rename — a crash loses at most the last interval). The GUI keeps secret inputs out of state.json by using
never-serialized widgets and four classes of redaction
(plus the positional drop-all belt and the tree extended-public allowlist).
This does not erase all copies from RAM. Displayed text, including a visible
seed, can remain in egui’s layout cache even after the field is cleared.

- **Reset:** delete `state.json`. A `state.json` this version cannot read (corrupt, or from an incompatible version) is left where it is, and draft saving stays off, with a line at the top of the window, until you delete or move it. Earlier versions renamed such a file `state.json.bak`; the window names that file until you delete it.
- **Override the path:** set `MNEMONIC_GUI_STATE_PATH=/path/to/state.json`.
- Caveats: on Wayland the window *position* cannot be captured (compositor-
  private) — size still restores; mixed-DPI multi-monitor setups may restore
  with a small position offset; a maximized window restores unmaximized at
  its maximized size; with two concurrent GUI instances the last to exit
  wins the state file.

## Design

Architecture: schema-driven generic form overlay; one bespoke `SlotEditor`
composite widget for the `--slot @N.<subkey>=<value>` repeating grammar.
10-phase build plan with per-phase TDD + architect-reviewer-until-0C/0I
discipline (brainstorm / SPEC / IMPL_PLAN converged 2026-05-12).

Per-phase build logs live under [`design/agent-reports/`](design/agent-reports/).

## License

Dual-licensed, at your option, under either the [MIT License](LICENSE) or the
[Unlicense](UNLICENSE) public-domain dedication — SPDX `MIT OR Unlicense`. Use
the Unlicense for maximal freedom, or MIT where a public-domain dedication
isn't accepted.
