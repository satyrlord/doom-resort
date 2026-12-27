# Test slop

Identify which defect each test can detect. Investigate suspicious patterns
before you change a test.

## Contents

- [Qualification evidence](#qualification-evidence)
- [High-confidence candidates](#high-confidence-candidates)
- [Contract-tracing candidates](#contract-tracing-candidates)
- [Valid counterexamples](#valid-counterexamples)
- [Cleanup process](#cleanup-process)
- [Dispositions](#dispositions)

## Qualification evidence

Before you edit a candidate, identify its protected behavior and relevant
defect. Check current code, the contract, and related tests if available.

For example, a score test can verify sorting and JSON serialization without
writing a file. Keep that coverage. If a change affects the save path, test
file creation and reload in a separate directory.

Coverage, test count, file size, mock count, and assertion count are not proof.
Coverage shows execution. It does not prove that a test checked a meaningful
result.

## High-confidence candidates

- empty bodies, tautologies, self-equality, and assertions that accept almost
  any result
- stale `#[ignore]` markers or disabled test modules
- files that current runner configuration cannot discover
- missing imports, feature-only compile failures, and fixtures that conflict
  with contracts
- a mocked subject under test
- assertions that repeat a configured mock result
- leaked environment variables, files, device state, or fixture state
- real sleeps, arbitrary timeouts, and immediate reads of eventual UI state
- native UI assertions that check coordinates only and hide user intent
- blind capture updates, unstable snapshots, and debug output

## Contract-tracing candidates

- happy paths that omit owned failures or boundaries
- assertions on private methods or unowned call order
- expected values that restate production code
- mocks for fast deterministic collaborators
- several tests with the same setup and behavioral assertion
- one test that mixes unrelated behavior
- shared setup that hides or performs unused work
- broad snapshots that exceed the stable public contract
- built-artifact paths that add no integration or runtime evidence

## Valid counterexamples

- the Rust test runner detects a panic, compile, callback, or non-panic contract
  without an explicit assertion
- several assertions describe one coherent outcome
- a table or literal makes boundaries clear
- a mock controls a slow, destructive, random, or external boundary
- exact interaction is the public contract
- a fixed wait is part of an explicit timing contract
- a focused snapshot owns a stable render, schema, or serialized value
- a simple test protects an important invariant
- small duplication improves isolation and local clarity

## Cleanup process

1. Read the Cargo manifest, feature settings, production code, contract, and
   relevant tests.
   Record the runner, environment, fixtures, and expected behavior.
2. Run the candidate unchanged with the narrowest configured command.
   Record the result and any existing failures.
3. State the unique behavior and defect for each candidate.
4. If the result is uncertain, introduce a controlled fault in an isolated
   copy when possible. Check that the test fails for the expected reason.
   Discard the copy.
5. Select the smallest safe action from the list below.
6. Run every changed test and the test suite that owns it.
7. Report each decision, failure, and unverified case.

For a native UI test, use the [release build](../operate-app/SKILL.md).
Inspect captures for appearance. Exercise navigation and focus in the game.

## Dispositions

- **Keep** a test with unique coverage or unresolved value.
- **Refactor** an unstable assertion to check an observable result.
- **Merge** similar tests only if distinct cases remain visible.
- **Delete** an empty or proven duplicate test if no protection is lost.
- **Replace** a broken test that provides the only check for a contract.
