---
name: full-code-review
description: Review a diff, branch, or pending work against Doom Resort behavior and repair confirmed findings when requested.
---

# Review a change set

1. Establish the base and scope. For pending work, inspect all three sources
   below and read the untracked files. For a branch, also compare against
   the agreed merge base. Check recent history for relevant decisions.

   ```powershell
   git status --short --branch --untracked-files=all
   git diff
   git diff --cached
   ```

2. Account for each scoped path before editing. Inspect binary changes with
   the relevant loader, generator, or capture. A diff marker alone gives
   no visual evidence. Read the [README](../../../README.md), current user
   requirements, changed code, callers, and tests.
3. Trace the affected paths. Select the risks that apply.

   - Check Bevy system order, deferred commands, event delivery, entity
     lifetime, and resets across pause, restart, and mode changes.
   - Follow input through state changes. Check for duplicate actions, lost
     focus, held buttons, and differences between controllers and keyboards.
   - Check movement at different frame times, collision boundaries, streaming
     limits, camera visibility, and asset loads.
   - Check scoring, sorting, file errors, and preservation of existing scores.
   - Check device lifetime, playlist transitions, sound effect delivery, and
     differences between live audio and offline output.

4. Verify each suspected defect with a reproduction or a concrete code path.
   Separate regressions from existing defects and uncertain risks. Report
   confirmed findings in impact order. Include the location, trigger,
   expected behavior, actual effect, evidence, and remedy.
5. For review only, stop after the report. If repairs are requested, fix
   each confirmed cause in scope. Add focused regression evidence and run
   the applicable [quality checks](../run-quality-gate/SKILL.md).
6. Review the final workspace state. Report resolved issues, blockers, and
   untested paths. If no findings remain, state the limits of the review.
