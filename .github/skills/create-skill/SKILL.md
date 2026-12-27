---
name: create-skill
description: Create, adapt, or audit a repository skill and its discovery links.
---

# Maintain a skill

1. Read the [project instructions](../../../AGENTS.md), the [index](../SKILLS.md),
   and the current package. Identify each trigger, output, failure case, and
   action that needs authorization.
2. Edit the canonical folder in `.github/skills/`. Use the same lowercase
   hyphenated name for the folder and the YAML `name`. Start `description`
   with the action. State when to select it. Preserve invocation settings.
3. Put common steps and an observable result in `SKILL.md`. Link to conditional
   references where needed. Keep each command with its owner. Follow the
   [writing guidance](../deslop/PROSE.md).
4. Update the index. Check each local link and anchor. Check each script in
   isolation, including its failure path. Never test cleanup on real user data.
5. If the Codex validator is installed, run the following command for each
   changed folder. Set `$folder` to its canonical path. Use a Python environment
   with PyYAML.

   ```powershell
   $homeDir = if ($env:CODEX_HOME) { $env:CODEX_HOME } else { Join-Path $HOME '.codex' }
   $validator = Join-Path $homeDir 'skills/.system/skill-creator/scripts/quick_validate.py'
   python $validator $folder
   ```

6. Test a realistic request for each changed workflow. Check that the skill
   stops at the requested boundary. For discovery changes, verify the local
   link targets, Git exclusions, and available skill catalog separately.
7. Report the package results, failed checks, and any untested invocation path.
