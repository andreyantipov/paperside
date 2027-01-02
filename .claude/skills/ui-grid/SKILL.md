---
name: ui-grid
description: Layout rules of Paperside. Use when adding, changing or reviewing a screen or a component of the iPhone app (src/packages) or of the reader (src/cargo/{ui,apps,launcher}), or when `pnpm run grid` or the home screen tests report a broken grid.
---

# The grid of Paperside

Every size comes from `src/packages/libs/tokens/tokens.json`, in iPhone points. The app reads it in
`libs/ui/theme/ios`. `src/cargo/ui/build.rs` turns it into Rust constants, 1.5 pixels to a point, so sizes are even.

## Rules

1. Take spacing, sizes and radii from the tokens. If none fits, use the nearest one. Add a token only when two places need it.
2. No value in brackets (`[248px]`) in a `.style.ts`. The look of iOS is in `libs/ui/theme/ios`: give the value a name there.
3. A page is inset by `l`. Text in a group starts another `l` further in. Do not add margins of your own on a screen.
4. What belongs together is closer (`xs`, `s`, `m`) than what does not (`xl`, `xxl`). Gaps in one row are equal.
5. What is pressed is `touch` high or more. Only Apple's own small controls, such as the switch, are lower. On the reader a line of
   a dense list, from edge to edge, is `field` high.
6. Edges are either in line or clearly apart. A few pixels between them is a mistake.
7. Text can be long and large: it wraps or ends with an ellipsis, and never pushes a control off the screen.
8. A container with `overflow: hidden` cuts off the focus line of what is inside it: draw that line inside, as `List` does.
9. Use a component that exists before drawing a new one. Components have the same names in the app and on the reader.

## On Picco

1. One step of 24 pixels (`spacing::L`): margins of a page, gaps of the dock, and from the edge of a plate to its words.
2. What touches is flush: a menu begins where the black behind its name begins. What is in a plate has the same air on both
   sides. A difference of 2 pixels is seen.
3. An icon of an app is `icon.txt`, 39 by 39, and fills its whole tile: a dark head from side to side, and below it what the
   app is about. The calendar is the measure. `problems_of_icon` checks it.
4. What is touched is 66 pixels or more, and what cannot be undone is a group of its own.
5. The status bar has the mark, the name and the signs at the end. No numbers in it but the time.
6. What the header says already is not said again below. There is no footer.
7. Every app has the same window, list, menu and alert. What differs is a parameter of these, not a copy.

## Check

- App: `pnpm run grid`. A new screen goes into `screens` in `tools/grid.ts`, also with a menu or a sheet open.
- Reader: `cargo test`. A test of a new screen draws on `Page` and expects `problems()` to be empty.
- Ink: `pnpm run optics` goes through the built firmware and measures what is drawn, not the boxes of the code: the middle of
  the bar, both margins, and how a menu hangs. A new screen goes into `TOURS` in `tools/optics.ts`. `pnpm run grid` does the
  same for the icons of the buttons in the app. What it finds is wrong until a picture of it, enlarged, shows otherwise.
- Then look at every picture of the changed screens in `.cache/optics`, enlarged. A screen that can be reached and is not in
  `TOURS` counts as broken. A few pixels off are a mistake, and never the edge of the glass. No legends, counts or signs that
  need an explanation: what is not needed to choose is noise.
- Look at the result as well, light and dark, on 320 and 402 points. The checks do not see a weak hierarchy or a crowded screen.

Fix the layout, not the check. Change a rule of the check only if it is wrong about a correct screen, and say why.
