---
name: clean-workspace
description: Audit disk use or clean explicitly requested Cargo caches and temporary game outputs.
---

# Review workspace storage

1. Set the scope from the request. For a size question or a cleanup plan,
   inspect only. Record `git status --short --untracked-files=all` and check
   the actual ignore rules. An ignored path can contain unique work.
2. For the local Cargo directory, run the [target helper](scripts/target.py)
   from the project root with Python 3.10 or later.

   ```powershell
   python -I -B .github/skills/clean-workspace/scripts/target.py
   ```

   Report `logical_bytes`, `unique_bytes`, and `exclusive_bytes` for the
   requested directories. Parent rows include children. The last field
   estimates recoverable file bytes after accounting for hard links.
3. For temporary sessions, check the exact paths, active processes, references,
   and retained copies. Keep scores, personal tracks, original assets,
   uncommitted work, release binaries, and evidence still needed for review.
   Keep the skill directories and their links. Do not follow reparse points.
   Treat unknown ownership or a failed inspection as a reason to keep a file.
4. For an audit, report candidates and estimated savings. Stop before removal.
5. For authorized removal, verify that each path still matches the inventory
   and stays inside the requested directory. Remove only confirmed disposable
   outputs. Use literal paths. Avoid a general `cargo clean` for a cache request.
6. Only for explicit removal of `target/debug/incremental/` on Windows, wait
   for Rust builds to stop. Record the release binary hash if present. Run
   the command below with PowerShell 7 available. If validation or the Cargo
   lock fails, inspect the cause. Do not force removal.

   ```powershell
   python -I -B .github/skills/clean-workspace/scripts/target.py --clear-incremental
   ```

7. Repeat the inventory. Check the release hash, retained outputs, links, and
   Git status. Report removals and failures. Distinguish estimated savings
   from the measured change in free space.
