#!/usr/bin/env python3
"""Save the tutorial pictures again without loss, at about half the size.

A regeneration (`UPDATE_SNAPSHOTS=1`) writes them loosely packed, over the
limit of `corpus_budget_under_ceiling`. Run this after it, from the repo root:

    python3 scripts/repack-tutorial-pictures.py

Needs Pillow. A picture is replaced only when its mode, size and every decoded
RGBA pixel are the same before and after.
"""

import io
import pathlib
import subprocess
import sys

from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parent.parent


def content(data):
    with Image.open(io.BytesIO(data)) as im:
        return im.mode, im.size, im.convert("RGBA").tobytes()


def main():
    names = subprocess.run(
        ["git", "ls-files", "--cached", "--others", "--exclude-standard", "-z", "tests/snapshots/tutorial/*.png"],
        cwd=ROOT, check=True, capture_output=True, text=True,
    ).stdout.split("\0")[:-1]
    if not names:
        sys.exit("no tutorial pictures found")
    before = after = 0
    for name in names:
        path = ROOT / name
        old = path.read_bytes()
        out = io.BytesIO()
        with Image.open(io.BytesIO(old)) as im:
            im.save(out, "PNG", optimize=True)
        new = out.getvalue()
        if content(old) != content(new):
            sys.exit(f"{name}: the picture would change; it is left as it was")
        if len(new) < len(old):
            path.write_bytes(new)
        before += len(old)
        after += min(len(old), len(new))
    mib = 1024 * 1024
    print(f"{len(names)} pictures, mode, size and every pixel equal: "
          f"{before / mib:.2f} MiB -> {after / mib:.2f} MiB")


if __name__ == "__main__":
    main()
