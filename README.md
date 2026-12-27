# Doom Resort: Piscu Rosu '84

A native Rust 3D winter demolition arcade game set in a 1980s Communist Eastern
Bloc ski resort, inspired by fixing the missing audio, missing Xbox controller
support, browser performance issues, frantic pacing, short run length, and
distracting traps of `adirberkowitz.com/avalanche`.

## Features

- **1980s Eastern Bloc Winter Resort**: 34 custom beveled, PBR-textured Blender
  5.3.1 `.glb` assets including Dacia 1310s (cream, blue, red), Lada Niva 4x4,
  Trabant 601, Ikarus-260 ski buses, snow-plow tractors, *Mici & Vin Fiert*
  kiosks, timber Carpathian cabanas, brutalist concrete *Hotel Carpați* wings,
  vintage gondolas, brass-band gazebos, hot-tub decks, lush snow-laden Norway
  spruces, colorful skiers & tourists with fur *căciulă* hats, and the **Palatul
  Sporturilor de Iarnă '84** Grand Finale Palace.
- **Pure Destruction Buffet**: Zero enemies, zero tunnel/cave traps, zero
  yeti/monsters, zero powerup icons, and zero gore (bystander reactions are
  isolated behind `BystanderReactionEvent` using whimsical zero-gore cartoon
  tumbling).
- **Balkan folk soundtrack** by The Underscore Orkestra and John Bartmann. The
  menu and report share one theme. Each zone has its own track. Endless Carnival
  repeats the four tracks each lap. See the [credits and licenses](CREDITS.md).
- **Custom Music Support**: Drop `.mp3`, `.ogg`, `.wav`, or `.flac` files into
  `assets/music/` and press `M` (or Select on an Xbox controller, or use the
  Pause menu) to switch playlists while keeping all procedural SFX active.
- **Full Xbox Controller + Rumble Support**: Native `gilrs` gamepad handling
  with dual-motor haptic feedback and full menu/pause/report navigation, plus
  keyboard/mouse support.
- **Relaxed Pacing & Long Tour**: ~5-minute **Resort Tour** (`5,400 m` across 4
  distinct atmospheric lighting zones) plus **Endless Carnival** mode, with an
  elevated 3/4 downhill chase camera and zero instant-death traps.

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

In Pause, select **Music** or **Sound** to turn that channel on or off.
Music controls the soundtrack, fanfares and custom playlist. Sound controls
effects, rolling snow, and menu clicks.
Use **−** and **+** to adjust the volume. Each channel keeps its level when you
turn it off.
Your settings apply until you close the game.

When Ram stamina runs out, release the trigger or key. Press it again after some
stamina returns.

Resort Tour ends after the palace finale or at 5,400 m if you miss the palace.
Endless Carnival continues past the finish line.

## Build and Run

Run these commands from the repository root.

```powershell
cargo test
cargo build --release
.\target\release\doom-resort.exe
```

For a standalone build, copy `assets/`, `licenses/`,
`CREDITS.md` and `LICENSE.md` next to the executable.
Keep the five soundtrack files in [assets/soundtrack/](assets/soundtrack/).
The game uses the synthesized band only if all five files are missing.
Set `BEVY_ASSET_ROOT` to the directory that contains `assets` to override the
default location.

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
Use `--base REV` to include commits since another revision.
The [measurement tool](tools/measure-change.py) includes new Rust files.
It flags changed production functions with cyclomatic complexity of 10 or more.
It reports duplicate blocks that touch changed lines when they contain at
least five lines and 50 tokens.
For optional coverage analysis, pass an existing LCOV file to
`python tools/measure-change.py --lcov FILE`.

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

# Capture 5 live 3D PNG screenshots across the menu and all 4 zones
.\target\release\doom-resort.exe --capture-preview .\previews
```

The capture command returns an error if a required model or texture fails to
load.
The load timeout is eight seconds.

### Regenerate Blender Assets

```powershell
& "C:\Program Files\Blender Foundation\Blender 5.3\blender.exe" --background --python tools/generate_assets.py
```

Local high scores are stored in `doom_resort_scores.json` in the working
directory.
If the game cannot read that file, it renames it to
`doom_resort_scores.json.unreadable-1` (or the next free number) before it saves
new scores.
