---
name: run-quality-gate
description: Run or repair Doom Resort checks for a change, build failure, or release review. Use to verify a finished change or to diagnose a failed test, lint, or build.
---

# Verify a change

1. Read the [README](../../../README.md), the [manifest](../../../Cargo.toml), the
   affected code, and its tests. Record the initial state of the worktree.
2. Select the checks from the table below. For a full gate, include each applicable
   row. If the user set a limit on the checks, obey it.
3. Install the tools from the "Quality gate" section of the README. Run all commands
   from the repository root.
4. For all automated checks, run `python tools/quality-gate.py`. For a committed
   change, add `--base REV`. `REV` is the revision before the change.
5. Do the applicable game checks. If one check fails, continue with the independent
   checks. Use a release executable only after the current build succeeds.
6. If the user requested repairs, record the diagnostic before each repair. Correct
   the cause and repeat the failed check. Do not disable a check.
7. Review the final diff. Report each command, its result, each relevant warning, and
   each check that you did not run. Identify a failure as pre-existing only if you have
   baseline evidence. Report a full pass only if all required checks pass.

## Select checks

| Change | Evidence |
| --- | --- |
| Instructions or documentation | Compare the paths, commands, and links with the current files. For skills, use [create-skill](../create-skill/SKILL.md). |
| Rust or dependencies | Run focused tests. Then run the [automated gate](../../../tools/quality-gate.py). Correct the cause of each finding. Do not change the lint levels or the measurement limits. |
| Game assets | Check the generation and load paths. Run the tests and the release build. Then examine the affected scene. |
| Blender script | Check the Python syntax. If the generated output changes, run the README command on an isolated copy with Blender. Compare the output files. Then examine them in the game. |
| Rendering, UI, camera, terrain | Examine the [release captures](../operate-app/SKILL.md). Test the affected states that the preview does not show. |
| Controls, gameplay, scores | Test the affected transitions in an [isolated play session](../explore-test/SKILL.md). If applicable, include a restart and the saved scores. |
| Audio | Run the affected tests. Listen to the [audio preview or live output](../audio-review/SKILL.md) for the changed path. |

A serialization test covers only the encoded data. For a change to saved data, also
check that the game creates the file and loads it again.

For a performance claim, record the build, hardware, resolution, scenario, duration,
and measured frame times. The preview moves directly between zones. It does not prove
sustained performance.
