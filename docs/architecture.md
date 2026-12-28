# Doom Resort architecture

Use the [Rust library](../src/lib.rs) for the simulation and local records.
Use the [desktop executable](../src/main.rs) to combine the simulation with the game window,
input devices, interface, renderer and sound.

## Module owners

| Owner | Responsibility |
| --- | --- |
| [SimulationPlugin](../src/lib.rs) | Run transitions, resets, system order, time and random seeds |
| [Game state](../src/state.rs) | Commands, events, run statistics, game modes and score calculation |
| [ScorePlugin](../src/scores.rs) | Top ten, tie order, recovery, and file access |
| [Physics](../src/snowball.rs) and [terrain](../src/terrain.rs) | Snowball controls, growth, slopes, ramps and terraces |
| [World generation](../src/world_gen.rs) | Segment selection, [zone layouts](../src/world_gen/), object identities and removal |
| [Property](../src/destructibles.rs) and [bystander](../src/bystanders.rs) systems | Impacts, reactions and rewards |
| [ControlsPlugin](../src/input.rs) | Keyboard, gamepad, menu navigation input and rumble |
| [InterfacePlugin](../src/ui/mod.rs) | Screen layout, focus, text, player choices and feedback |
| [ResortViewPlugin](../src/view/mod.rs) | Models, lights, camera, terrain meshes, particles and trophies |
| [GameAudioPlugin](../src/audio/mod.rs) | Device, playlist, mixer, sound settings and preview export |
| [Preview capture](../src/preview.rs) | Asset checks, staged screenshots and output errors |

## How a frame works

The `GameSet` sequence orders the Bevy systems in `Update`.

1. **Input** maps physical controls to `DriveInput` and `MenuInput`.
   Hop is a single press. Steering, brake, Ram and Scoop-Drift are held inputs.
2. **Controls** reads the active screen and sends `RunCommand` or `AudioAction`.
   Screenshot capture disables this set.
3. **Reset** advances the game clock and processes the run command.
   A new run resets the clock and sends `WorldReset`. Pause stops the clock.
4. **Simulate** moves the snowball, generates terrain features and resolves impacts.
   The simulation sends one `BystanderReactionEvent` per contact.
   The reaction system awards points once per person.
5. **Present** reads the results and updates the scene, interface, and rumble.
   The view adds render components to new entities with a `Model` identifier.

The plugin processes audio controls after Reset and before Present.
In `PostUpdate`, the audio plugin sends the current levels and sound cues to the mixer.
The simulation checks for the palace and the finish line after all impacts.
A Tour finish takes priority over a Pause command in the same frame.
Bevy applies the next state at the next state transition.

On entry to Report, `ScoreSet` records the run and attempts the save.
The report reads the result after this set. With `ScorePlugin { path: None }`,
the records stay in memory.

## Change a screen

1. Edit the screen under [ui](../src/ui/).
2. Read `GameSession`, `RunStats`, `Snowball` and `AudioSettings` as shared resources or components.
3. Send a command for a change to the run or a sound setting.
4. Keep display text and number formats in the interface.
5. Test the screen with a keyboard and a gamepad. Check mouse input separately.

Use the [controls tests](../src/tests/controls.rs) for focus, held inputs and menu actions.
The [presentation tests](../src/tests/presentation.rs) cover visual resets and mesh bounds.
Use [isolated play](../.github/skills/operate-app/SKILL.md) for the actual window.

## Change a game rule

Keep game rules independent of scene loads, audio devices and UI entities.
Use `Snowball::pos()` for the player position. The view owns the player's visual transform.
For other objects, the simulation uses world coordinates. Downhill distance is negative Bevy Z.

Use a fixed seed and manual time for repeatable tests. Layout and impact effects
have separate random streams. Resolve simultaneous contacts by position and property values.
Bevy can change entity order when the view adds a component.

The [simulation tests](../src/tests/simulation.rs) cover both modes.
The [integration tests](../src/tests/runs.rs) compare a complete Tour with and without
desktop systems, frame by frame. Both paths use [shared fixtures](../src/tests/common.rs).

## Verification commands

Run these commands from the repository root.

```powershell
# Test simulation and score storage without the desktop dependencies.
cargo test --lib --no-default-features --locked

# Test the interface and game adapters without a window or an audio device.
cargo test --bin doom-resort --locked

# Run the complete automated gate.
python tools/quality-gate.py
```

See the [verification guide](../.github/skills/run-quality-gate/SKILL.md)
for additional checks with the release build.
