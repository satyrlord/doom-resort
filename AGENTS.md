# Doom Resort agent instructions

## Start with the task

- Read the [README](README.md) for the game, controls, and build procedure.
  To select a workflow, use the [skill index](.github/skills/SKILLS.md).
- Try to use simple English when you answer the user.
- Agents are allowed to open visible browser windows only when asked by the
  owner or with the explicit permission of the owner. Use headless browsing
  when possible.
- Check staged, unstaged, and untracked files before edits. Read the affected
  code, tests, and current user decisions. Recheck each path before you write.
- Define an observable result. Preserve unrelated work. Keep reviews read-only
  unless the request includes repairs. Stage, commit, or publish only on request.
- Keep secrets out of logs and replies. Do not print the environment.
  Never include personal music, scores, or local captures in a change by default.

## Follow the game code

Doom Resort is a native Rust game that uses Bevy. Keep the relaxed downhill
demolition, the 1980s resort setting, and the comic, gore-free reactions unless
the user changes the design. If you change shared behavior, check Direct, Standard,
Scenic and Extended.

- Start at [main.rs](src/main.rs) for the desktop plugins. Check [lib.rs](src/lib.rs)
  for system order and run transitions. [State](src/state.rs) defines events and
  resources. [Scores](src/scores.rs) owns ranking and storage.
  A chain orders its own systems. Check dependencies between separate groups.
- Trace actions from [input.rs](src/input.rs) to the active screen or simulation.
  A press and a held control are different inputs. Check the keyboard and gamepad paths.
- For movement or collisions, check the terrain, camera, world streaming, and run reset
  together. Send each bystander reaction through `BystanderReactionEvent`.
- Check [audio](src/audio/mod.rs) for live playback, custom tracks, and export.
  The offline preview has its own event sequence.
- Before you change models or textures, check the
  [Blender generator](tools/generate_assets.py) and the related asset loaders. The
  script writes to the `assets/` folder of its own checkout. To compare outputs, run it
  in a separate copy. Preserve existing work on binary files.

## Verify the result

Select the applicable checks from the
[quality gate](.github/skills/run-quality-gate/SKILL.md). After the last game change,
run the tests and release build.
Use an [isolated session](.github/skills/operate-app/SKILL.md) for play tests.
Keep the player's `doom_resort_scores.json` intact.

Report what passed, what failed, and what you did not verify. Identify the type of each
result:

- screenshot
- direct listening
- live interaction
- hardware test
- measured performance

For technical text, obey the [writing policy](.github/skills/deslop/PROSE.md).
Preserve the game's voice in player-facing text.
