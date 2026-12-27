---
name: run-quality-gate
description: Run or repair Doom Resort checks for a change, build failure, or release review.
---

# Verify a change

1. Read the [README](../../../README.md), [manifest](../../../Cargo.toml),
   affected code, and tests. Record the initial worktree state.
2. Select the checks below. For a full gate, include all applicable areas.
   Respect explicit limits on checks. Run commands from the repository root.
   Follow the Quality gate section in the README for setup.
   Run `python tools/quality-gate.py` for all automated checks.
   For a committed change, pass `--base REV` with the revision before the change.
   Then perform the applicable game checks below.
3. Run independent checks even if another check fails. Use a release executable
   only after the current build succeeds.
4. If the user requests repairs, record the diagnostic before each fix.
   Correct the cause and repeat the failed check. Keep existing checks enabled.
5. Review the final diff. Report each command, result, relevant warning, and
   skipped check. Identify pre-existing failures only with baseline evidence.
   Claim a full pass only when all required checks pass.

## Select checks

| Change | Evidence |
| --- | --- |
| Instructions or documentation | Check paths, commands, and links against current files. For skills, use [create-skill](../create-skill/SKILL.md). |
| Rust or dependencies | Run focused tests, then the [automated gate](../../../tools/quality-gate.py). Fix the cause of each finding. Keep the lint levels and measurement limits intact. |
| Game assets | Check generation and load paths, run tests and the release build, then inspect the affected scene. |
| Blender script | Check Python syntax. For generation changes, run the README command on an isolated copy with Blender. Compare the output set and inspect it in the game. |
| Rendering, UI, camera, terrain | Inspect [release captures](../operate-app/SKILL.md). Exercise affected states outside the preview separately. |
| Controls, gameplay, scores | Test affected transitions in an [isolated play session](../explore-test/SKILL.md). Include restart and saved results when applicable. |
| Audio | Run affected tests. Inspect the [audio preview or live output](../audio-review/SKILL.md) for the changed path. |

A test of serialization covers only the encoded data. Check file creation and
reload separately for persistence changes. For performance claims, record the
build, hardware, resolution, scenario, duration, and measured frame times.
A preview that jumps between zones cannot establish sustained performance.
