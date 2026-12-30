---
name: Doom Resort
description: Socialist-era print for a ski resort that a snowball is about to flatten
colors:
  poster-red: "#bf1f26"
  poster-yellow: "#f5bf21"
  notice-blue: "#1f4f7d"
  paper: "#efe6cd"
  paper-shade: "#ccbfa1"
  printing-ink: "#1a1714"
  worn-ink: "#595447"
  scrim: "rgba(26, 23, 20, 0.6)"
typography:
  display:
    fontFamily: "DoomResort Slogan, Archivo, sans-serif"
    fontSize: "152px"
    fontWeight: 850
    lineHeight: 1.2
  score:
    fontFamily: "DoomResort Slogan, Archivo, sans-serif"
    fontSize: "56px"
    fontWeight: 850
    lineHeight: 1.2
  headline:
    fontFamily: "DoomResort Slogan, Archivo, sans-serif"
    fontSize: "48px"
    fontWeight: 850
    lineHeight: 1.2
  button:
    fontFamily: "DoomResort Slogan, Archivo, sans-serif"
    fontSize: "34px"
    fontWeight: 850
    lineHeight: 1.2
  title:
    fontFamily: "DoomResort Slogan, Archivo, sans-serif"
    fontSize: "26px"
    fontWeight: 850
    lineHeight: 1.2
  official:
    fontFamily: "DoomResort Slab, Bevan, serif"
    fontSize: "34px"
    fontWeight: 400
    lineHeight: 1.2
  body:
    fontFamily: "DoomResort Text, Archivo, sans-serif"
    fontSize: "18px"
    fontWeight: 600
    lineHeight: 1.2
  small:
    fontFamily: "DoomResort Text, Archivo, sans-serif"
    fontSize: "16px"
    fontWeight: 600
    lineHeight: 1.2
rounded:
  none: "0px"
  key: "3px"
  gamepad-button: "13px"
spacing:
  hairline: "4px"
  tight: "6px"
  gap: "12px"
  notice: "14px"
  screen: "20px"
  form: "24px"
components:
  menu-button:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.printing-ink}"
    typography: "{typography.button}"
    rounded: "{rounded.none}"
    padding: "0 16px"
    height: "58px"
  menu-button-focused:
    backgroundColor: "{colors.poster-red}"
    textColor: "{colors.paper}"
  row-button:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.printing-ink}"
    typography: "{typography.title}"
    rounded: "{rounded.none}"
    padding: "0 16px"
    height: "41px"
  row-button-focused:
    backgroundColor: "{colors.poster-red}"
    textColor: "{colors.paper}"
  title-block:
    backgroundColor: "{colors.poster-red}"
    textColor: "{colors.poster-yellow}"
    typography: "{typography.display}"
    padding: "22px 28px"
    width: "400px"
  zone-plate:
    backgroundColor: "{colors.notice-blue}"
    textColor: "{colors.paper}"
    typography: "{typography.title}"
    padding: "4px 14px"
  popup:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.printing-ink}"
    typography: "{typography.body}"
    padding: "4px 14px"
  popup-special:
    backgroundColor: "{colors.poster-yellow}"
    textColor: "{colors.printing-ink}"
    typography: "{typography.official}"
    padding: "4px 14px"
  damage-report:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.printing-ink}"
    typography: "{typography.body}"
    rounded: "{rounded.none}"
    width: "940px"
  key-cap:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.printing-ink}"
    typography: "{typography.small}"
    rounded: "{rounded.key}"
    height: "26px"
  gamepad-cap:
    backgroundColor: "{colors.printing-ink}"
    textColor: "{colors.paper}"
    typography: "{typography.small}"
    rounded: "{rounded.gamepad-button}"
    height: "26px"
---

<!-- The design file format sets the bold North Star line and the repeated "Named Rules" headings.
     It also sets the "Do:" and "Don't:" headings. -->
<!-- markdownlint-disable-file MD024 MD026 MD036 -->

# Design System: Doom Resort

## Overview

**Creative North Star: "The Resort Notice Board"**

The interface is the set of notices that the resort administration prints and pins at the foot of
the slope. The model is Romanian print of the socialist period: propaganda posters, matchbox
labels, shop signs, ration cards, and state forms. Each notice is flat ink on cheap paper.

The mood is deadpan and official. The screen behind the notices shows a snowball that destroys a
resort. The notices report it in condensed capitals, with correct diacritics and totals in lei.
That contrast is the joke, so the interface never laughs first.

The world supplies the spectacle. The interface uses few words, stays at the edges, and leaves the
slope clear.

**Key Characteristics:**

- Flat, opaque paper notices with a 2px black edge and square corners
- Solid color bands at the head or foot of a notice
- Heavy condensed capitals for titles, buttons, and numbers
- One slab-serif word for each official act
- A red band with paper-colored type for the focus
- No help text that repeats what a control already says

## Colors

The palette is the small ink set of a cheap offset press: one red, one yellow, one blue, and black
on paper.

### Primary

- **Poster Red** (#bf1f26): the focus band, the head of the menu poster, Pause, Options, and the
  damage report, the score, the total damage, the stamp, and the fill of the score, zone, diameter,
  and Ram meters.

### Secondary

- **Poster Yellow** (#f5bf21): the game title on red, special popups, the combo and Ram labels on
  black, and a switch that is on.

### Tertiary

- **Notice Blue** (#1f4f7d): the zone plate, the head of High Scores, and the Avalanche status and
  meter.

### Neutral

- **Paper** (#efe6cd): the ground of all notices and the type on red, blue, and black.
- **Shaded Paper** (#ccbfa1): the empty part of a meter. No text uses this ground.
- **Printing Ink** (#1a1714): text, edges, rules, and the foot bands of the heads-up display.
- **Worn Ink** (#595447): table headings and the issuer line.
- **Scrim** (Printing Ink at 60%): dims the resort behind Pause, Options, and the report. No text
  uses this ground.

### Named Rules

**The Flat Ink Rule.** Each surface that holds text is opaque. The snow behind a notice cannot
change its contrast.

**The No Yellow On Paper Rule.** Yellow on paper measures 1.4:1. Use yellow type only on ink, or for
the two title words on red.

**The Second Signal Rule.** Color never carries a state alone. A tier box is empty, half full, or
full. A switch moves and shows a written value. The current choice of a list has a black side bar.

### Contrast

A unit test in [src/ui/mod.rs](src/ui/mod.rs) requires 4.5:1 for each pair except the title.

| Type and ground | Contrast |
| --- | --- |
| Printing Ink on Paper | 14.4:1 |
| Printing Ink on Poster Yellow | 10.5:1 |
| Notice Blue on Paper, and Paper on Notice Blue | 6.8:1 |
| Worn Ink on Paper | 6.0:1 |
| Poster Red on Paper, and Paper on Poster Red | 4.9:1 |
| Poster Yellow on Poster Red, title only (116px and more) | 3.6:1 |

## Typography

**Slogan Font:** Archivo at width 62 and weight 850, with wider word spaces.
**Text Font:** Archivo at width 90 and weight 600.
**Official Font:** Bevan.
**Sign Font:** Archivo at width 125 and weight 900. Only the 3D signs use it.

**Character:** Slogan is the condensed grotesque of factory banners and posters. Bevan is the fat
slab of shop signs and form titles. The wide sign font is enamel plate lettering.

[tools/build_fonts.py](tools/build_fonts.py) makes the four font files. All digits in a font have
the same width, so a changing score does not shake.

### Hierarchy

Line height is 1.2. Sizes are in pixels at interface scale 1.

- **Display** (Slogan, 152px and 116px): DOOM and RESORT. The two sizes give both words the same
  width.
- **Score** (Slogan, 56px): the live score, the largest type during a run. The grand total of the
  report uses 42px, the diameter 38px, and the speed 34px.
- **Headline** (Slogan, 48px): OPTIONS and PAUSED.
- **Button** (Slogan): 34px in the main menu, 28px in Pause, and 24px in a row of actions.
- **Title** (Slogan, 26px): the zone, the lei total, and the combo. High Scores uses 30px.
- **Official** (Bevan): the report title at 34px, major popups at 24px, and the stamp at 22px.
- **Body** (Text, 18px): table rows, report entries, Options, and minor popups.
- **Small** (Text, 16px): tier rows, the key table, records, and the issuer line.

### Named Rules

**The Sixteen Rule.** No text is smaller than 16px. A 960×540 window reduces the interface to 75%,
and 16px then renders at 12px.

**The One Slab Rule.** Each notice has at most one line in Bevan. It names the official act. The
report is a form with a separate stamp, so it has two.

**The Real Diacritics Rule.** Write Romanian with comma-below ș and ț. Use the spelling of the
period: "î" inside a word, as in "VÎRFUL CETĂȚII". Use `’84`, `×`, and `–`, not ASCII substitutes.

## Layout

The interface has a reference size of 1180×720. `fit_interface` in
[src/ui/mod.rs](src/ui/mod.rs) scales it down to fit a smaller window and never scales it above 1.
There are no breakpoints.

| Notice | Width | Position |
| --- | --- | --- |
| Loading poster | 1028px | Center on a full red background |
| Menu poster | 400px | Full height at the left edge |
| Pause | 400px | Center |
| Options | 880px | Center |
| Damage report | 940px | Center |

The loading screen shows the [cable car illustration](tools/resort_assets/loading.svg) above
the current task, count and meter. Export the illustration at 2048 × 768 pixels to
[loading.png](src/ui/loading.png). The game displays it at half that size at interface scale 1.

The main menu poster holds the title and the map choices. The resort stays in view beside it.
High Scores opens at the top right, and the key table is at the bottom right.

**Heads-up display:** notices attach to the edges, 16px to 20px from them.

- Score, lei, guests, and combo: top left
- Zone and progress at the top center
- Popups below the zone, or below the score while a civic interior is visible
- Crush-O-Meter: right edge
- Speed, Ram stamina, Avalanche, and music: bottom left

**Damage report:** the run figures and the stamp are on the left. The damage and its total are on
the right. The five best records are below, then the actions, then the issuer line.

### Named Rules

**The Clear Slope Rule.** The snowball and the path ahead stay visible. Keep the center and the
bottom right of the screen free of notices during a run.

**The Edge To Edge Rule.** A color band touches the edges of its notice, as on a poster. Only the
content has padding.

## Elevation & Depth

The interface has no shadows. A black edge separates a notice from the scene, and a scrim separates
a form from the resort.

From back to front, the order is HUD 5, menu 10, damage report 20, Pause 25, Options 35,
open choice list 45, frame rate counter 60 and loading screen 70.

### Named Rules

**The Bolted Flat Rule.** Notices have no shadow, gradient, bevel, glow, or blur.

**The One Loose Sheet Rule.** The damage report is the only surface that is permitted a shadow, so
that it reads as a sheet of paper. It has no shadow today.

## Shapes

Corners are square. Two small shapes in the key table are the exception, because their outline has a
meaning: a key has a 3px radius and an outline, and a gamepad button is round and filled.

The edge of a notice, button, and box is 2px. The stamp has a 3px edge and turns by three degrees,
because a clerk applies it by hand. Nothing else turns, except the caret of a choice list.

## Components

### Buttons

A button is a line of type on paper.

- **Menu button:** capitals at the left, with no visible edge at rest.
- **Row button:** centered capitals with a 2px black edge, for a row of actions.
- **Focused:** a Poster Red band with paper type. The pointer moves the focus, so hover and focus
  are one state.
- **Pressed and disabled:** no separate style exists. An action runs immediately.

### Notices and bands

- **Notice:** Paper with a 2px black edge. The content supplies the padding.
- **Band:** a full-width strip of red, blue, or black at the head or foot of a notice.

### Key table

One column for each action and one row for each device. The words appear once, and the shapes of the
caps separate the devices. It is in the main menu only.

### Options rows

- **Row:** label at the left, value at the right on a 2px rule, like a field on a form.
- **Focused row:** a red margin around the value and paper type for the label.
- **Switch:** a square slide. On is yellow with the slide at the right. The value is also written.
- **Choice list:** a red band for the cursor and a black side bar for the current choice.
- **Footer:** one line of status. It is empty if there is nothing to report.

### Heads-up display

- **Score notice:** score in red, then lei and guests. The combo is yellow on the black foot band.
- **Zone plate:** the zone name on blue above a progress meter.
- **Crush-O-Meter:** a diameter gauge beside the five tiers. The box of a tier is empty for locked,
  half full for a temporary Ram or Avalanche tier, and full for reached.
- **Boost band:** the black foot of the Crush-O-Meter. It appears only during Ram, Scoop-Drift, or
  Avalanche.

### Popups

One line of news per event. A popup appears at full strength and then disappears.

- **Normal:** Text at 18px on paper, on screen for 1.5 seconds.
- **Major:** Bevan at 24px on red, on screen for 2.4 seconds.
- **Special:** Bevan at 24px on yellow, on screen for 2.4 seconds.

### Damage report

The signature component. It is the punchline, delivered as paperwork.

- **Head:** PROCES-VERBAL DE DAUNE in Bevan and the file number, on red.
- **Entries:** the label at the left and the value at the right, at most eight damage lines.
- **Total:** a 2px rule, then the total damage in red. It is the largest number on the form.
- **Stamp:** a red verdict in an empty red frame.
- **Records:** five rows. The current run has a red band and the words "This run".
- **Input guard:** the report ignores confirm for the first 0.6 seconds, so a held key cannot close
  it.

### Signs in the resort

[tools/build_signs.py](tools/build_signs.py) draws the nine signs. Their inks are darker than the
interface inks, because the light on the snow makes them pale. Each image has the proportions of its
panel, so the letters do not stretch.

- **Arch and billboards:** Slogan capitals with a wide second line.
- **Palace:** one yellow slogan on red.
- **Kiosk:** black Bevan on yellow between two red bands.
- **Hotel:** wide cream letters on a blue enamel plate.
- **Tourist hosts:** the [game](src/view/host_signs.rs) letters four empty panels. Slogan capitals show
  the type and the name on the first line. Gold stars show the quality on the second line.

## Do's and Don'ts

### Do:

- **Do** print each notice in flat, opaque ink with a 2px black edge.
- **Do** show the focus with a Poster Red band and paper type on each control.
- **Do** pair each color state with text, a shape, a fill level, or a position.
- **Do** write titles and buttons in capitals, in a flat official tone.
- **Do** write controls and statistics in English, and keep Romanian for names, titles, and stamps.
- **Do** check each new notice at 960×540 before you accept it.
- **Do** keep the center and the bottom right of the screen clear during a run.

### Don't:

- **Don't** put yellow type on paper (1.4:1).
- **Don't** add a shadow, gradient, bevel, glow, rounded corner, or blur to a notice.
- **Don't** add a line of help that repeats a label.
- **Don't** use text smaller than 16px at scale 1.
- **Don't** use party or state emblems. The type, the inks, and the paper carry the period.
- **Don't** set a sentence in Bevan or Slogan.
- **Don't** explain the joke. Popups and stamps can shout, but labels, headings, and forms stay
  serious.
