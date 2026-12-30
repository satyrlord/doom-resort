"""Package the Windows release and its tracked game data with Inno Setup 6."""

import argparse
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import tomllib


ROOT = Path(__file__).resolve().parents[1]


def game_version(version):
    major, minor, patch = map(int, version.split("."))
    return f"{major}.{minor:02d}" + (f".{patch}" if patch else "")


def stage_files(payload):
    paths = subprocess.check_output(
        ["git", "ls-files", "-z", "--", "assets", "licenses", "CREDITS.md", "LICENSE.md"],
        cwd=ROOT,
    )
    for name in paths.decode("utf-8").split("\0"):
        if not name or (name.startswith("assets/music/") and name != "assets/music/README.txt"):
            continue
        dest = payload / name
        dest.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ROOT / name, dest)
    shutil.copyfile(ROOT / "target/release/doom-resort.exe", payload / "doom-resort.exe")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=ROOT / "target/installer")
    parser.add_argument("--tag", help="Require a release tag that matches the game version.")
    args = parser.parse_args()
    cargo = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    version = game_version(cargo)
    if args.tag is not None and args.tag != f"v{version}":
        parser.error(f"Expected tag v{version} for Cargo version {cargo}.")

    compiler = shutil.which("ISCC.exe") or Path(os.environ["ProgramFiles(x86)"]) / "Inno Setup 6/ISCC.exe"
    if not Path(compiler).is_file():
        parser.error("Install Inno Setup 6 or add its folder to PATH.")
    args.output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as payload:
        stage_files(Path(payload))
        subprocess.run([
            compiler, "/Qp", f"/DGameVersion={version}", f"/DCargoVersion={cargo}",
            f"/DPayload={payload}", f"/O{args.output.resolve()}", ROOT / "tools/installer.iss",
        ], check=True)


if __name__ == "__main__":
    main()
