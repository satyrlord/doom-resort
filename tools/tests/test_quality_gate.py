"""Verify that independent checks run after failures."""
import importlib.util
from pathlib import Path
import subprocess
import unittest
from unittest.mock import patch


SCRIPT = Path(__file__).resolve().parents[1] / "quality-gate.py"
SPEC = importlib.util.spec_from_file_location("gate", SCRIPT)
gate = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(gate)


class QualityGateTests(unittest.TestCase):
    def test_failure_does_not_skip_other_checks(self):
        commands = [["missing"], ["failed"], ["passed"]]
        results = [FileNotFoundError(), subprocess.CompletedProcess([], 1),
                   subprocess.CompletedProcess([], 0)]
        with patch.object(gate.subprocess, "run", side_effect=results) as run, patch("builtins.print"):
            self.assertEqual(gate.run(commands), 1)
            self.assertEqual([call.args[0] for call in run.call_args_list], commands)

    def test_success(self):
        with patch.object(gate.subprocess, "run", return_value=subprocess.CompletedProcess([], 0)), \
                patch("builtins.print"):
            self.assertEqual(gate.run([["passed"]]), 0)

    def test_simulation_build_runs_without_desktop_features(self):
        commands = list(gate.checks("HEAD"))
        self.assertIn(["cargo", "test", "--lib", "--no-default-features", "--locked"], commands)
        self.assertIn(["cargo", "test", "--workspace", "--all-targets", "--locked"], commands)

    def test_ci_changes_only_dependency_optimization_and_release_build(self):
        local = list(gate.checks("HEAD"))
        release = ["cargo", "build", "--release", "--locked"]
        self.assertIn(release, local)
        self.assertFalse(any("--config" in cmd for cmd in local))

        ci = list(gate.checks("HEAD", ci=True))
        compiled = [cmd for cmd in ci if cmd[:2] in (["cargo", "clippy"], ["cargo", "test"])]
        self.assertEqual(len(compiled), 3)
        for cmd in compiled:
            self.assertEqual(cmd[2:4], gate.CI_CONFIG)
        without_config = [cmd[:2] + cmd[4:] if cmd in compiled else cmd for cmd in ci]
        self.assertEqual(without_config, [cmd for cmd in local if cmd != release])

    def test_base_revision_is_isolated_from_cli_options(self):
        commands = list(gate.checks("-bad-ref"))
        self.assertIn("--base=-bad-ref", next(cmd for cmd in commands if "tools/measure-change.py" in cmd))
        self.assertIn(["git", "diff", "--check", "--end-of-options", "-bad-ref", "--"], commands)
