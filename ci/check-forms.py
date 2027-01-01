"""Run both Linux form suites. Only a successful comparison earns coverage."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def require_coverage(directory):
    inventory = directory / "required"
    if not inventory.is_file():
        raise SystemExit("No form inventory from the test binary")
    required = set(inventory.read_text().splitlines())
    if not required:
        raise SystemExit("Empty form inventory")
    missing = sorted(name for name in required if not (directory / name).is_file())
    if missing:
        raise SystemExit("No accepted case for " + ", ".join(missing))
    print(f"All {len(required)} forms have an accepted comparison.")


def main():
    env = os.environ.copy()
    # Require explicit program selections. Each suite also compares --version
    # with its mirrored pin. The two md builds have different capabilities.
    for tool in ("mnemonic", "me", "mr", "md", "md_minimal", "mk", "ms", "mt"):
        key = tool.upper() + "_BIN"
        path = shutil.which(env.get(key, ""))
        if not path:
            raise SystemExit(f"Missing executable for {key}")
        env[key] = os.path.abspath(path)
    with tempfile.TemporaryDirectory(prefix="form-coverage-") as name:
        env["GUI_FORM_COVERAGE"] = name
        subprocess.run(
            ["cargo", "nextest", "run", "--locked", "--test", "card_forms",
             "--test", "holder_forms", "--run-ignored", "all",
             "--no-tests=fail", "--no-fail-fast", "--retries", "0"],
            cwd=Path(__file__).resolve().parents[1], check=True, env=env,
        )
        require_coverage(Path(name))


if __name__ == "__main__":
    main()
