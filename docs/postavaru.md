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
