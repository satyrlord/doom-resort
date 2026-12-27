# Doom Resort agent skills

Read the [repository instructions](../../AGENTS.md) first. Use the description
in each `SKILL.md` to select the workflow. Keep this table in sync with those
descriptions.

| Skill | Action |
| --- | --- |
| [audio-review](audio-review/SKILL.md) | Listen to Doom Resort music and sound effects to assess balance, timing, and audible defects. |
| [clean-workspace](clean-workspace/SKILL.md) | Audit disk use or clean explicitly requested Cargo caches and temporary game outputs. |
| [create-skill](create-skill/SKILL.md) | Create, adapt, or audit a repository skill and its discovery links. |
| [dead-code-audit](dead-code-audit/SKILL.md) | Audit unused Rust code, dependencies, and assets or remove items proven unreachable. |
| [deslop](deslop/SKILL.md) | Audit or remove redundancy, stale information, and misleading patterns in code, tests, data, prose, or game UI. |
| [explore-test](explore-test/SKILL.md) | Play-test a feature in the native game and report reproducible bugs and usability issues. |
| [full-code-review](full-code-review/SKILL.md) | Review a diff, branch, or pending work against Doom Resort behavior and repair confirmed findings when requested. |
| [grill-me](grill-me/SKILL.md) | Challenge a Doom Resort design or plan through a sequence of decisions before implementation. |
| [improve-codebase-architecture](improve-codebase-architecture/SKILL.md) | Assess ownership and dependencies or refactor game systems while preserving behavior. |
| [operate-app](operate-app/SKILL.md) | Launch Doom Resort in isolation for interactive play, screenshots, or a WAV preview. |
| [run-quality-gate](run-quality-gate/SKILL.md) | Run or repair Doom Resort checks for a change, build failure, or release review. |

## Local discovery

Edit only the canonical packages in `.github/skills/`. The optional local links
`.agents/skills`, `.claude/skills`, and `.codex/skills` each point to
`../.github/skills`. On Windows, use `..\.github\skills` for the link target.
Keep the links out of Git. For each local link, add its
root-relative path with a leading slash to the checkout's `.git/info/exclude`.
Verify the targets and use `git check-ignore -v` before staging any changes.
