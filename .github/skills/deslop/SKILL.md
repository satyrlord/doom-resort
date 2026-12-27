---
name: deslop
description: Audit or remove redundancy, stale information, and misleading patterns in code, tests, data, prose, or game UI.
---

# Clean a defined scope

## Set the scope

- For a branch, compare with the agreed base. If the base is `main`, use
  `git diff main...HEAD`. Limit cleanup to changes the branch introduced.
- For pending work, use the [review commands](../full-code-review/SKILL.md)
  to inspect staged, unstaged, and untracked files. Keep local edits separate
  from the branch comparison.
- For named files, a folder, a screen, or a draft, stay within that selection.
  Read callers and related files for context only.

For a folder, include tracked and untracked files. Count linked skill files
once at their canonical paths. Separate generated assets, binaries,
dependencies, and lockfiles. Edit generated or binary outputs only on request.

## Check each candidate

1. Read the surrounding material. Compare it with a relevant example from the
   same system or audience. Select the applicable guides.

   - [Code](CODE.md) covers Rust and the Blender generator.
   - [Data](DATA.md) covers configuration and serialized data.
   - [Tests](TEST.md) covers defect detection and the baseline checks.
   - [Prose](PROSE.md) covers technical text, agent instructions, and game copy.
   - [UI](UI.md) covers menus, the heads-up display, and the run report.

2. Identify what the candidate adds and what would change without it.
   Check the contract and consumers. For example, explicit Bevy system order
   can protect event delivery. If reachability is unclear, use
   [dead-code-audit](../dead-code-audit/SKILL.md).
3. For an audit, give the location, evidence, effect, and smallest remedy.
   Do not infer authorship from style. If you find no issues, state what
   you checked. Stop here without edits or a rewrite.
4. For cleanup, correct only confirmed problems. Preserve behavior and voice.
   If the evidence is inconclusive, keep the original and state what remains
   uncertain.
5. Run the applicable [checks](../run-quality-gate/SKILL.md) after each group
   of edits. Compare the result with the original and review the final diff.
   Report changes, exclusions, unresolved items, and check results. If no
   change was necessary, say so.
