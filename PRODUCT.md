# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

The owner and their friends play this game on their own PCs. It is a personal project.
No wider audience is planned.

A player starts a short run to relax, flatten the resort, and laugh at the result.

## Product Purpose

Doom Resort is a downhill demolition game. The player rolls a snowball through a 1980s
Eastern Bloc ski resort. The snowball grows and can crush larger objects.

A run succeeds if the player enjoys it, reads the damage report, and wants to roll again.
The final score is a record of the run, not a condition for success.

## Positioning

The player is the avalanche, and the resort sends the bill. Each run ends with an official
state form that lists the damage in lei.

`adirberkowitz.com/avalanche` is the inspiration for the game. The Romanian resort, the
damage report, and the Balkan folk music set this game apart.

## Operating Context

- The game is a native desktop executable, not a web page. The product schema has no desktop
  value, so `web` in the Platform section is only a placeholder. Browser tools, HTML
  detectors, and live mode do not apply.
- The game is free. People download it or build it from source.
- Design work covers only the screens in the game: the main menu, High Scores, Options, the
  heads-up display, Pause, and the damage report. No website or store page is planned.
- Players use a keyboard, an Xbox controller, or a mouse for the menus.
- The default window is 1280×720 with a graphics card and 960×540 with software rendering.
  Players can also use borderless fullscreen.

## Capabilities and Constraints

- **Resort Tour** takes about five minutes and ends at the palace or at 5,400 m.
  **Endless Carnival** repeats the four zones until the player selects
  **Finish Run**.
- The game stores the top ten scores locally. It has no accounts and no online features.
- Rust and Bevy 0.15 draw all interface elements. There is no HTML or CSS.
  See the [architecture guide](docs/architecture.md).
- The interface embeds subsets of Archivo and Bevan with Romanian letters.
- The interface must stay readable over bright snow and fast motion.
- The interface must also work with the software renderer, which uses the CPU.
- Use the terms of the game: Crush Tier, Ram, Scoop-Drift, Hop, Ground-Slam, combo, guests,
  and lei.
- The [game license](LICENSE.md) is CC BY-NC-SA 4.0. Four soundtrack files also have
  non-commercial licenses.

## Brand Commitments

These three items are fixed. A redesign must keep them:

- **The bureaucratic damage report.** Each run ends with a state committee form, an itemized
  list of damage in lei, and a stamp.
- **The Balkan folk soundtrack.** Use the current recordings or music in the same tradition.
  Keep the custom playlist.
- **The look of Romanian socialist-era print.** The owner chose it from period posters, labels,
  signs, and forms for the menus, the heads-up display, the report, and the resort signs. The
  [design system](DESIGN.md) describes it.

Use English for each control, statistic, and instruction. Use Romanian only for names,
titles, stamps, and jokes. A player must not need Romanian to play.

The name, the Piscu Roșu ’84 setting, and the comic, gore-free reactions are the current
design. The [repository instructions](AGENTS.md) protect the setting and the reactions until
the owner changes the design. The owner did not mark these items as permanent.

## Evidence on Hand

- [Blender models](assets/models/) of vehicles, buildings, props, guests, and trophies
- [Textures and sign lettering](assets/textures/)
- [Soundtrack recordings](assets/soundtrack/) with [credits and licenses](CREDITS.md)
- Screenshots of the menu and the four zones, made with `--capture-preview`. The repository
  has no stored screenshots. The preview does not show Pause, Options, or the report.

There are no reviews, player counts, awards, or press quotes. Do not invent them.

## Product Principles

1. Get the player into a run quickly. Each screen before or after a run must earn its time.
2. Make the damage report the reward. Give it the best joke and the clearest numbers.
3. Put the joke in the flavor text, not in the controls. Instructions stay literal.
4. Keep the slope visible. The heads-up display must not hide the next obstacle.
5. Keep the pressure low. Feedback invites another run and does not punish the player.

## Accessibility & Inclusion

- Every screen must work fully with a keyboard and with a gamepad. The focus must always be
  visible.
- Players must be able to identify each status without color. This rule includes the combo,
  Ram, Crush Tier, and focus.
- Text must be readable in the 960×540 window and from a couch. The smallest
  text is 16 px, which a 960×540 window reduces to 12 px. Nobody has tested it from a
  couch.

A reduced motion option is not a commitment. The game has no setting for camera shake.
