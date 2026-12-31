---
name: Motio
description: A toy slot-car set on a table, where small networks learn to drive.
colors:
  table: "#eef1f6"
  card: "#ffffff"
  ink: "#14213d"
  muted: "#4a5775"
  line: "#d5dbe7"
  cobalt: "#1f4fd1"
  sunny: "#ffcc21"
  kerb: "#e8432e"
  grass: "#7fbf6a"
  asphalt: "#4a4f5c"
  control: "#e3e8f2"
  control-hover: "#d3dbec"
  control-active: "#c3cee6"
  paint-blue: "#4f8bff"
  paint-red: "#ff5a43"
  paint-orange: "#ff8a1f"
  paint-teal: "#2fd0bd"
  paint-pink: "#ff86b6"
  paint-violet: "#b58cff"
typography:
  display:
    fontFamily: "Rubik"
    fontSize: "40px"
    fontWeight: 650
  wordmark:
    fontFamily: "Rubik"
    fontSize: "30px"
    fontWeight: 650
  headline:
    fontFamily: "Rubik"
    fontSize: "22px"
    fontWeight: 650
  title:
    fontFamily: "Rubik"
    fontSize: "17px"
    fontWeight: 650
  label:
    fontFamily: "Rubik"
    fontSize: "16px"
    fontWeight: 650
  body:
    fontFamily: "Rubik"
    fontSize: "16px"
    fontWeight: 400
  small:
    fontFamily: "Rubik"
    fontSize: "14px"
    fontWeight: 400
rounded:
  md: "10px"
spacing:
  item-y: "8px"
  item-x: "10px"
  gutter: "14px"
  card-x: "18px"
components:
  button:
    backgroundColor: "{colors.control}"
    textColor: "{colors.ink}"
    typography: "{typography.body}"
    rounded: "{rounded.md}"
    padding: "7px 14px"
    height: "32px"
  button-hover:
    backgroundColor: "{colors.control-hover}"
  button-active:
    backgroundColor: "{colors.control-active}"
  button-primary:
    backgroundColor: "{colors.sunny}"
    textColor: "{colors.ink}"
    typography: "{typography.title}"
    rounded: "{rounded.md}"
    padding: "7px 14px"
  nav-tab:
    backgroundColor: "{colors.cobalt}"
    textColor: "{colors.card}"
    typography: "{typography.title}"
    rounded: "{rounded.md}"
    padding: "7px 14px"
  nav-tab-active:
    backgroundColor: "{colors.sunny}"
    textColor: "{colors.ink}"
  card:
    backgroundColor: "{colors.card}"
    textColor: "{colors.ink}"
    rounded: "{rounded.md}"
    padding: "14px 18px"
  input:
    backgroundColor: "{colors.table}"
    textColor: "{colors.ink}"
    rounded: "{rounded.md}"
---

# Design System: Motio

## Overview

**Creative North Star: "The Slot-Car Set on the Table"**

Motio looks like a toy slot-car set laid out on a cool pale table. The track is the content: a road with red-and-white kerbs on grass, large, with small painted cars on it. Around it sit a cobalt header and plain white cards.

The interface answers "have they learned it" before it offers controls. Color is bright and flat, type is one rounded family in two weights, and every corner shares one radius. The layout refuses the single settings column.

**Key Characteristics:**

- Light theme only, on a cool pale table.
- One cobalt bar, white cards, sunny yellow for what to press and what is selected.
- Every road is drawn with asphalt and red-and-white kerbs, at any size.
- A driver keeps one paint on the track, its name plate and its list dot.
- Flat surfaces; only floating menus cast a shadow.

## Colors

The palette is a toy set: a pale cool ground, strong cobalt and sunny yellow, and the paints of the track itself.

### Primary

- **Header Cobalt** (#1f4fd1): the top bar, inactive tabs, hover and focus outlines, the text cursor, the history line, positive signals in the network, and the "training here" tag.

### Secondary

- **Sunny Yellow** (#ffcc21): primary buttons, the Pause button, the active tab, the browsed track card, the start dot, the watched car's ring and sensor rays, and status messages on the cobalt bar. At 55% it is the selection fill behind toggled buttons.

### Tertiary

- **Kerb Red** (#e8432e): kerb stripes, the latest point on the history chart, and negative signals in the network.
- **Grass Green** (#7fbf6a): the ground of the track view, the drawing surface and every track preview.
- **Slate Asphalt** (#4a4f5c): the road.

### Neutral

- **Table** (#eef1f6): the window ground and the fill of text fields.
- **Card White** (#ffffff): cards, the playback bar, menus, name plates, text on cobalt, and the white kerb stripes.
- **Ink Navy** (#14213d): all text on light surfaces, car tyres and outlines, the outline of paint dots.
- **Muted Navy** (#4a5775): input labels and node outlines in the network drawing.
- **Hairline** (#d5dbe7): separators, menu borders, and the zero end of a network signal.
- **Control, Control Hover, Control Active** (#e3e8f2, #d3dbec, #c3cee6): the fills of neutral controls at rest, under the pointer, and pressed or focused.

### Car Paints

Eight identity colors in a fixed cycle: #ffcc21, #4f8bff, #ff5a43, #ffffff, #ff8a1f, #2fd0bd, #ff86b6, #b58cff. All read against asphalt.

### Named Rules

**The One Driver, One Paint Rule.** A driver keeps one paint across the track, its name plate and the ink-outlined dot beside its name in lists and standings. Paints repeat after eight, so the watched ring or the name does the identifying.

**The Signal Rule.** In the network drawing cobalt is positive and kerb red is negative, blended from hairline by strength. The colors are always explained in words next to the drawing.

## Typography

**Display Font:** Rubik (weight 650), bundled with the app
**Body Font:** Rubik (weight 400), with egui's default fonts as fallback

**Character:** One rounded, friendly family from a single variable file. Weight and size carry the whole hierarchy.

### Hierarchy

- **Display** (650, 40px): the one answer on the training screen, a lap time or a share of a lap.
- **Wordmark** (650, 30px): "Motio" in the header.
- **Headline** (650, 22px): names of screens' sections and track groups.
- **Title** (650, 17px): card titles, tabs, primary buttons, champion names.
- **Label** (650, 16px): the Pause button, the current training track in the header, the chart's caption.
- **Body** (400, 16px): text, labels and neutral buttons.
- **Small** (400, 14px): hints, network labels and name plates.

### Named Rules

**The One Big Answer Rule.** Only the answer to "have they learned it" is set at display size.

## Layout

A desktop window, 1440 by 900 by default and at least 1100 by 680. A fixed cobalt bar (64px high, 20px side padding) holds the wordmark, the three tabs, and on the right the current training track and any status message.

Below it each screen has a flexible main area on the table and a fixed right column (404px including its 14px right margin) of stacked cards that scrolls on its own. The main area keeps a 14px margin. The column is absent when there is nothing to put in it, as on the empty Races screen.

The track fills the main area. Playback controls float in a white bar over its lower left corner, inset 12px, and wrap when the space is narrow. The track gallery is a wrapping grid of fixed tiles (200 by 164px) grouped under headlines. Spacing between items is 10px across and 8px down.

## Elevation & Depth

Surfaces are flat. Depth comes from tone: white cards and the playback bar sit on the pale table or over the grass without shadows or borders. Menus, dropdowns and tooltips are the exception; they keep egui's light popup shadow and a 1px hairline border.

### Shadow Vocabulary

- **Popup** (`box-shadow: 6px 10px 8px rgba(0,0,0,0.098)`): menus, dropdowns and tooltips only.

## Shapes

One gently rounded corner (10px) is shared by cards, buttons, menus, the track surface, previews, tiles, tags and name plates. Dots, nodes and the start marker are circles. Outlines are thin: 1px hairline or ink, 2px cobalt for the hovered or focused track tile.

The road is the recurring silhouette: asphalt inside a white edge with red dashes. On the live track the kerb stripes follow the road and the car crashes on reaching them.

### Named Rules

**The Kerbed Road Rule.** Anything that shows a road (live track, gallery tile, preview, a stroke being drawn) shows it with red-and-white kerbs on grass.

## Components

### Buttons

Chunky, flat and plain.

- **Shape:** gently rounded (10px), at least 32px high, 7px by 14px padding.
- **Neutral:** control fill with ink text. Hover darkens the fill and adds a 1px cobalt outline; pressed or keyboard focus uses the active fill with a 2px cobalt outline.
- **Primary:** sunny fill with bold ink text at title size (Pause uses label size). The fill does not change on hover; only the outline appears. Disabled buttons fade to half strength and explain why in a tooltip.
- **Toggle:** a selected button (Follow, Sensors) takes the translucent sunny fill and keeps ink text.
- **Destructive:** a neutral button that opens a menu; the action inside is worded "Yes, ...".

### Cards

- **Corner Style:** 10px.
- **Background:** card white, full column width.
- **Shadow Strategy:** none.
- **Internal Padding:** 14px by 18px.

### Inputs

- **Text field:** table fill inside a white card, 10px corners; focus outlines it in cobalt.
- **Slider:** filled trailing rail in the selection color, with the value and a "×" suffix for speed.
- **Dropdown and checkbox:** egui controls with the neutral control fills.

### Navigation

Three text tabs in the cobalt bar. The active tab is sunny with ink text; the others are cobalt with white text, so they read as words on the bar.

### Track Tile

A white tile holding a small kerbed preview with a sunny start dot and the track name in bold. The browsed tile turns sunny; hover and focus draw a 2px cobalt ring inside; the track in training carries a cobalt "training here" tag.

### Track View

Grass, the kerbed road, a white start line and small top-down cars with ink tyres. The watched car wears a sunny ring and, when sensors are on, sunny rays. A crashed car fades to 30%; when the viewer picks a car, the others step back to 45%. In races each car has a white name plate with its paint dot, and plates stack instead of overlapping.

### Network Drawing

Three columns of circular nodes (inputs, hidden, outputs) on the card, joined by lines whose weight and opacity follow the signal they carry. Inputs and outputs are labelled in words, and a sentence below states the decision.

## Do's and Don'ts

### Do:

- **Do** use sunny for the thing to press or the thing currently selected.
- **Do** put ink text on sunny and white text on cobalt.
- **Do** use the single 10px radius.
- **Do** draw every road with its kerbs on grass.
- **Do** keep a driver's paint the same wherever it is named.
- **Do** confirm destructive actions behind a "Yes, ..." menu item.
- **Do** pair a signal color with words that say what it means.

### Don't:

- **Don't** collapse a screen into a single settings column.
- **Don't** add shadows to cards or bars.
- **Don't** introduce a second typeface or a third weight.
