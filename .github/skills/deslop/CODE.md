# Code slop

Read the complete file. Compare each changed block with nearby code that
handles the same kind of input. Check these candidates against the contract.

## Comments and errors

- comments that only restate clear code
- comments that duplicate Rust type or function names
- swallowed errors that hide distinct failures
- debug logs in production paths
- commented implementations and expired migration notes

Keep comments that preserve a non-obvious format, lifecycle, native UI, audio,
or architecture constraint.

## Types and control flow

- casts that hide a type mismatch or discard range, sign, or precision
- `unwrap` calls that bypass an available error path
- guards already guaranteed by a documented caller contract
- broad catches that hide actionable failures
- half-renamed symbols and abandoned imports
- local flags that duplicate an owned state model

Before you remove a guard, verify the guarantee on every path to it.
Check what happens on failure. In [score storage](../../../src/state.rs),
a missing file and invalid JSON both produce an empty score list. Only the
second case requires a backup before the next save. Keep that distinction.

For a suspect Rust `as` cast, check the source range and destination type.
Preserve intentional rounding and the caller's policy for invalid values.

## Structure and dependencies

- helpers that duplicate a current utility
- imports with no current package or export
- wrappers that hide no policy or complexity
- types that duplicate an owned contract
- environment values that bypass the configuration code

Keep local constants that express intentional constraints.

## Style

Follow local conventions in the changed lines. Use the repository formatter
where applicable. In the Blender generator, check why a Python import is
local before you move it. An optional module can fail at startup if you
import it unconditionally.
