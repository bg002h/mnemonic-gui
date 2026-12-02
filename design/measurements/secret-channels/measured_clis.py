"""The explicit measured-CLIs list (GUI tabs spec section 5 item 2). channel_policy.json decides
`measured_clis` (measured by table_build.py, regen_check.py, test_plan.py) and `unmeasured_clis`
(pinned, no secret source, named in regen_check's output). Every pinned CLI is in exactly one."""
import glob, json, os, re, tomllib


def load_policy(path):
    p = json.load(open(path))
    return list(p["measured_clis"]), list(p["unmeasured_clis"])


def load_pins(path):
    return {k: v["tag"] for k, v in tomllib.load(open(path, "rb")).items() if isinstance(v, dict) and "tag" in v}


def secret_clis(secret_sources_text):
    """The CLIs that have at least one secret source (first token of each secret_sources.txt line)."""
    return {l.split()[0] for l in secret_sources_text.splitlines() if l.strip()}


def schema_secret_clis(schema_dir):
    """CLIs whose src/schema/<cli>.rs declares a secret flag or positional (`secret: true`) or a
    secret stdin subcommand (`stdin_secret: true`; spec section 6-7). Independent of the four-schema
    enumerator behind secret_sources.txt, so a new pinned CLI's schema is seen at once."""
    skip = {"mod", "nodes", "archetypes"}
    out = set()
    for p in glob.glob(os.path.join(schema_dir, "*.rs")):
        cli = os.path.basename(p)[:-3]
        if cli not in skip and re.search(r"\b(?:stdin_)?secret:\s*true\b", open(p).read()):
            out.add(cli)
    return out


def all_secret_clis(schema_dir, secret_sources_text):
    """Schema-derived secret CLIs plus those named in secret_sources.txt (text may be '')."""
    return schema_secret_clis(schema_dir) | secret_clis(secret_sources_text)


def identity_clis(pins, measured):
    """The pinned CLIs whose pin/sha256 identity is checked: those that are measured."""
    return [c for c in pins if c in measured]


def check(pins, measured, unmeasured, secret):
    fails = []
    for cli in sorted(set(measured) & set(unmeasured)):
        fails.append(f"measured: CLI {cli} is in both measured_clis and unmeasured_clis")
    for cli in measured:
        if cli not in pins:
            fails.append(f"measured: CLI {cli} is in measured_clis but not pinned")
    for cli in unmeasured:
        if cli not in pins:
            fails.append(f"measured: CLI {cli} is in unmeasured_clis but not pinned")
        elif cli in secret:
            fails.append(f"measured: pinned CLI {cli} has a secret source but is not in measured_clis")
    for cli in pins:
        if cli not in measured and cli not in unmeasured:
            fails.append(f"measured: pinned CLI {cli} is in neither measured_clis nor unmeasured_clis")
    return fails


def unmeasured_note(pins, unmeasured, secret):
    names = [c for c in unmeasured if c in pins and c not in secret]
    return f"note: pinned but not measured (no secret source): {', '.join(names)}" if names else None
