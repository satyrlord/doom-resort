"""Run the independent Doom Resort checks and return a failure if any fail."""
import argparse
from pathlib import Path
import shutil
import subprocess
import sys


ROOT = Path(__file__).resolve().parents[1]


def checks(base):
    python = sys.executable
    yield ["cargo", "fmt", "--all", "--", "--check"]
    yield [python, "tools/check-rust-format.py"]
    yield [shutil.which("npm") or "npm", "run", "lint:md"]
    yield [python, "tools/check-markdown-links.py"]
    yield [python, "-m", "unittest", "discover", "-s", "tools/tests"]
    yield [python, "tools/measure-change.py", f"--base={base}"]
    yield ["git", "diff", "--check", "--end-of-options", base, "--"]
    yield ["cargo", "clippy", "--workspace", "--all-targets", "--locked", "--", "-D", "warnings"]
    yield ["cargo", "test", "--lib", "--no-default-features", "--locked"]
    yield ["cargo", "test", "--workspace", "--all-targets", "--locked"]
    yield ["cargo", "build", "--release", "--locked"]


def run(commands):
    failures = []
    for command in commands:
        label = " ".join(command)
        print(f"\n> {label}", flush=True)
        try:
            if subprocess.run(command, cwd=ROOT).returncode == 0:
                continue
        except OSError as error:
            print(error, file=sys.stderr)
        failures.append(label)
    if failures:
        print("\nFailed checks:", *failures, sep="\n  ")
        return 1
    print("\nAll checks passed.")
    return 0


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base", default="HEAD", help="Git revision to compare with the worktree")
    sys.exit(run(checks(parser.parse_args().base)))
