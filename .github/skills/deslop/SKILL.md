---
name: deslop
description: Audit or remove redundancy, stale information, and misleading patterns in code, tests, data, prose, or game UI. Use for a cleanup of a branch, file, folder, screen, or draft, or a check of text against the writing policy.
---

# Clean a defined scope

## Set the scope

- For a branch, compare it with the agreed base. If the base is `main`, use
  `git diff main...HEAD`. Clean only the changes that the branch introduced.
- For pending work, use the [review commands](../full-code-review/SKILL.md) to inspect
  the staged, unstaged, and untracked files. Keep local edits separate from the branch
  comparison.
- For named files, a folder, a screen, or a draft, stay in that selection. Read callers
  and related files for context only.

For a folder, include tracked and untracked files. Count linked skill files once at
their canonical paths. List generated assets, binaries, dependencies, and lockfiles
separately. Edit a generated or binary output only on request.

## Check each candidate

1. Read the adjacent material. Compare it with a relevant example from the same system
   or audience. Select the applicable guides.

   - [Code](CODE.md) covers Rust and the Python tools.
   - [Data](DATA.md) covers configuration and serialized data.
   - [Tests](TEST.md) covers defect detection and the baseline checks.
   - [Prose](PROSE.md) covers technical text, agent instructions, and game copy.
   - [UI](UI.md) covers menus, the heads-up display, and the run report.

2. Identify what the candidate adds and what changes without it. Check the contract and
   the consumers. For example, explicit Bevy system order can protect event delivery.
   If reachability is unclear, use [dead-code-audit](../dead-code-audit/SKILL.md).
3. For an audit, give the location, the evidence, the effect, and the smallest remedy.
   Do not infer the author from the style. If you find no issues, state what you
   checked. Stop here. Do not edit the files.
4. For cleanup, correct only confirmed problems. Preserve the behavior and the voice.
   If the evidence is not conclusive, keep the original and state what is uncertain.
5. After each group of edits, run the applicable
   [checks](../run-quality-gate/SKILL.md). Compare the result with the original.
6. Review the final diff. Report the changes, the exclusions, the unresolved items, and
   the check results. If no change was necessary, report that.
