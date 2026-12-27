---
name: create-skill
description: Create, adapt, or audit a repository skill and its discovery links. Use for a request to add, change, or check a skill in this repository.
---

# Maintain a skill

1. Read the [project instructions](../../../AGENTS.md), the [index](../SKILLS.md),
   and the current package. Identify each trigger, output, failure case, and
   action that needs authorization. For an audit, report the findings and stop.
2. Edit only the canonical folder in `.github/skills/`.

   - Use the same lowercase name with hyphens for the folder and the YAML `name`.
   - Start `description` with the action. Then state when to select the skill.
   - Preserve the invocation settings.

3. Write the workflow. Obey the [writing policy](../deslop/PROSE.md).

   - Put the common steps and an observable result in `SKILL.md`.
   - If a reference applies only to some requests, link to it.
   - Keep each command in the document that owns it. Link to that document from
     other files.

4. Update the index. Check each local link and anchor.
5. Check each script in isolation. Include its failure path. Never test cleanup
   on real user data.
6. If the Codex validator is installed, run these commands for each changed
   folder. Set `$folder` to its canonical path. Use a Python environment with
   PyYAML.

   ```powershell
   $homeDir = if ($env:CODEX_HOME) { $env:CODEX_HOME } else { Join-Path $HOME '.codex' }
   $validator = Join-Path $homeDir 'skills/.system/skill-creator/scripts/quick_validate.py'
   python -X utf8 $validator $folder
   ```

7. Test a realistic request for each changed workflow. Make sure that the skill
   stops at the requested boundary.
8. If discovery changed, check the local link targets, the Git exclusions, and
   the available skill catalog separately.
9. Report the package results, the failed checks, and each invocation path that
   you did not test.
