"""Pure tests of plan.py (no binaries): the refusal legs R1 Nm2 asked for, the per-OS switch
(NI2), the pass-through guard (Nm1), the permutation leg (M5), the lenient-channel rule (NI1),
payload-too-large, and the OS gate on the CI workflows. Run: python3 test_plan.py"""
import copy, glob, itertools, json, os, re, sys
import plan as P
from shapes import SHAPES

HERE = os.path.dirname(os.path.abspath(__file__))
TABLE = json.load(open(os.path.join(HERE, "channel_table.json")))
PLATFORMS = ("linux", "macos", "windows")
FAIL = []


def check(name, cond):
    if not cond:
        FAIL.append(name)


def refusal(fn):
    """The refusal code, None if planned, or `crash:<Type>` — so a crash under a mutation is an
    ASSERTION failure here, never an uncaught exception (R3 NI6)."""
    try:
        fn()
        return None
    except P.Refusal as e:
        return e.code
    except Exception as e:
        return f"crash:{type(e).__name__}"


def with_value(sh, i, v):
    srcs = copy.deepcopy(sh["sources"])
    srcs[i]["value"] = [v] + srcs[i]["value"][1:] if srcs[i]["form"] == "group" else v
    return srcs


# C1 legs, every source of every shape, on EVERY platform (NI2: the interim path resolves too).
C1 = [("-", {}, "C1-dash"), ("@env:MNEMONIC_GUI_S0", {"MNEMONIC_GUI_S0": "x"}, "C1-reserved-name"),
      ("@env:MNEMONIC_GUI_OTHER", {"MNEMONIC_GUI_OTHER": "x"}, "C1-reserved-name"),
      ("@env:lower_case", {"lower_case": "x"}, "C1-bad-name"), ("@env:9LEAD", {"9LEAD": "x"}, "C1-bad-name"),
      ("@env:NOT_SET_ANYWHERE", {}, "C1-env-unset"), ("@env:EMPTY", {"EMPTY": ""}, "C1-env-empty")]
n = 0
for sh in SHAPES:
    for i, _ in enumerate(sh["sources"]):
        for spelling, uenv, code in C1:
            for p in PLATFORMS:
                n += 1
                got = refusal(lambda: P.plan(with_value(sh, i, spelling), TABLE, p, uenv))
                check(f"C1 {sh['name']} src{i} {spelling!r} {p}: got {got}, want {code}", got == code)
print(f"C1 refusal legs: {n}")

# Resolution: the target is env_value_rule(raw); provenance names the variable; both rules.
src = [{"key": "mnemonic restore --passphrase", "form": "value", "flag": "--passphrase", "prefix": "", "value": "@env:MY_PW"}]
for raw, rule, want in [("pw\n", "verbatim", "pw\n"), ("pw\r\n", "verbatim", "pw\r\n"), ("pw\n", "strip-one-trailing-newline", "pw"),
                        ("pw\r\n", "strip-one-trailing-newline", "pw"), ("pw\n\n", "strip-one-trailing-newline", "pw\n"),
                        ("a\nb", "strip-one-trailing-newline", "a\nb"), ("pw  ", "verbatim", "pw  ")]:
    res, prov = P.resolve(src, {"MY_PW": raw}, None, rule)
    check(f"resolve {raw!r} {rule}", res[0]["value"] == want and prov[0] == "$MY_PW")
# Per-input rule (R3 NI7): with no override, resolve() applies THIS input's derived cli_env_rule.
for key, v in TABLE.items():
    if v["cli_env_rule"] in (None, "verbatim", "strip-one-trailing-newline"):
        one = [{"key": key, "form": "value", "flag": "--x", "prefix": "", "value": "@env:MY_PW"}]
        got = refusal(lambda: P.resolve(one, {"MY_PW": "pw\n"}, TABLE))
        res, _ = P.resolve(one, {"MY_PW": "pw\n"}, TABLE) if got is None else ([{"value": None}], None)
        check(f"per-input rule {key}", res[0]["value"] == P.env_value_rule("pw\n", v["cli_env_rule"]))
check("no input's CLI @env: rule measured UNKNOWN (an unmodelled rule must stop the bump)",
      not any(v["cli_env_rule"] == "UNKNOWN" for v in TABLE.values()))

# Nm1: the reserved prefix is refused in pass-through (non-secret) fields too.
check("guard refuses", refusal(lambda: P.guard_passthrough(["xpub=@env:MNEMONIC_GUI_S0"])) == "C1-reserved-name")
check("guard passes", refusal(lambda: P.guard_passthrough(["xpub=@env:MY_XPUB", "bip84"])) is None)

check("guard refuses @fd:N", refusal(lambda: P.guard_passthrough(["xpub=@fd:3"])) == "C1-reserved-name")
check("guard passes @fd: with no number", refusal(lambda: P.guard_passthrough(["@fd:x"])) is None)

# `@fd:N`: the pinned mnemonic may not have it yet, so the cells are put in here. It comes after
# stdin, before the paths and the environment; its fd number is its place among the fd channels.
FT = {k: dict(v, channels=v["channels"] + [{"kind": "FdRef", "terminator": "\r\n"}]) for k, v in TABLE.items()
      if k.startswith("mnemonic ") and any(c["kind"] == "EnvRef" for c in v["channels"])}
def kinds(sources, table):
    return [(b["kind"], b.get("fd"), b["terminator"]) for b in P.plan(sources, table, "linux")[0]]
two = [{"key": "mnemonic restore --from phrase=", "form": "node", "flag": "--from", "prefix": "phrase=", "value": "a b"},
       {"key": "mnemonic restore --passphrase", "form": "value", "flag": "--passphrase", "prefix": "", "value": " pw "}]
got = refusal(lambda: kinds(two, FT)) or kinds(two, FT)
check(f"FdRef: phrase and passphrase, got {got}", got == [("FdRef", 3, "\r\n"), ("StdinToggle", None, "\r\n")])
rep = [{"key": "mnemonic repair --ms1", "form": "value", "flag": "--ms1", "prefix": "", "value": v} for v in ("a", "b", "c")]
got = refusal(lambda: kinds(rep, FT)) or [k[:2] for k in kinds(rep, FT)]
check(f"FdRef before a path, numbers in order, got {got}", got == [("DashValue", None), ("FdRef", 3), ("FdRef", 4)])

# no-table-entry refuses on every platform (no unmeasured source reaches argv on any OS).
fake = [{"key": "mnemonic verify-bundle --from phrase=", "form": "node", "flag": "--from", "prefix": "phrase=", "value": "x y"}]
for p in PLATFORMS:
    check(f"no-table-entry {p}", refusal(lambda: P.plan(fake, TABLE, p)) == "no-table-entry")

# P1/P3 (codex-gui-child-argv-env): an OS outside private_channels_on gets NO plan for a secret
# source (the interim argv path is deleted); no plan on any OS ever binds a secret to argv.
for sh in SHAPES:
    for p in PLATFORMS:
        try:
            b, _, _ = P.plan(sh["sources"], TABLE, p)
        except P.Refusal as e:
            if p not in P.POLICY["private_channels_on"]:
                check(f"P3 {sh['name']} {p}: refusal code {e.code}", e.code in ("stdin-field-linux-only", "secret-field-linux-only"))
            continue
        check(f"P3 {sh['name']} {p}: planned off the private OSes", p in P.POLICY["private_channels_on"])
        check(f"P1 {sh['name']} {p}: no argv binding", all(x["kind"] != "Argv" for x in b))

# M5: permuting the sources never changes plan-vs-refuse (Linux, and macOS once enabled).
saved = list(P.POLICY["private_channels_on"])
for plat, enabled in [("linux", saved), ("macos", list(PLATFORMS))]:
    P.POLICY["private_channels_on"][:] = enabled
    for sh in SHAPES:
        ok0 = refusal(lambda: P.plan(sh["sources"], TABLE, plat)) is None
        for perm in itertools.permutations(sh["sources"]):
            okp = refusal(lambda: P.plan(list(perm), TABLE, plat)) is None
            check(f"M5 {sh['name']} {plat}", okp == ok0)
P.POLICY["private_channels_on"][:] = saved

# NI1 lenient rule: a non-clean value on an input whose every channel is lenient refuses.
ms1 = [{"key": "mnemonic xpub-search path-of-xpub --ms1", "form": "value", "flag": "--ms1", "prefix": "", "value": "ms10abc "}]
check("lenient refuses non-clean", refusal(lambda: P.plan(ms1, TABLE, "linux")) == "value-not-byte-exact")
ms1[0]["value"] = "ms10abc"
check("lenient accepts clean", refusal(lambda: P.plan(ms1, TABLE, "linux")) is None)

# payload-too-large on the fd channel.
big = [{"key": "ms verify --phrase", "form": "value", "flag": "--phrase", "prefix": "", "value": "a b"},
       {"key": "ms verify <ms1>", "form": "pos", "flag": None, "prefix": "", "value": "m" * 5000}]
check("payload-too-large", refusal(lambda: P.plan(big, TABLE, "linux")) == "payload-too-large")

# T10 OS gate (R2 Nm8), hardened: parsed YAML, no `if:` jobs, matrix-aware, must run the named
# real-binary targets with MNEMONIC_BIN in env. Pinned against decoys and genuine fixtures.
import os_gate
TARGETS = P.POLICY["real_binary_test_targets"]
CI = os.path.join(HERE, "fixtures", "ci")
GATE_FIXTURES = [("decoy_comment", {}), ("decoy_if_false", {}), ("decoy_missing_target", {}),
                 # R3 Nm10's seven
                 ("decoy_continue_on_error", {}), ("decoy_echo", {}), ("decoy_build_only", {}),
                 ("decoy_shell_comment", {}), ("decoy_dispatch_only", {}), ("decoy_matrix_exclude", {"linux"}),
                 ("decoy_empty_bin", {}),
                 ("genuine_matrix", {"linux", "macos", "windows"}), ("genuine_linux", {"linux"}),
                 ("genuine_workflow_env", {"macos"}),      # R3's false red
                 # R4 Nm14's four
                 ("decoy_or_true", {}), ("decoy_no_run", {}), ("decoy_needs_skipped", {}), ("decoy_filter_nothing", {}),
                 ("genuine_nocapture", {"macos"})]
for f, want in GATE_FIXTURES:
    for o in PLATFORMS:
        check(f"os gate fixture {f} {o}", os_gate.gate([os.path.join(CI, f + ".yml")], o, TARGETS) == (o in want))
# The repo's own workflows: the named targets do not exist until the implementing change adds
# them, so this is REPORTED here; the Rust T10 makes it a hard failure from that change on.
REPO_GATE = {o: os_gate.gate(os_gate.repo_workflows(HERE), o, TARGETS) for o in P.POLICY["private_channels_on"]}
print("os gate on this repo (pending until the implementing change):", REPO_GATE)

# NI3 (R2) under P3: C1 still resolves `@env:VAR` on EVERY OS (the resolved TARGET, never the typed
# text), and then macOS and Windows refuse the plan: nothing resolved reaches argv.
for sh in SHAPES:
    for i, s in enumerate(sh["sources"]):
        if s["form"] == "group":
            continue
        for rule in ("verbatim", "strip-one-trailing-newline"):
            # a raw value the rule maps to a target the NI9 decision still admits
            raw = s["value"] + ("  " if rule == "verbatim" else "\n")
            res, prov = P.resolve(with_value(sh, i, "@env:USER_SECRET"), {"USER_SECRET": raw}, TABLE, rule)
            check(f"NI3 {sh['name']} src{i} {rule}: resolved target",
                  res[i]["value"] == P.env_value_rule(raw, rule) and prov[i] == "$USER_SECRET")
            for plat in ("macos", "windows"):
                got = refusal(lambda: P.plan(with_value(sh, i, "@env:USER_SECRET"), TABLE, plat, {"USER_SECRET": raw}, rule))
                check(f"NI3 {sh['name']} src{i} {plat} {rule}: refused, got {got}",
                      got in ("stdin-field-linux-only", "secret-field-linux-only"))

# NC1 / R4 NI8: every channel-lookalike spelling in the shared corpus, held by the user's variable,
# is refused on EVERY path (the broad predicate is a decision, independent of any CLI).
from corpus import CHANNEL_VARIANTS
nc1 = 0
for sh in SHAPES:
    for i, s in enumerate(sh["sources"]):
        if s["form"] == "group":
            continue
        for tmpl in CHANNEL_VARIANTS:
            content = tmpl.replace("{V}", "OTHER")
            uenv = {"USER_SECRET": content, "OTHER": "hunter2"}
            srcs = with_value(sh, i, "@env:USER_SECRET")
            for plat in PLATFORMS:
                nc1 += 1
                got = refusal(lambda: P.plan(srcs, TABLE, plat, uenv))
                check(f"NI8 {sh['name']} src{i} {content!r} {plat}: got {got}", got == "value-looks-like-a-channel")
# consistency with the MEASUREMENT: every spelling a pinned CLI was measured to re-read on argv
# must be inside the broad predicate (a CLI re-reading something new and odd shows up here).
RE = json.load(open(os.path.join(HERE, "reinterpret.json")))
for cli, row in RE.items():
    for sp in row["spellings"]:
        check(f"NI8 consistency: {cli} re-reads {sp!r}, which the predicate must refuse",
              P.looks_like_channel(sp.replace("{V}", "X")))
# the predicate must not refuse ordinary secrets
for ok in ["hunter2", "--", "-leading", "a-b", "env:X", "@en v", "pass@env:X"]:
    check(f"NI8 does not refuse {ok!r}", not P.looks_like_channel(ok))
# NI9: a target ending in CR or LF is refused on every path, typed or resolved, either rule
for plat in PLATFORMS:
    for raw, rule in [("pw\n", "verbatim"), ("pw\r", "verbatim"), ("pw\n\n", "strip-one-trailing-newline"),
                      ("pw\r\n\r\n", "strip-one-trailing-newline"), ("pw\r\r\n", "strip-one-trailing-newline")]:
        got = refusal(lambda: P.plan(src, TABLE, plat, {"MY_PW": raw}, rule))
        check(f"NI9 {raw!r} {rule} {plat}: got {got}", got == "value-ends-in-newline")
    got = refusal(lambda: P.plan(src, TABLE, plat, {"MY_PW": "pw\n"}, "strip-one-trailing-newline"))
    check(f"NI9 'pw\\n' under strip-one plans ({plat}): got {got}",
          got is None if plat in P.POLICY["private_channels_on"] else got == "secret-field-linux-only")
print(f"NI8 channel-lookalike legs: {nc1}")

# R3 Nm13 under P1: the leading-dash argv rule is gone with the interim path. A leading-dash value on
# macOS and Windows refuses (P3) like any secret, and on Linux it plans on a private channel (the
# value never becomes an argv word, so a leading `-` cannot be read as a flag).
for sh in SHAPES:
    for i, s in enumerate(sh["sources"]):
        if s["form"] != "value":
            continue
        for plat in ("macos", "windows"):
            got = refusal(lambda: P.plan(with_value(sh, i, "-lead  "), TABLE, plat))
            check(f"Nm13 {sh['name']} src{i} {plat}: refused, got {got}",
                  got in ("stdin-field-linux-only", "secret-field-linux-only"))

# R2 Nit 1: C1-env-empty is judged on the TARGET; NUL refuses on every OS.
check("env-empty after rule", refusal(lambda: P.resolve(src, {"MY_PW": "\n"}, None, "strip-one-trailing-newline")) == "C1-env-empty")
check("env not empty verbatim", refusal(lambda: P.resolve(src, {"MY_PW": "\n"}, None, "verbatim")) is None)
nul = [{"key": "mnemonic restore --passphrase", "form": "value", "flag": "--passphrase", "prefix": "", "value": "a\0b"}]
for p_ in PLATFORMS:
    check(f"nul-in-value {p_}", refusal(lambda: P.plan(nul, TABLE, p_)) == "nul-in-value")

# Pin check (R3: identity by CONTENT). measured_with.json records, per CLI, the pinned tag it was
# measured under plus the binary's sha256. Here: the tags must equal pinned-upstream.toml.
# regen_check.py (CI, with the pinned binaries installed) checks the sha256 and re-derives every
# behavioural file; a same-version rebuild with different behaviour fails there.
import tomllib
pins = {sec: v["tag"] for sec, v in tomllib.load(open(os.path.join(HERE, "..", "..", "..", "pinned-upstream.toml"), "rb")).items()
        if isinstance(v, dict) and "tag" in v}
mw = json.load(open(os.path.join(HERE, "measured_with.json")))
import measured_clis
MEASURED, _UNMEASURED = measured_clis.load_policy(os.path.join(HERE, "channel_policy.json"))
for cli in measured_clis.identity_clis(pins, MEASURED):
    tag = pins[cli]
    check(f"pin: {cli} measured under {mw.get(cli, {}).get('pinned_tag')}, pinned {tag}", mw.get(cli, {}).get("pinned_tag") == tag)
    check(f"pin: {cli} sha256 recorded", len(mw.get(cli, {}).get("sha256", "")) == 64)

# Copy gate (per input, R3 NI7): Copy spells a $VAR-provenance binding as the CLI's own `@env:VAR`
# where the input has an OK EnvRef, else `printf '%s<T>' "$VAR" |`, which delivers the RAW bytes —
# right only where the input's CLI @env: rule is verbatim (or absent: bytes as typed).
for k, v in TABLE.items():
    if v["cli_env_rule"] not in (None, "verbatim"):
        check(f"copy gate: {k} ({v['cli_env_rule']}) needs an EnvRef cell",
              any(c["kind"] == "EnvRef" for c in v["channels"]))

print(f"{len(FAIL)} failures")
for f in FAIL[:20]:
    print("  FAIL", f)
sys.exit(1 if FAIL else 0)
