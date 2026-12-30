# Doom Resort credits

## Soundtrack

The Underscore Orkestra performs the menu theme and the first three level
tracks.
John Bartmann composed and recorded the Congress Square track.
The title links open the source recordings on Free Music Archive.

| Scene | File | Recording | Artist | License on the download page |
| --- | --- | --- | --- | --- |
| Menu, town and report | [main-menu.mp3](assets/soundtrack/main-menu.mp3) | [Hora Din Clejani / Cigansko Horo](https://freemusicarchive.org/music/The_Underscore_Orkestra/A_Little_Bit_of_Magic_in_Every_Batch/13_Hora_Din_Clejani_Cigansko/) | The Underscore Orkestra | [CC BY-NC-SA 3.0 US][cc3] |
| Summit | [level-1.mp3](assets/soundtrack/level-1.mp3) | [Black Sea 7](https://freemusicarchive.org/music/The_Underscore_Orkestra/Tales_from_the_Road_1855/07_-_Black_Sea_7/) | The Underscore Orkestra | [CC BY-NC-SA 4.0][cc4] |
| Village | [level-2.mp3](assets/soundtrack/level-2.mp3) | [Beranche (Beranche Hot Springs)](https://freemusicarchive.org/music/The_Underscore_Orkestra/Tales_from_the_Road_1855/04_-_Beranche/) | The Underscore Orkestra | [CC BY-NC-SA 4.0][cc4] |
| Boulevard | [level-3.mp3](assets/soundtrack/level-3.mp3) | [Cocek](https://freemusicarchive.org/music/The_Underscore_Orkestra/No_Money_No_Honey_All_We_Got_Is_Us/Cocek/) | The Underscore Orkestra | [CC BY-NC-SA 3.0 US][cc3] |
| Congress Square | [level-4.mp3](assets/soundtrack/level-4.mp3) | [Balkan Gypsy Party](https://freemusicarchive.org/music/John_Bartmann/Public_Domain_Soundtrack_Music_Album_One/balkan-gypsy-party/) | John Bartmann | [CC0 1.0][cc0] |

The band also offers
[Hora Din Clejani / Cigansko Horo](https://theunderscoreorkestra.bandcamp.com/track/hora-din-clejani-cigansko-horo)
and [Cocek](https://theunderscoreorkestra.bandcamp.com/track/cocek) under
[CC BY-NC-SA 4.0][cc4].
The two archive files retain their original [CC BY-NC-SA 3.0 US][cc3] notices.
The game uses [CC BY-NC-SA 4.0][cc4] for its adaptations of these recordings
under
[section 4(b) of the 3.0 US license](https://creativecommons.org/licenses/by-nc-sa/3.0/us/legalcode.en).

Doom Resort renames the files by scene. The four Orkestra files retain their
original audio and metadata.
The Congress Square file has no cover image. It retains the original MP3 audio, title, and
artist.
During playback, the game changes the recordings in these ways:

- It adjusts the levels.
- It trims quiet openings and skips the first 1.6 seconds of percussion on Congress Square.
- It repeats each recording.
- It crossfades between scenes.

## Font, graphics and controller data

- **[Archivo](https://github.com/Omnibus-Type/Archivo)** by The Archivo Project
  Authors and **[Bevan](https://github.com/googlefonts/BevanFont)** by The Bevan
  Project Authors.
  The interface and the resort signs use modified subsets with the name
  DoomResort. [build_fonts.py](tools/build_fonts.py) makes the changes.
  The SIL Open Font License 1.1 applies to the [Archivo](licenses/Archivo-OFL.txt)
  and [Bevan](licenses/Bevan-OFL.txt) subsets.
- **[Tony McMapface](https://github.com/h3r2tic/tony-mc-mapface)** by Tomasz
  Stachowiak.
  The game uses this display transform for the resort camera. See the
  [MIT notice](licenses/Tony-Mc-Mapface-MIT.txt).
- **[AgX](https://github.com/sobotka/AgX)** by Troy Sobotka, from
  [MrLixm's AgXc](https://github.com/MrLixm/AgXc/tree/898198e0490b0551ed81412a0c22e0b72fffb7cd),
  and **[Filmic Blender](https://github.com/sobotka/filmic-blender)** by Troy
  Sobotka.
  Bevy includes these color lookup tables and Tony McMapface.
  [Bevy's conversion notes](https://github.com/bevyengine/bevy/blob/v0.15.3/crates/bevy_core_pipeline/src/tonemapping/luts/info.txt)
  describe the source of each table.
- **[SMAA](https://www.iryoku.com/smaa/)** by Jorge Jimenez, Jose I. Echevarria,
  Belen Masia, Fernando Navarro and Diego Gutierrez.
  Bevy includes the area and search textures for antialiasing. See the
  [SMAA notice](licenses/SMAA.txt).
- **[SDL GameControllerDB](https://github.com/gabomdq/SDL_GameControllerDB)** by
  Sam Lantinga and contributors.
  Gilrs selects the controller mappings for the target platform. See the
  [database license](licenses/SDL-GameControllerDB.txt).

## Imported scenery

The following Sketchfab models use the [Creative Commons Attribution 4.0 license][by4].
The links identify the creators and the original work. The
[Objaverse archive](https://huggingface.co/datasets/allenai/objaverse) supplied the GLB files.

| Original | Creator | Adaptation |
| --- | --- | --- |
| [Alpine Chalet][chalet] | [Gerhald](https://sketchfab.com/Gerhald) | Centred and scaled to 7.3 m high |
| [Pine tree][pine] | [Andriy Shekh](https://sketchfab.com/sheh5262) | Scaled to 12.2 m, smaller textures and matte green needles |
| [Fir Tree Set With Snow][fir] | [martin.s.stoller](https://sketchfab.com/martin.s.stoller) | Tree C, with adjusted materials and scale |
| [Soviet bus stop][shelter] | [Lordies](https://sketchfab.com/Lordies) | Repositioned origin and reduced texture size |

[by4]: https://creativecommons.org/licenses/by/4.0/
[chalet]: https://sketchfab.com/3d-models/alpine-chalet-2ac40506a2d74e60be6e9df6657a6367
[pine]: https://sketchfab.com/3d-models/pine-tree-e52769d653cd4e52a4acff3041961e65
[fir]: https://sketchfab.com/3d-models/fir-tree-set-with-snow-ee334c4de129449fb34706d7b7665e0c
[shelter]: https://sketchfab.com/3d-models/soviet-bus-stop-ffcf2f95eb1f4005a6e7555c2b6739c3

[Poly Haven](https://polyhaven.com/license) and [ambientCG](https://docs.ambientcg.com/license/)
provide these assets under [CC0 1.0][cc0].

- [Lago d’Isola](https://polyhaven.com/a/lago_disola) and
  [Alps Field](https://polyhaven.com/a/alps_field) by Andreas Mischok.
  The game uses reduced panoramas for the distant horizon and reflections.
- [Mountainside](https://polyhaven.com/a/mountainside), photographed by Dario Barresi and
  processed by Rico Cilliers. The game uses a simplified, mirrored rock face with snow.
- [Street Lamp 01](https://polyhaven.com/a/street_lamp_01) by Josh Dean.
  The game uses a simplified mesh and adds a warm glow.
- [Facade 021 A](https://ambientcg.com/a/Facade021A) by ambientCG.
  The spa hotel uses the colour, normal and emission maps.

The [import tool](tools/import_scenery.py) embeds PNG textures, sets model origins and
converts dimensions to metres. The source artists do not endorse the game.

## Game assets

[Bevy](https://github.com/bevyengine/bevy/tree/v0.15.3) supplies the game engine
and rendering pipeline.
See the [Bevy MIT license](licenses/Bevy-MIT.txt).
[wgpu](https://github.com/gfx-rs/wgpu) supplies the graphics backends.
See the [MIT notice](licenses/wgpu-MIT.txt).
The [Blender script](tools/generate_assets.py) calls the
[asset builders](tools/resort_assets/) to create models and textures.
[build_signs.py](tools/build_signs.py) draws the resort signs.

The guest voices use [CC0 1.0][cc0] recordings from Freesound. Doom Resort trims
the high-quality MP3s, adjusts levels and fades, and saves 44.1 kHz mono WAV files.

- The [four-second yell](assets/sfx/bystander-yell.wav) starts with a surprised
  call from [Falling screams goofy](https://freesound.org/people/kcassady/sounds/533765/)
  by kcassady. A slowed take of
  [human male scream 4](https://freesound.org/people/JohnsonBrandEditing/sounds/243380/)
  by JohnsonBrandEditing follows it.
- The [happy guest](assets/sfx/bystander-wee.wav) uses a slightly slower version of
  [Wee_01](https://freesound.org/people/Blankened/sounds/846146/) by Blankened.
- The [Wilhelm scream](assets/sfx/wilhelm-scream.wav) uses
  [qubodup’s edit](https://freesound.org/people/qubodup/sounds/813308/) of
  [Craig Smith’s recording from the USC archive](https://freesound.org/people/craigsmith/sounds/675810/).

The game filters each voice as the snowball turns. It generates the other effects
and fanfares in [Rust](src/audio/).
The [game license](LICENSE.md) covers the original assets. Third-party assets
retain their own licenses.

[cc0]: https://creativecommons.org/publicdomain/zero/1.0/
[cc3]: https://creativecommons.org/licenses/by-nc-sa/3.0/us/
[cc4]: https://creativecommons.org/licenses/by-nc-sa/4.0/
