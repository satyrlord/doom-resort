# Postăvaru descent times and possible game modes

Keep the descent from **Postăvaru to Poiana Brașov** as the model for Resort Tour.
Use the current five-minute run as the reference for pacing. A short run lets
players try another line or beat their score before the action feels repetitive.

A direct run from Postăvaru to Poiana Brașov could take about **2–3 minutes**.
A scenic run could take about **5–8 minutes**. These are estimates for a steerable
snowball that stays intact and keeps moving.

## Four possible game modes

These four variations on the Postăvaru descent are ideas for discussion.
The times illustrate the pace of each run.

| Route | Distance | Target time | Average speed | Player goal |
| --- | ---: | ---: | ---: | --- |
| Direct | 2.5 km | 2 min | 75 km/h | Find the fastest line to the resort. |
| Standard | 4 km | 3 min 30 s | 69 km/h | Keep a demolition combo through the village. |
| Scenic | 6 km | 5 min 30 s | 65 km/h | Take the bends past the mountain hut and reach the palace. |
| Extended | 8 km | 8 min | 60 km/h | Visit every landmark on a longer detour. |

The 4 km and 8 km routes are fictional. The direct and scenic routes use the
distance estimates below.

The current [Resort Tour](../README.md#features) already comes close to the scenic pace.
Covering the full [5,400 m](../src/config.rs) in five minutes requires an average
of 64.8 km/h. Hitting the palace can start the finale earlier.

One design question remains. Do the routes need separate modes, or can players
choose a route within Resort Tour and keep Endless Carnival as a separate mode?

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

## Comparison with Moldoveanu to Făgăraș

This route serves only as a scale comparison. A marathon mode is outside the game plan.
At the estimated Resort Tour pace of 64.8 km/h, the direct route would take about
**31 minutes**. The scenic route through Victoria would take about **46 minutes**.

| Average speed | Direct (33 km) | Scenic via Victoria (50 km) |
| --- | ---: | ---: |
| 40 km/h | 49 min 30 s | 1 h 15 min |
| 60 km/h | 33 min | 50 min |
| 64.8 km/h | 30 min 33 s | 46 min 18 s |
| 80 km/h | 24 min 45 s | 37 min 30 s |
| 100 km/h | 19 min 48 s | 30 min |

[Moldoveanu summit][peak] stands at 2,544 m. [Făgăraș][town] ranges from 424 to 441 m.
The calculation assumes 430 m at the finish, for a **2,114 m drop**.

- **Direct.** The summit and [Făgăraș Citadel][citadel] are about 32.94 km apart
  on the map. Including the drop gives a straight line of about 33 km through the terrain.
- **Scenic.** Allow about 1 km for the [ridge via Viștea Mare][ridge] to Portița Viștei.
  Add the [18 km trail to Victoria][valley] and about [31 km by road to Făgăraș][road].

For an [ideal roll from rest](#ideal-roll-from-rest), the direct route takes
6 min 23 s on a uniform 3.7° slope.
The scenic route takes 9 min 41 s on a uniform 2.4° slope.
Both give an ideal finish speed of about 620 km/h.

The real ridge includes an uphill section. The last 31 km account for most of the
scenic distance but only about 210 m of net descent from [Victoria at 640 m][victoria].
A real snowball could stop well before town.

[peak]: https://peakbagger.com/peak.aspx?pid=10317
[town]: https://www.primaria-fagaras.ro/mb/pdf/hcl10_3001.pdf#page=3
[citadel]: https://mapcarta.com/W74301876
[ridge]: https://muntii-nostri.ro/article/clasic-de-fagaras-varful-moldoveanu-prin-valea-rea/
[valley]: https://www.muntii-nostri.ro/trails/download-atlas/victoria-hartopu-ursilor-portita-vistei-2/
[road]: https://distantarutiera.ro/victoria/fagaras
[victoria]: https://primariavictoria.ro/images/uploads/documente/HCL-27-05-2021.pdf#page=76
