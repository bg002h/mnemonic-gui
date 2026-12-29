# Windows SmartScreen walkthrough — first-launch instructions

`mnemonic-gui`'s Windows binary is NOT signed with Authenticode (an open
follow-up with no target release: FOLLOWUPS `gui-code-signing-windows`,
§B.14). On first launch, Windows SmartScreen will refuse to open the
binary with a message like:

> Windows protected your PC
> Microsoft Defender SmartScreen prevented an unrecognized app from
> starting. Running this app might put your PC at risk.

This is expected. To proceed:

1. Click **More info** in the SmartScreen dialog.
2. A **Run anyway** button appears below the app name. Click it.
3. SmartScreen remembers this exemption; subsequent launches open directly.

## Why this is necessary

Microsoft Authenticode code-signing requires a paid certificate (~$200/yr
for the basic EV variant). The binary ships unsigned to keep the release
process simple; signing is tracked as:

- FOLLOWUPS slug: `gui-code-signing-windows`

## Verifying the download

Each release publishes one `SHA256SUMS` covering every archive, signed with
[minisign](https://jedisct1.github.io/minisign/) as `SHA256SUMS.minisig` by the
constellation release key (key id `EF2B8D34D8409754`; releases from 0.63.1 on).
Download the archive, `SHA256SUMS` and `SHA256SUMS.minisig` from the release
page (`https://github.com/bg002h/mnemonic-gui/releases`). With
[minisign](https://jedisct1.github.io/minisign/) for Windows, verify the
checksum file's signature:

```powershell
minisign -Vm SHA256SUMS -P RWRUl0DYNI0r72HYC0ou+T/7pHEf0km3a8RWHwqGwZmIEMWtiSd4k0B5
```

**Look at the version too.** `minisign` prints a line
`Trusted comment: mnemonic-gui mnemonic-gui-v<ver> SHA256SUMS`. Check
that `<ver>` is the release you meant to download. Every signed release uses the
same key, so an older one offered in its place passes this command. If the line
names another version, or none, do not use the files.

Then compare the archive's hash with its line in `SHA256SUMS`:

```powershell
Get-FileHash -Algorithm SHA256 .\mnemonic-gui-v0.63.1-x86_64-windows.zip
Select-String x86_64-windows.zip SHA256SUMS
```

The signature proves who published the checksums; the matching hash proves
the archive is the one they cover. Verify before the first launch: the
SmartScreen steps above only tell Windows to run the binary.
