---
name: clean-workspace
description: Audit disk use or clean explicitly requested Cargo caches and temporary game outputs. Use for a question about workspace size or a request to remove build caches or test sessions.
---

# Review workspace storage

1. Set the scope from the request. For a size question or a cleanup plan,
   inspect only.
2. Run `git status --short --untracked-files=all` and record the result. Check
   the ignore rules. An ignored path can contain unique work.
3. For the local Cargo directory, run the [target helper](scripts/target.py)
   from the project root. Use Python 3.10 or later.

   ```powershell
   python -I -B .github/skills/clean-workspace/scripts/target.py
   ```

   Report `logical_bytes`, `unique_bytes`, and `exclusive_bytes` for each
   requested directory. A parent row includes its children. `exclusive_bytes`
   estimates the file bytes that a removal can recover. It excludes files with
   hard links outside the directory.
4. For temporary sessions, check the exact paths, active processes, references,
   and retained copies. Do not follow reparse points. Keep these items:

   - scores and personal tracks
   - original assets and uncommitted work
   - release binaries
   - evidence that a review still needs
   - the skill directories and their links

   If the owner of a file is unknown or an inspection fails, keep the file.
5. For an audit, report the candidates and the estimated savings. Then stop.
   Do not remove a file.
6. If the user authorized a removal, compare each path with the inventory again.
   Make sure that each path is inside the requested directory.

   - Remove only confirmed disposable outputs.
   - Use literal paths.
   - For a cache request, do not run a general `cargo clean`.

7. Do this step only if the user explicitly requested the removal of
   `target/debug/incremental/`. The command needs Windows and PowerShell 7.

   1. Wait until all Rust builds stop.
   2. If a release binary is present, record its hash.
   3. Run this command:

      ```powershell
      python -I -B .github/skills/clean-workspace/scripts/target.py --clear-incremental
      ```

   4. If the validation or the Cargo lock fails, find the cause. Do not force
      the removal.

8. Repeat the inventory. Check the release hash, the retained outputs, the links,
   and the Git status.
9. Report the removals and the failures. Report the estimated savings and the
   measured change in free space as separate values.
