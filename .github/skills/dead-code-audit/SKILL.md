---
name: dead-code-audit
description: Audit unused Rust code, dependencies, and assets or remove items proven unreachable. Use for a request to find or remove dead code, or if deslop cannot prove that an item is in use.
---

# Prove reachability

1. For an audit, do not change the worktree. For a removal request, identify the
   exact scope. Read the [manifest](../../../Cargo.toml), the relevant tests, and
   the [documented entry points](../../../README.md).
2. List the candidates. Use the applicable sources:

   - compiler diagnostics
   - `cargo clippy --all-targets`
   - text searches
   - `cargo tree -e features`

   A warning or a missing direct call alone does not justify a removal.
3. Trace each candidate from its possible roots.

   - Check [desktop plugins](../../../src/main.rs) and
     [simulation systems](../../../src/lib.rs).
   - Check the event readers, observers, derives, trait implementations, and
     test builds.
   - Check the preview arguments and each game mode.
   - Before you remove a field, compare its serialized name with the saved scores.
   - Trace asset names through [world creation](../../../src/world_gen.rs),
     [model paths](../../../src/view/models.rs),
     [terrain textures](../../../src/view/terrain.rs), and the
     [Blender generator](../../../tools/generate_assets.py).
   - Check formatted paths, scene labels, embedded textures, and generator inputs.
   - Check the documentation, the tools, and the local discovery links.
   - The game loads personal music by file extension. The source has no literal
     path to these files.

4. Classify each item as live, dead, or unresolved. For a live item, give the path
   to its consumer. For a dead item, give the evidence that excludes each possible
   path. Keep an item that has an unresolved dynamic use or a documented reason.
5. For an audit, report the classification and stop. If the user authorized
   cleanup, remove the smallest proven set.
6. After a removal, repeat the affected [checks](../run-quality-gate/SKILL.md).
   Check for broken references and missing runtime assets.
7. Report each decision and the limits of its verification.
