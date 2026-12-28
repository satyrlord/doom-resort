"""Run the independent Doom Resort checks and return a failure if any fail."""
import argparse
from pathlib import Path
import shutil
import subprocess
import sys


ROOT = Path(__file__).resolve().parents[1]
# Cargo.toml fully optimizes dependencies for the frame rate of local builds.
# CI does not play the game, so it compiles them without optimization.
CI_CONFIG = ["--config", 'profile.dev.package."*".opt-level=0']


def checks(base, ci=False):
    config = CI_CONFIG if ci else []
    python = sys.executable
    yield ["cargo", "fmt", "--all", "--", "--check"]
    yield [python, "tools/check-rust-format.py"]
    yield [shutil.which("npm") or "npm", "run", "lint:md"]
    yield [python, "tools/check-markdown-links.py"]
    yield [python, "-m", "unittest", "discover", "-s", "tools/tests"]
    yield [python, "tools/measure-change.py", f"--base={base}"]
    yield ["git", "diff", "--check", "--end-of-options", base, "--"]
    yield ["cargo", "clippy", *config, "--workspace", "--all-targets", "--locked", "--", "-D", "warnings"]
    yield ["cargo", "test", *config, "--lib", "--no-default-features", "--locked"]
    yield ["cargo", "test", *config, "--workspace", "--all-targets", "--locked"]
    if not ci:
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
    parser.add_argument("--ci", action="store_true",
                        help="Compile dependencies without optimization and omit the release build, "
                             "which has its own CI job")
    args = parser.parse_args()
    sys.exit(run(checks(args.base, args.ci)))
