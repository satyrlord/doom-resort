# Doom Resort: Piscu Roșu ’84

Roll a snowball through a 1980s Eastern Bloc ski resort. Crush fences, cars
and hotels as the snowball grows. Keep the combo alive to increase your score.
Guests tumble away unharmed. Sometimes a larger guest rolls along with you.
Some yell. Others go “Weeeee!” Land on one to see boots stick out.
Small guests always tumble clear.
There are no enemies or death traps.

Doom Resort is a native 3D game built with Rust and Bevy.
The game requires a graphics card. V-sync is on by default.
The [architecture guide](docs/architecture.md) describes the simulation library,
the desktop plugins, and the tests for each.
`adirberkowitz.com/avalanche` is the inspiration for this game.

## Features

Choose a descent from Blănaru into the fictional town of Piscu Roșu.
The times are estimates. Brake for a tight turn or use Ram to get there sooner.

| Map | Distance | Time | Route |
| --- | ---: | ---: | --- |
| Direct | 2.5 km | 2:00 | Summit, town |
| Standard | 4 km | 3:30 | Summit, village, town |
| Scenic | 6 km | 5:30 | Summit, village, boulevard, town |
| Extended | 8 km | 8:00 | Summit, village, boulevard, congress square, town |

Each zone picks up speed. On Extended, you can flatten the sports palace
and keep rolling into town. Smash houses, garages, orchards and parked Dacias.
Crush **Primăria** (town hall) for a bonus and a celebration at the finish line.
If you miss, you still finish at the same distance.

Aim for fences, benches, streetlamps and bus shelters to keep the combo alive.
A tree pays a flat 10 points and adds 2,000 or 4,000 lei to the damage report.
It gives you no growth, Ram stamina or combo time.
Trees beyond the edges of the 80 m piste are scenery. The ball slides along each edge
and keeps its speed and size.

Watch for skiers, sledders and bobsledders on the piste. Walkers and onlookers
gather beside the road. Traffic cops wave their paddles. Smash a cabana,
chalet, hotel, hostel, motel or pensiune to reveal the indoor tourists.

Aim for **Primăria** on any map to see the municipal offices under the clock tower.
On Extended, the **Congress** building opens to show a theatre and a speaker’s platform.
At Tier 5, you can send the seats and benches flying. Each building counts as one hit.

On Bulevardul Crăpați,
take the left side past the parked cars to hit the **ZIARE** kiosk, public
phone, bus shelter and ski bus in succession.

**Yellow hats and stripes mean double points.** Small skiers, walkers,
onlookers and indoor tourists move faster and are harder to hit.
They count once towards the combo. The damage in lei stays the same.

- **Roll Again** restarts the same map. **Next Map** starts the next map in the list.
  Direct follows Extended. Select **Main Menu** to choose any map.
- To end a run early and record the score, select **Finish Run** in Pause.
- The [map files](assets/maps/) specify the scenery and crowds on each route.
- The Underscore Orkestra and John Bartmann provide the Balkan folk
  soundtrack. The town, menu and report share one theme.
  See the [credits and licenses](CREDITS.md).

## Controls

| Action | Xbox Controller | Keyboard |
| --- | --- | --- |
| Steer | Left Stick / D-Pad | `A` / `D` or Left / Right |
| Brake & Tight Carve | `LT` (analog) | `S` / Down |
| Ram (`+1` Crush Tier) | `RT` (analog) | `W` / Up |
| Hop / Mid-Air Ground-Slam | `A` | `Space` |
| Wide Scoop-Drift | `B` | `Shift` |
| Avalanche | `X` | `E` |
| Pause Menu | `Start` | `Esc` |
| Switch Music Source | `Select` | `M` |
| Move menu focus | Left Stick / D-Pad | `W` / `A` / `S` / `D` or arrow keys |
| Confirm selection | `A` | `Enter` or `Space` |
| Close a list, Options, High Scores or Pause | `B` | `Esc` |

You can also click menu buttons with the mouse. Xbox controllers support
dual-motor rumble.

Press Hop once to jump. Press it again in the air to slam.
If Ram stamina is empty, release the trigger or key. Press it again after some stamina
returns.

A bounce off an oversized object costs up to 6% of your radius.
A bounce cannot reduce the radius below 0.95 m.

### Avalanche

Each run starts with one avalanche ready. Press `E` or Xbox `X` to release it.
Steer as usual. For four seconds, the wave crushes every tier in reach, including **Primăria**.
The snow follows the ground even when you jump. Guests tumble clear.

The wave takes 40% of the ball’s radius. The blue meter shows the time left.
Each hit counts once and pays the usual points. Small guests still pay double.

1. **Ball recovery** returns the snow gradually over the next 500 m.
   Ordinary growth stops during the wave and recovery.
   If you bounce during recovery, you keep the size penalty.
2. **Recharge** takes another 500 m. The ball grows normally again.
3. When the meter shows **READY**, press the button again for another avalanche.

### Video options

Select **Options** in the main menu or in Pause.
Use Up and Down to move between rows. Use Left and Right to change a value.
You can also click a row or press Confirm to open its list or change a switch.

**Video adapter** starts on **Automatic**. You can select a numbered graphics card.
The header shows the active card. The other rows show the settings for the selected card.

| Option | Choices | Default |
| --- | --- | --- |
| Display mode | Windowed, borderless fullscreen | Windowed, 1280×720 |
| 3D resolution | Up to 480p, 50%, 75%, 100%, Automatic | 100% |
| Antialiasing (MSAA) | Off, 2×, 4× | 4× |
| Anisotropic filtering | Off, 2×, 4×, 8×, 16× | 4× |
| Shadows | On, off | On |
| Ball contact shadow | On, off | On |
| Ambient occlusion | On, off | On |
| Reflections | On, off | On |
| Lamp light shafts | On, off | On |
| V-sync | On, off | On |
| Frame rate cap | 30, 60, 120 FPS, uncapped | 120 FPS |
| Show FPS | On, off | Off |

Select **Apply** to save changes to `doom_resort_options.json` in the working directory.
Changes for the active card apply immediately. Restart the game to change the adapter.
**Back** discards unsaved changes.
To reset the video settings, select **Restore Defaults**, then **Apply**.

The game skips unavailable choices.
With anisotropic filtering off, the game still uses smaller texture levels
for distant scenery to reduce shimmer.
If the saved adapter is missing, the game selects one automatically.
**3D resolution** changes the size of the rendered scene. Text and menus use the window resolution.
**Up to 480p** limits the scene height to 480 pixels and keeps the aspect ratio.
**Automatic** starts at 100%. If play stays slow, the game steps down to 75% and then 50%.
When the frame rate stabilizes, it tries a higher resolution again.
With **Automatic** selected, **Show FPS** also shows the current 3D resolution.
V-sync can limit the frame rate to the display refresh rate even when the cap is off.
To start with the defaults, close the game. Rename `doom_resort_options.json`.

The **ball contact shadow** fades as you jump. It works even with **Shadows** off.
**Ambient occlusion** adds shade under cars, eaves and furniture.
**Reflections** show the surrounding mountains and sky on polished surfaces.
**Lamp light shafts** reveal the mist around streetlamps as the evening light fades.

### Music and sound

Put personal `.mp3`, `.ogg`, `.wav`, or `.flac` files in
[`assets/music/`](assets/music/README.txt) under the working directory.
To change the playlist, use **Switch Music Source** in Pause or the shortcut above.
Sound effects stay active when you switch.
If the font cannot display a file name, the game shows the track number.
The game uses the original file name for playback.

In Pause, select **Music** or **Sound** to turn that channel on or off.
**Music** controls the soundtrack, the fanfares, and the custom playlist.
**Sound** controls the effects, the snow roll sound, and the menu clicks.
Use **–** and **+** to adjust the volume. If you turn a channel off, it keeps its
volume.
Audio settings apply until you close the game.

### High scores

The game saves the top ten scores in `doom_resort_scores.json` in the working
directory. All four maps share one list. Longer runs offer more chances to score.
Older scores keep their Resort Tour and Endless Carnival labels.
If the file contains invalid data, the game keeps a backup before the next save.
The first backup is `doom_resort_scores.json.unreadable-1`.
Each subsequent backup uses the next free number.

The game uses `doom_resort_scores.json.lock` to coordinate saves from separate windows.
This file can remain after you close the game.
If a save fails, the report shows a warning. The next report retries the save.

## Build and Run

Run these commands from the repository root.

```powershell
cargo test
cargo build --release
.\target\release\doom-resort.exe
```

The loading screen shows progress as the game loads the scenery and prepares
the graphics. The main menu opens automatically when the slope is ready.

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

### Windows installer

Download the Windows x64 installer from
[GitHub Releases](https://github.com/satyrlord/doom-resort/releases).
Run the installer. Open **Doom Resort** from the Start menu.
The default folder is `%LOCALAPPDATA%\Programs\Doom Resort`.
Uninstall keeps your scores, video options and personal music.

To package a local release, install [Inno Setup 6](https://jrsoftware.org/isdl.php)
and Python 3.12 or later.
Run these commands from the repository root.

```powershell
cargo build --release --locked
python tools/build-installer.py
```

The installer in `target/installer/` includes the release executable and the game files that Git tracks.
Only `README.txt` comes from `assets/music/`.

The [Quality gate workflow](.github/workflows/ci.yml) tests installation and removal on Windows.
Pushes to `main` and manual runs provide the installer as an
[Actions artifact](https://github.com/satyrlord/doom-resort/actions).
Each push to `main` also publishes the installer to GitHub Releases after both jobs pass.
GitHub creates the tag on the commit that passed the checks.
For example, Cargo version `1.1.0` gives game version `1.01` and the first tag `v1.01`.
Later pushes with the same version use the workflow run number, as in `v1.01-build.42`.
Manual runs and pull requests do not publish releases.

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
It tests the simulation without desktop features and then tests the complete game.
It runs Clippy with warnings as errors and builds the release executable.
Cargo uses the committed lockfile. Clippy also rejects excessive argument
counts and complex types when you run it separately.

For shorter builds, the [CI workflow](.github/workflows/ci.yml) uses `--ci`.
This option compiles dependencies without optimization and omits the release build.
A separate CI job builds the release executable with 16 codegen units.
Do not use `--ci` for a full local check.

The gate checks whitespace and measures changes against `HEAD`.
To include the commits after a different revision, use `--base REV`.
The [measurement tool](tools/measure-change.py) includes new Rust files.
It flags changed production functions with cyclomatic complexity of 10 or more.
It also reports each duplicate block that includes a changed line. The minimum size of a
block is five lines and 50 tokens.
To check all production Rust files, run `python tools/measure-change.py --all`.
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

# Export the 12-second transition from Congress Square into town
.\target\release\doom-resort.exe --export-audio-preview preview.wav

# Capture 17 PNG screenshots of the menu and all four maps
.\target\release\doom-resort.exe --capture-preview .\previews
```

If a required model or texture does not load, the capture command returns an error.
The load timeout is eight seconds.

### Regenerate Blender Assets

The [generator](tools/generate_assets.py) writes to `assets/models/`,
`assets/textures/`, and `src/view/sign_glyphs.json` relative to the project root.
It replaces existing files with the same names. For a comparison, use a separate copy
of the script and the [asset builders](tools/resort_assets/). Keep the same folder structure.

```powershell
& "C:\Program Files\Blender Foundation\Blender 5.3\blender.exe" --background --python-exit-code 1 --python tools/generate_assets.py
```

The generator puts the images from [build_signs.py](tools/build_signs.py) on the models. To change a
sign, install Pillow. Then run this command before the generator:

```powershell
python tools/build_signs.py
```

The repository contains the fonts for the interface and the signs. To build them again, install
fontTools. Download the [Archivo](https://github.com/Omnibus-Type/Archivo) and
[Bevan](https://github.com/googlefonts/BevanFont) sources. Then run this command:

```powershell
python -I tools/build_fonts.py "Archivo[wdth,wght].ttf" Bevan-Regular.ttf
```
