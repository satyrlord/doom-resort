# Code slop

Use the complete file and a related file if available. Check each difference
against the contract and behavior.

## Comments and errors

- comments that only restate clear code
- comments that duplicate Rust type or function names
- swallowed errors that hide distinct failures
- debug logs in production paths
- commented implementations and expired migration notes

Keep comments that preserve a non-obvious format, lifecycle, native UI, audio,
or architecture constraint.

## Types and control flow

- unchecked conversions or `unwrap` calls that bypass an available error path
- guards already guaranteed by a documented caller contract
- broad catches that hide actionable failures
- half-renamed symbols and abandoned imports
- local flags that duplicate an owned state model

Before you remove a guard, prove its upstream invariant and error policy.

## Structure and dependencies

- helpers that duplicate a current utility
- imports with no current package or export
- wrappers that hide no policy or complexity
- types that duplicate an owned contract
- environment values that bypass the configuration code

Keep local constants that express intentional constraints.

## Style

Match the file family for imports, extensions, quotes, indentation, punctuation,
and blank lines. If the repository formatter owns those rules, use it.
