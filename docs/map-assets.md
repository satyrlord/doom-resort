# Scenery for the Postăvaru maps

The [credits](../CREDITS.md#imported-scenery) identify the source artists, licences and changes.
The [scene loader](../src/view/models.rs) uses the converted GLB files in the release.
No download is necessary to play.

## Selection

Compare the same type of asset at the same camera distance.
Accept fewer triangles for comparable visual quality. Accept more triangles only for
a substantial visible improvement. Check the result in play at the normal camera height.

The counts below refer to one instance in the packaged GLB, before any software renderer
substitution. The [asset tests](../tools/tests/test_assets.py) count the indexed triangles.
The visual assessments use side-by-side Blender renders and the release preview.

| Asset | Triangles | Comparison and reason |
| --- | ---: | --- |
| [Outcrop](../assets/models/outcrop.glb) | 4,240 | A crag with snow on its ledges gives Direct a rocky skyline. It costs less than one tall spruce (4,848) on the same bank. |
| [Snow fir](../assets/models/snow_fir.glb) | 646 | A slimmer, snow-covered silhouette for the Sulinar woods. The tall spruce uses 4,848. |
| [Pine](../assets/models/pine.glb) | 2,173 | Visible boughs and open needles in the meadow. The tall spruce uses 4,848. |
| [Chalet](../assets/models/chalet.glb) | 1,995 | The timber lodge uses 748. The chalet adds exposed trusses, a deep balcony, masonry and a tiled roof on Scenic. |
| [Spa hotel](../assets/models/spa_hotel.glb) | 712 | The hotel slab uses 3,974. The ambientCG façade adds office interiors and shutters without a mesh per window. |
| [Bus shelter](../assets/models/shelter.glb) | 920 | A bench uses 168. The steel roof, supports, side panel and sheltered seat identify bus stops on Extended. |
| [Iron lamp](../assets/models/iron_lamp.glb) | 289 | The boulevard lamp uses 296. A warm lantern and a cast base distinguish the old town. |

The two panoramas share a 384-triangle horizon mesh. Each route uses a different view.
The photos provide alpine scenery for the fictional resort. They do not depict the actual route.
Triangle counts describe geometry only. Materials, transparency, shadows and the number of
visible objects also affect frame time.

## Rebuild the imports

The [original models](../tools/generate_assets.py) and the [imports](../tools/import_scenery.py)
have separate builders. Use an isolated copy of the checkout for each comparison.

1. Prepare a source directory outside the checkout.
2. Get the following GLB files from the Sketchfab sources in the credits.
   The table gives the matching paths in the [Objaverse archive][archive].
3. Use the local file names in the table.

| Local name | Archive path |
| --- | --- |
| `chalet.glb` | `glbs/000-124/2ac40506a2d74e60be6e9df6657a6367.glb` |
| `pine.glb` | `glbs/000-106/e52769d653cd4e52a4acff3041961e65.glb` |
| `fir.glb` | `glbs/000-108/ee334c4de129449fb34706d7b7665e0c.glb` |
| `shelter.glb` | `glbs/000-104/ffcf2f95eb1f4005a6e7555c2b6739c3.glb` |

[archive]: https://huggingface.co/datasets/allenai/objaverse/tree/main/glbs

### Prepare the Poly Haven and ambientCG files

1. Download the Poly Haven 1K glTF packages for [Mountainside][rock] and [Street Lamp 01][lamp].
   Keep the BIN file and the `textures` directory beside each glTF file.
   Use the paths `mountainside/mountainside.gltf` and `street_lamp_01/street_lamp_01.gltf`.
2. Add the tone-mapped JPEGs `lago_disola.jpg` and `alps_field.jpg` to the source directory.
3. Extract the Color, NormalGL and Emission JPEGs from [Facade021A_1K-JPG.zip][facade].
   Keep their original names in the source directory.
4. Run the following commands in the isolated checkout. Replace `SOURCE_DIR` with the source path.

```powershell
& "C:\Program Files\Blender Foundation\Blender 5.3\blender.exe" --background --python-exit-code 1 --python tools/import_scenery.py -- SOURCE_DIR
python -m unittest discover -s tools/tests -p test_assets.py
```

[rock]: https://polyhaven.com/a/mountainside
[lamp]: https://polyhaven.com/a/street_lamp_01
[facade]: https://ambientcg.com/a/Facade021A
