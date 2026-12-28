---
name: improve-codebase-architecture
description: Assess ownership and dependencies or refactor game systems without a change in behavior. Use for a request about code structure, coupling, module boundaries, or a refactor.
---

# Improve a code boundary

1. Find out whether the user requested an analysis or authorized a change. For a
   refactor, identify the behavior that must stay the same.
2. Trace one representative action through
   [desktop registration](../../../src/main.rs),
   [simulation order](../../../src/lib.rs),
   [shared state](../../../src/state.rs), and its consumers. Include the schedule,
   reads, writes, events, deferred commands, and tests.
3. Identify a concrete cost. Look for these causes:

   - duplicate state
   - repeated reset rules
   - an implicit order between systems
   - a feature that requires unrelated edits
   - a mutable borrow that a system does not need

4. Propose the smallest change that gives the responsibility to one owner.

   - Compare the number of callers, duplicate branches, or affected modules before
     and after the change.
   - Explain what each caller must change.
   - Put the alternatives in order of benefit and risk.

   For an analysis only, report the proposal and its test. Then stop.
5. Before you edit, add or select a regression check. For example, compare the state
   after two starts, or count the cue events for one impact. If the behavior depends
   on random values or the time step, control them.
6. Change one boundary at a time. Preserve the schedule dependencies, event delivery,
   asset handles, saved fields, and device lifetimes. Do not change a feature in a
   refactor.
7. Run focused tests after each step. After the last step, run the applicable
   [quality checks](../run-quality-gate/SKILL.md).
8. Compare the result with the original cost and behavior. Report the remaining
   risks.
