# Code slop

Read the complete file. Compare each changed block with nearby code for the same kind
of input. Check these candidates against the contract.

## Comments and errors

- comments that only repeat clear code
- comments that repeat a Rust type or function name
- errors that the code ignores or combines, so that distinct failures look the same
- debug output in production paths
- commented-out code and expired notes

Keep a comment that records a constraint that the code does not show. Examples are a
file format, a lifecycle, a Bevy behavior, or an audio limit.

## Types and control flow

- casts that hide a type mismatch or lose range, sign, or precision
- `unwrap` calls that bypass an available error path
- guards that a documented caller contract already guarantees
- Python `except` clauses that catch more errors than the code can handle
- symbols that have only part of a new name
- local flags that duplicate the state in `src/state.rs`

Before you remove a guard, verify the guarantee on each path to it. Check the result of
a failure. In [score storage](../../../src/scores.rs), a missing file and invalid JSON
both give an empty score list. Only invalid JSON needs a backup before the next save.
Keep that distinction.

For a suspect Rust `as` cast, check the source range and the destination type. Preserve
intentional rounding and the caller's policy for invalid values.

## Structure and dependencies

- helpers that duplicate a current function
- dependencies that no code uses
- wrappers that hide no policy or complexity
- types that duplicate an owned contract
- literal values that repeat a constant in [config.rs](../../../src/config.rs)

Keep a local constant that records an intentional constraint.

## Style

Obey the local conventions in the changed lines. For Rust, use `cargo fmt`. Then use
the [format check](../../../tools/check-rust-format.py) to find the regions that
rustfmt skips.
