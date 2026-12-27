---
name: deslop
description: Remove proven redundancy, stale information, and misleading patterns in code, tests, data, or prose.
---

# Clean a defined scope

1. Inventory scoped tracked and untracked files. Separate generated assets,
   binaries, dependencies, and lockfiles. Review the canonical skill files once.
2. Read each candidate in context. Compare it with a relevant sibling when
   available. Use the reference for each applicable file type.

   - [Code](CODE.md) covers Rust and the Blender generator.
   - [Data](DATA.md) covers configuration and serialized data.
   - [Tests](TEST.md) covers defect detection and the baseline checks.
   - [Prose](PROSE.md) covers technical text and agent instructions.

3. Check differences against the current contract and consumers. Keep unusual
   code with a valid purpose. For example, an explicit Bevy system order can
   protect event delivery. Use [dead-code-audit](../dead-code-audit/SKILL.md)
   for uncertain reachability.
4. For an audit, report findings only. For cleanup, edit only proven problems.
   Preserve intentional behavior and voice. Do not edit binary or generated
   outputs unless requested.
5. Run the smallest relevant [checks](../run-quality-gate/SKILL.md) after each
   group of edits. Read the final diff. Account for edited files, exclusions,
   unresolved items, and verification failures.
