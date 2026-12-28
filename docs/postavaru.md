# Postăvaru maps and descent times

The four maps follow fictional routes from Postăvaru to Poiana Brașov.
Each has a fixed course and a separate file for the scenery.
The [trails around Ruia][ruia] inspired the forest bends and mountain huts.
A [1984 account of the resort][resort] describes the cable lifts, sports hall and hotels.

[ruia]: https://muntii-nostri.ro/trail/traseul-cr-poiana-brasov-partia-sulinar-poiana-r-2/
[resort]: https://www.bibliotecadeva.ro/periodice/scanteia/1984/01/scanteia_1984_01_12872.pdf#page=2

## Choose a map

| Map file | Distance | Target | Mean speed | Zones and start distances in metres |
| --- | ---: | ---: | ---: | --- |
| [Direct](../assets/maps/direct.json) | 2.5 km | 2:00 | 75 km/h | Subteleferic 0, upper town 1,460 |
| [Standard](../assets/maps/standard.json) | 4 km | 3:30 | 69 km/h | Sulinar 0, village 1,540, apple valley 2,780 |
| [Scenic](../assets/maps/scenic.json) | 6 km | 5:30 | 65 km/h | Drumul Roșu 0, lodge 1,780, spa boulevard 3,220, springs district 4,620 |
| [Extended](../assets/maps/extended.json) | 8 km | 8:00 | 60 km/h | Summit 0, Ruia 1,900, hotel boulevard 3,420, congress square 4,940, old town 6,440 |

Distance measures progress down the course. Steering across the piste adds no metres to the counter.
The [speed curve](../src/routes.rs) increases within each zone and at each boundary.
The target assumes neutral controls. Bounces, braking and Ram change the time.
There is no countdown or minimum score. Difficulty comes from speed.

Each zone contains short scenes such as ski lessons, lift crossings, hotel entrances and bus stops.
The town is always last. It uses the menu theme, which continues into the report.
The soundtrack crossfades for 1.8 seconds between zones. A personal playlist continues unchanged.

The sports palace on Extended awards points without ending the run.
Town hall requires tier 5, or tier 4 with Ram. It awards 15,000 base points before the combo
multiplier and adds 30,000,000 lei of damage. The celebration starts at the finish line.
A miss still gives a [damage report and score](../README.md#high-scores).

## Edit a map

1. Close the game. Make a copy of the map file.
2. Edit the UTF-8 JSON file under [assets/maps](../assets/maps/).
3. Keep the districts in the order shown above. Leave one town hall in the last zone.
4. Save the file and start the game. Select the map to check your changes.

A map contains one array of zones. The executable loads each file independently at startup.
If a file is missing or invalid, the game logs the reason and uses its embedded copy.
If neither copy is valid, correct the file before startup.
Keep original files available when rebuilding the executable. The build embeds the map files.

| Field | Values and effect |
| --- | --- |
| `district` | Fixed role and music. Use `summit`, `village`, `boulevard`, `congress` or `town` as specified by the route. |
| `name` | The HUD shows up to 26 characters. Use the embedded Latin alphabet. |
| `hour` | Local time from 0 to less than 24. Use 17.5 for 17:30. Light blends over the last 180 m. |
| `biome` | `ridge`, `forest`, `fir_wood`, `meadow`, `park` or `streets`. This sets the mix and position of trees. |
| `season` | `winter`, `spring`, `summer` or `autumn`. This changes ground cover, light and snowfall. The piste keeps its snow. |
| `trees_per_100m` | An integer from 0 to 40 for trees along the edge. |
| `sites` | Up to 512 placements per zone. Use an empty array for an open stretch outside town. |

For example, these placements put a cottage beside a garage and a group of residents.

```json
[
  {"at": 1620, "x": -14, "kind": "cottage", "yaw": 22},
  {"at": 1620, "x": -4, "kind": "garage", "yaw": 10},
  {"at": 1636, "x": 8, "kind": "guests", "count": 6}
]
```

- `at` is the distance from the summit in whole metres. Keep the group inside the zone.
- `x` is the signed offset from the centre in metres, from −34 to 34. Positive values go right.
- `yaw` is optional. It turns a prop or row from −180 to 180 degrees. Zero faces uphill.
  Give arches zero yaw. A lift spans the piste at zero offset and zero yaw.
- `count` defaults to 1. Use up to 24 for `guests`, `skiers` or `school`.
  Use up to 9 for `parking` and `fence_line`, or 12 for `orchard`.
  Keep rows within 40 m of the centre.
- For a single `kind`, use the names in the supplied files.
  Examples include `villa`, `garage`, `garden`, `dacia_blue`, `iron_lamp`, `lift` and `town_hall`.
  Leave at least 20 m between town hall and either edge of its zone.

Check sight lines and clearance in play after an edit.
The game does not check for overlap between sites.
The [route profiles](../src/routes.rs) fix the gradient, bends, terraces, crossings and ramps.
Changing the map files or restarting the run leaves those features in place.

## Route estimates

The [summit](https://alpinet.org/bin/poteci/puncte.php?id=1393&lng=en) is at 1,799 m.
The [ski area operator](https://www.discoverpoiana.ro/ro/partii) lists the finish
of both Subteleferic and Drumul Roșu at 1,050 m. That gives a **749 m drop**.

- **Direct.** The straight line from the summit to the
  [lower Kanzel station](https://mapcarta.com/W238474610) measures about 2.5 km,
  including the drop. This estimate ignores terrain and obstacles.
  Subteleferic covers 2,200 m and starts below the summit at 1,700 m.
- **Scenic.** The [Drumul Roșu trail via Cabana Postăvaru][trail] covers about
  6 km between the resort and the summit. The ski run alone covers 4,752 m
  and starts at 1,765 m. Longer detours are possible.

[trail]: https://undemergem.ro/drumul-rosu-poiana-brasov-cabana-julius-romer-postavaru-vf-postavaru

## Travel time at different speeds

Divide the route length in kilometres by the average speed in km/h.
Multiply by 3,600 to get seconds.

| Average speed | Direct (2.5 km) | Scenic (6 km) |
| --- | ---: | ---: |
| 40 km/h | 3 min 45 s | 9 min |
| 60 km/h | 2 min 30 s | 6 min |
| 80 km/h | 1 min 53 s | 4 min 30 s |
| 100 km/h | 1 min 30 s | 3 min 36 s |

## Ideal roll from rest

For comparison, assume a [uniform solid sphere][sphere] rolls without slip on a
constant slope. The model ignores air resistance, changes in snowball size,
snow deformation and collisions. A real snowball could stop or break apart.

For length `L` and drop `h` in metres, the slope angle is `asin(h / L)`.
With gravity `g = 9.81 m/s²`, the time in seconds is `L × sqrt(14 / (5 × g × h))`.

| Route | Slope angle | Time from rest |
| --- | ---: | ---: |
| Direct | 17.4° | 49 s |
| Scenic | 7.2° | 1 min 57 s |

Both routes have the same drop, so both give the same ideal finish speed
of about 369 km/h. The game targets above use much lower average speeds.

[sphere]: https://mochizuki-tus.github.io/UnivPhys_Textbook_EN/ch10_rigid_body.html
