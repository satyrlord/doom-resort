# Doom Resort architecture

Use the [Rust library](../src/lib.rs) for the simulation and local records.
Use the [desktop executable](../src/main.rs) to combine the simulation with the game window,
input devices, interface, renderer and sound.

## Module owners

| Owner | Responsibility |
| --- | --- |
| [SimulationPlugin](../src/lib.rs) | Run transitions, resets, system order, time and random seeds |
| [Game state](../src/state.rs) | Commands, events, run statistics, map selection and score calculation |
| [Routes](../src/routes.rs) | Fixed profiles, streets, zone boundaries, ramps, terraces and speed curves |
| [Content](../src/content.rs) | [Map files](../assets/maps/), validation, embedded defaults and per-zone settings |
| [ScorePlugin](../src/scores.rs) | Top ten, tie order, recovery, and file access |
| [Physics](../src/snowball.rs) and [terrain](../src/terrain.rs) | Snowball controls, growth, slopes, ramps and terraces |
| [World generation](../src/world_gen.rs) | [Site placement](../src/world_gen/placement.rs), [properties](../src/world_gen/catalog.rs) and removal |
| [Property](../src/destructibles.rs) and [bystander](../src/bystanders.rs) systems | Impacts, reactions and rewards |
| [ControlsPlugin](../src/input.rs) | Keyboard, gamepad, menu navigation input and rumble |
| [InterfacePlugin](../src/ui/mod.rs) | Screen layout, focus, text, player choices and feedback |
| [DisplayPlugin](../src/display.rs) | Video settings, adapter selection, window mode and frame rate |
| [LoadingPlugin](../src/loading.rs) | Scenery and graphics checks before the first menu |
| [ResortViewPlugin](../src/view/mod.rs) | Models, lights, camera, terrain meshes, particles and trophies |
| [GameAudioPlugin](../src/audio/mod.rs) | Device, playlist, mixer, sound settings and preview export |
| [Preview capture](../src/preview.rs) | Asset checks, staged screenshots and output errors |

## How a frame works

The `GameSet` sequence orders the Bevy systems in `Update`.

1. **Input** maps physical controls to `DriveInput` and `MenuInput`.
   Hop and Avalanche fire once per press. Hold the controls for steering, brake, Ram and Scoop-Drift.
2. **Controls** reads the active screen and sends `RunCommand` or `AudioAction`.
   The loading screen and screenshot capture disable this set.
3. **Reset** advances the game clock and processes the run command.
   A new run resets the clock and sends `WorldReset`. Pause stops the clock.
4. **Simulate** moves the snowball, generates terrain features and resolves impacts.
   The simulation sends one `BystanderReactionEvent` per contact.
   The reaction system awards points once per person. Small guests receive
   double the rounded combo award. The [passenger system](../src/view/caught.rs)
   excludes them from both ride and landing reactions.
5. **Present** reads the results and updates the scene, interface, and rumble.
   The view adds render components to new entities with a `Model` identifier.

The plugin processes audio controls after Reset and before Present.
In `PostUpdate`, the audio plugin sends the current levels and sound cues to the mixer.
The simulation checks the finish line after all impacts.
Crossing the line takes priority over Pause in the same frame.
A town hall hit sets a flag. At the line, the flag starts a 3.5-second celebration.
The score clock stops at the line. A miss goes directly to Report.
The sports palace is a regular landmark on Extended.

The [avalanche](../src/snowball/avalanche.rs) uses the game clock and the distance along the route.
It stores the initial radius and suspends growth from rolling, impacts and guest reactions.
The property system checks the wave against each rotated footprint.
Direct hits, slams and the wave share one collision pass per target.
The passenger system skips guests that a wave sweeps away.
A slam outside the crest still uses the normal tier, including the Ram bonus.

After four seconds of play, the ball recovers the displaced snow over 500 m.
Bounces during recovery reduce the target radius by the actual impact loss.
Ordinary growth resumes during the next 500 m of recharge.
The finish line and Finish Run both return any remaining snow.
A reset clears the wave and restores the charge.
Bevy applies the next state at the next state transition.

On entry to Report, `ScoreSet` records the run and attempts the save.
The report reads the result after this set. With `ScorePlugin { path: None }`,
the records stay in memory.

## Video settings

The desktop reads [video settings](../src/display/settings.rs) before Bevy creates the renderer.
Preview capture uses the defaults and does not read or write the options file.
The [adapter selector](../src/display/adapter.rs) identifies cards by vendor, device and unit.
It checks for a compatible GPU before the game starts. Automatic selection and the
numbered list use the same device filter.

During startup, the game draws the menu scene behind an opaque
[loading screen](../src/ui/loading.rs). The poster and typefaces are part of the executable.
The loader checks the models, textures and their dependencies. It draws samples of
the avalanche, debris and civic hall materials outside the camera view. This step
prepares the shaders before the first impact. All rendering pipelines must be ready
and their count must stay constant for three frames. The loader then removes the samples
and the poster. Menu controls become active on the next frame. The loader runs once per launch.

The [Options panel](../src/ui/options/mod.rs) edits a copy of the shared graphics settings.
If an older file names an obsolete adapter, the game selects Automatic and keeps the
graphics settings. Only Apply writes the file.
The parent menu receives no input until Options closes.
Apply updates the window, camera and sun in Present.
With V-sync on, the game requests FIFO presentation and checks the current monitor once per second.
The renderer uses the lower of the monitor refresh rate and the frame cap.
With V-sync off, only the frame cap limits the renderer.
The [texture filter](../src/display/filtering.rs) builds mip levels for world textures
on upload. This also applies when anisotropic filtering is off. A change to anisotropy
replaces the samplers and refreshes the material bindings. The image data stays on the GPU.
The [options tests](../src/tests/options.rs) cover input, live changes and file errors.

### Rendering cost

The [resolution control](../src/display/scale.rs) renders a smaller world image when necessary.
A second camera displays that image behind the interface at the window resolution.
At native resolution the 3D camera draws directly to the window.
Automatic mode measures wall time during play. It targets 60 FPS or the lower
limit from the display and frame cap. It checks groups of 24 frames.
If at least eight exceed the time budget by more than 12%, it reduces the scene by one step.
It waits for six stable seconds before it tries a larger image.
The available steps are 100%, 75% and 50%. The saved profile stays on Automatic.

The [chase camera](../src/view/camera.rs) pulls back as the ball grows. It checks the
terrain between the camera and the ball after it smooths the camera movement.
The [lighting presets](../src/lighting.rs) blend over the final 180 m before a zone boundary.
The graphics card uses HDR, colour grading and bloom. In screenshot mode, the renderer
compiles the pipelines synchronously so the first frame includes the piste.

### Optional lighting

The [snow shader](../src/view/track.wgsl) receives the centre and radius of the ball
independently of the track samples. It uses the angle and distance from each
patch of snow to estimate how much sky the ball blocks.

The graphics card has three more effects. Each has a separate switch.

- [Ambient occlusion](../src/view/occlusion.rs) reads the 3D depth buffer after the main pass.
  The [shader](../src/view/occlusion.wgsl) reconstructs the surface normal from nearby depths.
  It darkens creases in the HDR image before bloom. It supports all three MSAA settings.
- [Reflections](../src/view/reflections.rs) use a cube map for each of the two panoramas.
  The map rotates with the horizon. Rough surfaces sample a softer, dimmer reflection.
  The game caches both maps and uses the sun intensity for changes between zones.
- The [lamp shader](../src/view/lamps.wgsl) samples the air in a small volume around each bulb.
  The [lamp system](../src/view/lamps.rs) fades the beam in as daylight decreases.
  A hit switches off the point light and the beam, even if the pole tumbles away.

### Tourist hosts

A [host](../src/hosts.rs) is a hotel, hostel, motel or pensiune with one to five stars.
A map site gives the type and the stars, for example `"kind": "motel", "stars": 2`.
The [name lists](../src/host_names.json) supply the names. The run seed selects the first
name of each type. The subsequent hosts on the route take the subsequent names. To add a name, edit
the list. A test measures each name against the panel and checks its glyphs.

One [model file](../assets/models/hosts.glb) contains the 20 buildings and four empty signs.
Each building has an empty `Sign` node. The [sign system](../src/view/host_signs.rs) puts the shared
panel at this node and adds one mesh for the name and the stars. All lettering shares one material.
[Blender](../tools/resort_assets/hosts.py) writes the glyph outlines to
[sign_glyphs.json](../src/view/sign_glyphs.json).

### Civic buildings and bus stops

Only the [Congress auditorium and municipal registry](../tools/resort_assets/halls.py)
have visible interiors. The [chase camera](../src/view/camera.rs) rises on a direct approach.
The roof and front fade over 10 m. The side walls, rear elevation and entrance steps stay visible.
The [score notices](../src/ui/popups.rs) move under the score until the room leaves the view.
If a ball bounces into a wall or under a raised floor, the camera hides the obstruction.
The [cabana](../tools/resort_assets/cabana.py) has one closed exterior. It keeps its Tier 3
collision box and releases two tourists on impact.

The [scene observer](../src/view/debris/halls.rs) keeps a separate set of meshes
and local positions for each landmark. A hit throws ten auditorium seats or six waiting
benches and two palms. They occupy slots in the existing 38-piece burst.
Both buildings keep their Tier 5 collision boxes. Furniture has no separate score.

The [street models](../tools/resort_assets/street.py) use vertex colours for the
panels, lettering and fittings. In the [map files](../assets/maps/), `newsstand`
and `phone_booth` are individual targets. Use `bus_queue` for up to nine onlookers
at 1.35 m intervals. The row follows the site's yaw like a fence line.
The [queue](../src/world_gen/spawn.rs) uses the district's visitor value and
leaves the random sequence for subsequent placements unchanged.
The camera also rises near newsstands, shelters and buses. It uses the highest
requested lift across the stop, so the view stays steady between impacts.

### Mountain scenery

The [terrain renderer](../src/view/terrain.rs) builds 60 m sections out to the panorama.
The [outer banks](../src/view/landscape.rs) keep the simulation surface through 52 m on
each side of the centre line. Beyond that point, the renderer adds snowdrifts and
limestone ledges. The [ridges](../src/view/landscape/ridges.rs) stay fixed as the
panorama follows the camera. The renderer retains the last stretch of valley for the finish orbit.

The ball stays inside the 40 m boundaries on either side of the centre line.
The simulation checks the radius after movement and growth. Contact with the
boundary cancels outward motion. The downhill speed and radius stay the same.

Each bank batches the [outer forest](../src/view/landscape/forest.rs) into one mesh per section.
[Blender](../tools/resort_assets/treeline.py) renders four spruces with and without snow.
The [tree shader](../src/view/treeline.wgsl) turns each sprite around its trunk to face the camera.
Each sprite uses four triangles, depth testing, sunlight and fog.
These trees have no collision shapes and do not cast shadows.

The [placement code](../src/world_gen/placement.rs) samples each tree before it checks the boundary.
This keeps the random sequence for later placements intact. A tree on the piste pays a flat 10 points.
It adds damage to the report and does not start or extend a combo. It gives no growth or Ram stamina.
Each billboard design appears at most once per map, at a landing, entrance, junction or gazebo.
The lower post sits 20 cm below the snow. The placement code keeps random trees clear of
the 22 m approach in front of the sign.

The [spruces on the piste](../src/view/spruce.rs) keep their collision shapes at all distances.
The [Blender generator](../tools/resort_assets/spruce.py) uses one branch layout for
both meshes of each size. Small spruces change detail between 77 and 88 m from the camera.
Tall spruces change between 161 and 184 m. Both sizes fade into view from 335 m to 270 m.
During a bounce or after a pass, the camera checks the width of the branches.
If the branches block the view of the ball, the renderer temporarily hides the conifer.

### Snow and effects

The game draws [ambient snow](../src/particles.rs) below the HUD.
The [powder spray](../src/view/powder.rs) uses the depth of the 3D scene.
Each puff starts at ground contact and continues along its path when the ball turns or jumps.
The [avalanche crest](../src/view/avalanche.rs) follows the terrain at the current wave radius.

The [debris pool](../src/view/debris.rs) reuses meshes for broken wood, branches, masonry,
glass, body panels, tyres, furniture and folded newspapers.
Each type of fragment has its own drag and rebound.
Vertex colours match the paint on the struck vehicle. The fragments share three materials
to limit sampler use on DirectX 12.

The [guest builder](../tools/resort_assets/people.py) stores fabric colours on the vertices.
Each guest has one cloth material. The yellow trim, goggles and metal parts keep separate materials.
The eleven models use 46 material slots in total.

The [texture generator](../tools/resort_assets/textures.py) makes separate colour and
normal maps for the ball and the groomed piste. The graphics card uses mesh tangents
to orient these normal maps. Terrain chunks share the same tangent at each common vertex.
The [snow track](../src/view/track.rs) records ground contact every half metre.
The [surface shader](../src/view/track.wgsl) uses this history to tilt the normals along each ridge.
The graphics card also reduces the roughness of the packed centre.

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

The [simulation tests](../src/tests/simulation.rs) cover all four maps.
The seed affects the cars, visitors, trees and impact effects.
The [terrain](../src/terrain.rs) gets its shape from the selected route.
The camera, snowball and skiers follow the same centre line.
The [integration tests](../src/tests/runs.rs) compare a complete run with and without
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
