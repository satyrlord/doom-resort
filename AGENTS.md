# Doom Resort agent instructions

## Start with the task

- Read the [README](README.md) for the game, controls, and build procedure.
  Use the [skill index](.github/skills/SKILLS.md) to select a workflow.
- Try to use simple English when answering the user.
- Check staged, unstaged, and untracked files before edits. Read the affected
  code, tests, and current user decisions. Recheck each path before you write.
- Define an observable result. Preserve unrelated work. Keep reviews read-only
  unless the request includes repairs. Stage, commit, or publish only on request.
- Keep secrets out of logs and replies. Do not print the environment.
  Never include personal music, scores, or local captures in a change by default.

## Follow the game code

Doom Resort is a native Rust game that uses Bevy. Keep the relaxed downhill
demolition, the 1980s resort setting, and the comic, gore-free reactions unless
the user changes the design. Check both Resort Tour and Endless Carnival when
you change shared behavior.

- Start at [main.rs](src/main.rs) for system registration, order, and run
  transitions. Check [state.rs](src/state.rs) for events, resources, and scores.
  A chain orders its own systems. Check dependencies between separate groups.
- Trace actions from [input.rs](src/input.rs) to the active screen or simulation.
  Distinguish a press from a held control. Check keyboard and gamepad paths.
- For movement or collisions, check the terrain, camera, world streaming, and
  run reset together. Keep bystander reactions behind `BystanderReactionEvent`.
- Check [audio](src/audio/mod.rs) for live playback, custom tracks, and export.
  The offline preview has its own event sequence.
- Check [the Blender generator](tools/generate_assets.py) and the corresponding
  asset loaders before you change models or textures. The script writes into
  `assets/` relative to its own location. Run it in a separate copy when you
  need to compare outputs. Preserve existing work on binary files.

## Verify the result

Use the [quality gate](.github/skills/run-quality-gate/SKILL.md) for the scope
of the change. After the last game change, run the tests and release build.
Use an [isolated session](.github/skills/operate-app/SKILL.md) for play tests.
Keep the player's `doom_resort_scores.json` intact.

Report what passed, failed, or remains unverified. Distinguish screenshots,
direct listening, live interaction, hardware tests, and measured performance.
Use the [writing guidance](.github/skills/deslop/PROSE.md) for technical text.
Preserve the game's voice in player-facing text.
