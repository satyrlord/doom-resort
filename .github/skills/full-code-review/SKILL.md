---
name: full-code-review
description: Review a diff, branch, or pending work against Doom Resort behavior and repair confirmed findings when requested. Use for a code review or a check before a commit or merge.
---

# Review a change set

1. Identify the base and the scope.

   - For pending work, run these commands and read the untracked files.
   - For a branch, also compare it with the agreed merge base.
   - Read the recent history for relevant decisions.

   ```powershell
   git status --short --branch --untracked-files=all
   git diff
   git diff --cached
   ```

2. List each path in scope. Read the [README](../../../README.md), the current user
   requirements, the changed code, its callers, and its tests. For a binary change,
   use the relevant loader, generator, or capture. A diff marker alone gives no
   visual evidence.
3. Trace the affected paths. Select the risks that apply.

   - Check system order, deferred commands, event delivery, and entity lifetime.
   - Check resets after a pause, a restart, and a mode change.
   - Trace input through state changes. Look for duplicate actions, lost focus, and
     held buttons.
   - Compare the controller path with the keyboard path.
   - Check movement at different frame times and at collision boundaries.
   - Check world streaming limits, camera visibility, and asset loads.
   - Check score calculation, sort order, and file errors. Make sure that existing
     scores stay intact.
   - Check audio device lifetime, playlist transitions, and sound effect delivery.
   - Compare live audio with the offline export.

4. Verify each suspected defect with a reproduction or a concrete code path.
   Report regressions, existing defects, and uncertain risks as separate groups.
5. Report the confirmed findings in order of impact. For each finding, include
   these items:

   - the location and the trigger
   - the expected behavior and the actual effect
   - the evidence
   - the remedy

6. For a review only, stop after the report. If the user requested repairs, correct
   each confirmed cause in scope. Add a focused regression test. Then run the
   applicable [quality checks](../run-quality-gate/SKILL.md).
7. After repairs, review the final state of the workspace. Report the corrected
   issues, the blockers, and the paths without a test. If no findings remain, state
   the limits of the review.
