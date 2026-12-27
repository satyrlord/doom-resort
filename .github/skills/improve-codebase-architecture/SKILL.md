---
name: improve-codebase-architecture
description: Assess ownership and dependencies or refactor game systems while preserving behavior.
---

# Improve a code boundary

1. Distinguish an analysis request from an authorized change. For a refactor,
   identify the behavior that must stay the same.
2. Trace one representative action through [system registration](../../../src/main.rs),
   [shared state](../../../src/state.rs), and its consumers. Include the
   schedule, reads, writes, events, deferred commands, and tests.
3. Pinpoint a concrete cost. Look for duplicate state, repeated reset rules,
   an implicit order between systems, or a feature that requires unrelated
   edits. Check whether a shared resource actually needs each mutable borrow.
4. Propose the smallest change that gives one owner responsibility. Compare
   the number of callers, duplicate branches, or affected modules before and
   after. Explain migration effects and rank alternatives by benefit and risk.
   For analysis only, finish with the proposal and its test.
5. Before edits, establish a regression check. For example, compare the state
   after two starts, or count cue events for one impact. Control the seed and
   time step where behavior depends on them.
6. Change one boundary at a time. Preserve schedule dependencies, event
   visibility, asset handles, saved fields, and device lifetimes as applicable.
   Keep feature changes outside a refactor.
7. Run focused tests for each step and the applicable
   [quality checks](../run-quality-gate/SKILL.md) after the change. Compare
   the result with the original cost and behavior. Report remaining risks.
