# macOS Gatekeeper walkthrough — first-launch instructions

`mnemonic-gui`'s macOS binaries are NOT signed with an Apple Developer ID
or notarized (an open follow-up with no target release: `FOLLOWUPS.md` slug
`gui-code-signing-mac-developer-id`, SPEC §B.14). On first launch,
macOS Gatekeeper will refuse to open the binary with a message like:

> "mnemonic-gui" cannot be opened because the developer cannot be verified.

This is expected. Two ways to proceed:

## Option A — Right-click → Open (recommended for casual users)

1. Open Finder, navigate to the extracted `mnemonic-gui` binary.
2. Right-click (or Control-click) `mnemonic-gui` → choose **Open**.
3. The system dialog now includes an **Open** button. Click it.
4. macOS remembers this exemption; subsequent launches open directly.

## Option B — Strip the quarantine attribute (command-line)

For users comfortable with the terminal, this removes the quarantine bit
once and avoids the Gatekeeper dialog entirely:

```bash
xattr -d com.apple.quarantine /path/to/mnemonic-gui
```

After this, double-clicking the binary launches it normally.

## Why this is necessary

Apple's notarization service requires a paid Developer ID ($99/yr) plus
a notarization roundtrip per release. The binaries ship unsigned to keep
the release process simple; signing is tracked as:

- FOLLOWUPS slug: `gui-code-signing-mac-developer-id`

## Verifying the download

Each release publishes one `SHA256SUMS` covering every archive, signed with
[minisign](https://jedisct1.github.io/minisign/) as `SHA256SUMS.minisig` by the
constellation release key (key id `EF2B8D34D8409754`; releases from 0.63.1 on).
Download the archive, `SHA256SUMS` and `SHA256SUMS.minisig` from the release
page (`https://github.com/bg002h/mnemonic-gui/releases`), then:

```bash
minisign -Vm SHA256SUMS -P RWRUl0DYNI0r72HYC0ou+T/7pHEf0km3a8RWHwqGwZmIEMWtiSd4k0B5
shasum -a 256 -c SHA256SUMS --ignore-missing
```

The first command proves who published the checksums; the second that your
archive (for example `mnemonic-gui-v0.63.1-aarch64-macos.tar.gz`) matches
them. Verify before the first launch: the Gatekeeper steps above only tell
macOS to trust the binary.
