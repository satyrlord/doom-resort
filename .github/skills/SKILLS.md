# Doom Resort agent skills

Read the [repository instructions](../../AGENTS.md) first. Use the descriptions
to select a workflow. For module owners and tests, see the
[architecture guide](../../docs/architecture.md). Each row repeats the description from
its `SKILL.md`. If you change one, change the other.

| Skill | Action and use |
| --- | --- |
| [audio-review](audio-review/SKILL.md) | Listen to Doom Resort music and sound effects to assess balance, timing, and audible defects. Use for a request about how the game sounds, a custom playlist, or a WAV preview. |
| [clean-workspace](clean-workspace/SKILL.md) | Audit disk use or clean explicitly requested Cargo caches and temporary game outputs. Use for a question about workspace size or a request to remove build caches or test sessions. |
| [create-skill](create-skill/SKILL.md) | Create, adapt, or audit a repository skill and its discovery links. Use for a request to add, change, or check a skill in this repository. |
| [dead-code-audit](dead-code-audit/SKILL.md) | Audit unused Rust code, dependencies, and assets or remove items proven unreachable. Use for a request to find or remove dead code, or if deslop cannot prove that an item is in use. |
| [deslop](deslop/SKILL.md) | Audit or remove redundancy, stale information, and misleading patterns in code, tests, data, prose, or game UI. Use for a cleanup of a branch, file, folder, screen, or draft, or a check of text against the writing policy. |
| [explore-test](explore-test/SKILL.md) | Play-test a feature in the native game and report reproducible bugs and usability issues. Use for a request to try a feature, reproduce a bug in play, or test controls and menus. |
| [full-code-review](full-code-review/SKILL.md) | Review a diff, branch, or pending work against Doom Resort behavior and repair confirmed findings when requested. Use for a code review or a check before a commit or merge. |
| [grill-me](grill-me/SKILL.md) | Challenge a Doom Resort design or plan through a sequence of decisions before implementation. Use for a request to question, stress-test, or refine a proposal. |
| [improve-codebase-architecture](improve-codebase-architecture/SKILL.md) | Assess ownership and dependencies or refactor game systems without a change in behavior. Use for a request about code structure, coupling, module boundaries, or a refactor. |
| [operate-app](operate-app/SKILL.md) | Launch Doom Resort in isolation for interactive play, screenshots, or a WAV preview. Use for a request to run the game, capture screenshots, or export audio. |
| [run-quality-gate](run-quality-gate/SKILL.md) | Run or repair Doom Resort checks for a change, build failure, or release review. Use to verify a finished change or to diagnose a failed test, lint, or build. |

## Local discovery

Edit only the canonical packages in `.github/skills/`. Three optional local links point
to `../.github/skills`:

- `.agents/skills`
- `.claude/skills`
- `.codex/skills`

To add a link, do these steps:

1. Create the link. On Windows, use `..\.github\skills` for the target.
2. Add the root-relative path of the link to the `.git/info/exclude` file of the
   checkout. Start the path with a slash. Do not add the link to Git.
3. Make sure that the link opens the canonical folder.
4. Before you stage a change, run `git check-ignore -v` on the link.
