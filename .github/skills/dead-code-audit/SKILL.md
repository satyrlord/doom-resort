---
name: dead-code-audit
description: Audit unused Rust code, dependencies, and assets or remove items proven unreachable.
---

# Prove reachability

1. For an audit, keep the worktree intact. For a removal request, identify
   the exact scope. Read the [manifest](../../../Cargo.toml), relevant tests,
   and [documented entry points](../../../README.md).
2. List candidates from compiler diagnostics, `cargo clippy --all-targets`,
   searches, and `cargo tree -e features` as applicable. A warning or missing
   direct call alone cannot justify removal.
3. Trace each candidate from its possible roots.

   - Check [main.rs](../../../src/main.rs), plugin setup, schedule registration,
     event readers, observers, derives, trait implementations, and test builds.
   - Check both preview arguments and each game mode. Check serialized names
     against saved scores before removing fields.
   - Trace asset names through [world creation](../../../src/world_gen.rs),
     [terrain](../../../src/terrain.rs), and [Blender](../../../tools/generate_assets.py).
     Check formatted paths, scene labels, embedded textures, and generator inputs.
   - Check documentation, tools, and local discovery links. User-provided
     music can load by extension without a literal path in source.

4. Classify each item as live, dead, or unresolved. Give a path to the
   consumer or the evidence that excludes every applicable path. Keep items
   with an unresolved dynamic use or a documented reason to remain.
5. For authorized cleanup, remove the smallest proven set. Repeat the affected
   [checks](../run-quality-gate/SKILL.md). Check for broken references and
   missing runtime assets. Report each decision and its verification limits.
