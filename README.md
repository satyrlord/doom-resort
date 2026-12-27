# Doom Resort: Piscu Rosu '84

Roll a snowball through a 1980s Eastern Bloc ski resort. Crush fences, cars
and hotels as the snowball grows. Keep the combo alive to increase your score.
Skiers and tourists tumble away unharmed. There are no enemies or death traps.

Doom Resort is a native 3D game built with Rust and Bevy.
`adirberkowitz.com/avalanche` is the inspiration for this game.

## Features

- **Resort Tour** takes about five minutes. Flatten the palace to start the
  finale. If you miss it, the tour ends at 5,400 m.
- **Endless Carnival** repeats the four zones each lap. To end a run and
  record your score, select **Finish & Print Report** in Pause.
- An elevated chase camera follows the snowball downhill. The 34
  [Blender models](assets/models/) include *Mici & Vin Fiert* kiosks,
  Dacia 1310s and the *Palatul Sporturilor de Iarnă '84*.
- The Underscore Orkestra and John Bartmann provide the Balkan folk
  soundtrack. The menu and report share one theme. Each zone has its own
  track. See the [credits and licenses](CREDITS.md).

## Controls

| Action | Xbox Controller | Keyboard |
| --- | --- | --- |
| Steer | Left Stick / D-Pad | `A` / `D` or Left / Right |
| Brake & Tight Carve | `LT` (analog) | `S` / Down |
| Ram (`+1` Crush Tier) | `RT` (analog) | `W` / Up |
| Hop / Mid-Air Ground-Slam | `A` | `Space` |
| Wide Scoop-Drift | `B` | `Shift` |
| Pause Menu | `Start` | `Esc` |
| Switch Music Source | `Select` | `M` |
| Move menu focus | Left Stick / D-Pad | `W` / `A` / `S` / `D` or arrow keys |
| Confirm selection | `A` | `Enter` or `Space` |
| Close high scores or Pause | `B` | `Esc` |

You can also click menu buttons with the mouse. Xbox controllers support
dual-motor rumble.

Press Hop once to jump. Press it again in the air to slam.
If Ram stamina is empty, release the trigger or key. Press it again after some stamina
returns.

### Music and sound

Put personal `.mp3`, `.ogg`, `.wav`, or `.flac` files in
[`assets/music/`](assets/music/README.txt) under the working directory.
To change the playlist, use **Switch Music Source** in Pause or the shortcut above.
Sound effects stay active when you switch.

In Pause, select **Music** or **Sound** to turn that channel on or off.
**Music** controls the soundtrack, the fanfares, and the custom playlist.
**Sound** controls the effects, the snow roll sound, and the menu clicks.
Use **-** and **+** to adjust the volume. If you turn a channel off, it keeps its
volume.
Your settings apply until you close the game.

### High scores

The game saves the top ten scores in `doom_resort_scores.json` in the working
directory. If the game cannot read that file, it keeps a backup before the
next save. The first backup is `doom_resort_scores.json.unreadable-1`.
Each subsequent backup uses the next free number.

## Build and Run

Run these commands from the repository root.

```powershell
cargo test
cargo build --release
.\target\release\doom-resort.exe
```

For a standalone build, copy these items to the folder of the executable:

- `assets/`
- `licenses/`
- `CREDITS.md`
- `LICENSE.md`

Keep the five soundtrack files in [assets/soundtrack/](assets/soundtrack/).
The game uses the synthesized band only if all five files are missing.
To change the location of the game assets, set `BEVY_ASSET_ROOT` to the
directory that contains `assets`. Personal music and scores still use the
working directory.

### Quality gate

Use stable Rust with Clippy and rustfmt. Rustup reads the
[toolchain file](rust-toolchain.toml). The gate also uses Git, Python 3.12
or later, and Node.js 22 with npm. Install the development tools once.

```powershell
npm ci
cargo install --locked --root target/quality-tools rust-code-analysis-cli --version 0.0.25
```

Run the [automated checks](tools/quality-gate.py) from the repository root.

```powershell
python tools/quality-gate.py
```

The gate checks Rust formatting, Markdown, local links, and the Python tools.
It runs Clippy with warnings as errors, the Rust tests, and a release build.
Cargo uses the committed lockfile. Clippy also rejects excessive argument
counts and complex types when you run it separately.

The gate checks whitespace and measures changes against `HEAD`.
To include the commits after a different revision, use `--base REV`.
The [measurement tool](tools/measure-change.py) includes new Rust files.
It flags changed production functions with cyclomatic complexity of 10 or more.
It also reports each duplicate block that includes a changed line. The minimum size of a
block is five lines and 50 tokens.
For an optional coverage analysis, run `python tools/measure-change.py --lcov FILE`.
Use an existing LCOV file.

For changes to the game, use the
[verification guide](.github/skills/run-quality-gate/SKILL.md)
to select additional play, audio, or screenshot checks.
The adapted checks and tests from MixJam Techno use its
[MIT license](tools/MixJam-LICENSE.txt).

### Offline Verification Modes

`cargo test` and screenshot capture do not open an audio device.
Use `--silent` for all play tests except audio tests. This option disables
playback for the entire session.

```powershell
# Run a silent play test
.\target\release\doom-resort.exe --silent

# Export 12 seconds of finale music and effects to a WAV file
.\target\release\doom-resort.exe --export-audio-preview preview.wav

# Capture 5 PNG screenshots of the menu and all 4 zones
.\target\release\doom-resort.exe --capture-preview .\previews
```

If a required model or texture does not load, the capture command returns an error.
The load timeout is eight seconds.

### Regenerate Blender Assets

The [generator](tools/generate_assets.py) writes to `assets/models/` and
`assets/textures/` relative to the project root. It replaces existing files
with the same names. To compare outputs, run the script in a separate copy.

```powershell
& "C:\Program Files\Blender Foundation\Blender 5.3\blender.exe" --background --python tools/generate_assets.py
```

## Design notes

The [Postăvaru descent estimates](docs/postavaru.md) compare route lengths
and run times for four possible game modes.
