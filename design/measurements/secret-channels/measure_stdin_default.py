"""`stdin_secret` verbs (GUI tabs spec section 4.1, 7): `mt encode|decode|verify|inspect` and
`me ndef|seal|sysw-pack` read their input from STDIN when no `--in` is given. The GUI's one
multi-line secret field is that input; no argv token names it. Measured here against the
baseline of the SAME input read from a file (`--in F`, exact bytes), with a dependence check
(a second input must change the compared output) and the terminator the GUI appends after the
field (the first of TERMINATORS for which stdin carries the same bytes as the file).

`me seal` salts its output (a generated passphrase), so it is compared by exit status and UF2
length, which depend on the payload but not on the salt; `mt verify` prints its report on
stderr, so it compares stderr; the others compare stdout.

Run: BIN_DIR=... python3 measure_stdin_default.py -> stdin_default.json"""
import json, os, struct, subprocess, tempfile
B = os.environ["BIN_DIR"].rstrip("/") + "/"
TERMINATORS = ["\n", "\r\n", ""]


def run(argv, stdin=None):
    return subprocess.run(argv, input=stdin, capture_output=True)


def tx_hex(sat):
    b = struct.pack("<i", 2) + b"\x00\x01" + b"\x01" + bytes([0x11]) * 32 + struct.pack("<I", 0) + b"\x00" + struct.pack("<I", 0xFFFFFFFD)
    b += b"\x01" + struct.pack("<Q", sat) + b"\x16\x00\x14" + bytes([0x33]) * 20
    sig = b"\x30\x44\x02\x20" + bytes([0x32]) * 32 + b"\x02\x20" + bytes([0x32]) * 32 + b"\x01"
    pub = b"\x02" + bytes([2]) * 32
    b += b"\x02" + bytes([len(sig)]) + sig + bytes([len(pub)]) + pub + struct.pack("<I", 0)
    return b.hex()


def mt1_of(sat):
    r = run([B + "mt", "encode", "--offline"], (tx_hex(sat) + "\n").encode())
    assert r.returncode in (0, 4), r.stderr[:200]
    return r.stdout.decode()


def uf2_len(path):
    return os.path.getsize(path) if os.path.exists(path) else None


def case(cli, verb, args, a, b, out_file=False, stream="stdout"):
    """Returns (compare(stdin_bytes) , baseline) callables' results folded into one verdict."""
    d = tempfile.mkdtemp()
    def observe(stdin=None, infile=None):
        out = os.path.join(d, "o")
        if os.path.exists(out):
            os.unlink(out)
        argv = [B + cli] + verb + args + (["--out", out] if out_file else [])
        if infile is not None:
            f = os.path.join(d, "in"); open(f, "wb").write(infile); argv += ["--in", f]
            os.chmod(f, 0o600)  # mt warns on stderr about a file that others can read
        r = run(argv, stdin)
        return (r.returncode, uf2_len(out) if out_file else getattr(r, stream))
    base_a, base_b = observe(infile=a.encode()), observe(infile=b.encode())
    ok = base_a[0] in (0, 4) and base_a != base_b
    term = None
    if ok:
        for t in TERMINATORS:
            if observe(stdin=(a + t).encode()) == base_a and observe(stdin=(b + t).encode()) == base_b:
                term = t
                break
    return term, ok


A, Bv = mt1_of(100000), mt1_of(250000)
# signet-safe public test vectors (BIP-39 reference mnemonics): one record vs twelve, so the
# salted UF2's length (blocks) depends on the payload.
SEED_A = " ".join(["abandon"] * 11 + ["about"])
SEED_B = "\n".join([" ".join(["abandon"] * 23 + ["art"])] * 12)   # several records: more UF2 blocks
cases = [
    ("mt", ["encode"], ["--offline"], tx_hex(100000), tx_hex(250000), False),
    ("mt", ["decode"], ["--offline"], A, Bv, False),
    ("mt", ["verify"], ["--offline"], A, Bv, False, "stderr"),
    ("mt", ["inspect"], ["--offline"], A, Bv, False),
    ("me", ["ndef"], ["--hex"], A.split("\n")[0], Bv.split("\n")[0], False),
    ("me", ["seal"], ["--iterations", "100000", "--seal-secret"], SEED_A, SEED_B, True),
    ("me", ["sysw", "pack"], ["--no-passphrase"], A, Bv, False),
]
out = {}
for cli, verb, args, a, b, of, *st in cases:
    key = f"{cli} {' '.join(verb)}"      # the key form::channels::key_base builds ("me sysw pack")
    term, ok = case(cli, verb, args, a, b, of, *st)
    print(f"{key} <stdin>: {'OK terminator ' + repr(term) if term is not None else 'no (' + ('baseline invalid' if not ok else 'no terminator matched') + ')'}")
    out[f"{key} <stdin>"] = [{"kind": "StdinDefault", "terminator": term}] if term is not None else []
json.dump(out, open("stdin_default.json", "w"), indent=1)
