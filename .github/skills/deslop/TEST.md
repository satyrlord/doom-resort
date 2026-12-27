# Test slop

Identify the defect that each test can detect. Examine a suspicious pattern before you
change the test.

## Evidence

Before you edit a candidate, identify the behavior that it protects and the relevant
defect. Check the current code, the contract, and the related tests.

For example, a score test can verify the sort order and the JSON data without a file.
Keep that test. If a change affects the save path, also test the file in a separate
directory. Create the file and load it again.

Coverage, test count, file size, mock count, and assertion count are not proof.
Coverage shows only that the code ran. It does not show that a test checked a useful
result.

## Strong candidates

- empty tests, comparisons of a value with itself, and assertions that accept almost
  any result
- stale `#[ignore]` markers or disabled test modules
- test files that `cargo test` or `unittest` cannot discover
- fixtures that conflict with the contract
- a mock that replaces the code under test
- assertions that only repeat the configured result of a mock
- environment variables, files, or state that remain after a test
- sleeps and arbitrary timeouts
- UI assertions that check only coordinates and not the result for the player
- debug output

## Candidates that need a contract check

- tests of the normal path that omit the failures and limits of the same code
- assertions on private functions or on a call order that no contract requires
- expected values that repeat the production calculation
- mocks for fast code with a repeatable result
- several tests with the same setup and the same assertion
- one test that checks unrelated behavior
- shared setup that a test does not use

## Valid patterns

Do not remove a test only because it has one of these patterns:

- The test has no assertion, but the runner detects a panic or a compile failure.
- Several assertions describe one result.
- A table or a literal makes the limits clear.
- A mock controls a slow, destructive, random, or external dependency.
- The exact interaction is the public contract.
- A fixed wait is part of a time contract.
- A simple test protects an important rule.
- A small duplication keeps the tests independent and clear.

## Cleanup procedure

1. Read the manifest, the production code, the contract, and the relevant tests.
   Record the runner, the environment, the fixtures, and the expected behavior.
2. Run the unchanged candidate with the narrowest command. Record the result and each
   existing failure.
3. State the unique behavior and the defect for each candidate.
4. If the value of the test is uncertain, put a controlled fault in an isolated copy.
   Make sure that the test fails for the expected reason. Then discard the copy.
5. Select the smallest safe action from the list below.
6. Run each changed test and its test suite.
7. Report each decision, each failure, and each case that you did not verify.

For UI behavior, use the [release build](../operate-app/SKILL.md). Examine captures for
the appearance. Test navigation and focus in the game.

## Actions

- **Keep** a test with unique coverage or an unresolved value.
- **Refactor** an unstable assertion so that it checks an observable result.
- **Merge** similar tests only if each distinct case stays visible.
- **Delete** an empty or proven duplicate test if no protection is lost.
- **Replace** a broken test that is the only check for a contract.
