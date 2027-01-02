/** Distances and sizes. Those that Picco has as well are in `tokens`. */
import tokens from "@paperside/tokens"
import { named, px } from "@ui/theme/format.ts"

export const spacing = {
  ...px(tokens.spacing),
  0: { value: "0px" },
  full: { value: "100%" },
  /** Below the clock, and above the line at the bottom that leads home. */
  clock: { value: "calc(env(safe-area-inset-top) + {spacing.s})" },
  home: { value: "max(env(safe-area-inset-bottom), {spacing.l})" },
  floating: { value: "max(env(safe-area-inset-bottom), {spacing.xl})" },
  /** What the tab bar covers at the end of a page. */
  tabBar: { value: "calc(112px + env(safe-area-inset-bottom))" },
  /** Half of the thumb, which stays above the track at both ends. */
  sliderEnd: { value: "19px" },
  /** Draws the focus line inside of what cuts it off. */
  inside: { value: "-3px" }
}

export const sizes = {
  ...px(tokens.sizes),
  0: { value: "0px" },
  full: { value: "100%" },
  fit: { value: "fit-content" },
  icon: { value: `${tokens.sizes.icon / 17}rem` },
  symbol: { value: "56px" },
  /** The round plate of a sign, and the 5 by 5 pixels on it with a gap of 2 points. */
  sign: { value: "96px" },
  pixel: { value: "8px" },
  pixels: { value: "48px" },
  /** What the camera sees, in a sheet. */
  viewfinder: { value: "min(280px, 70vw)" },
  appIcon: { value: "{sizes.sign}" },
  page: { value: "44rem" },
  bar: { value: "calc(env(safe-area-inset-top) + 52px)" },
  fade: { value: "{spacing.s}" },
  tab: { value: "104px" },
  dot: { value: "{spacing.s}" },
  menu: { value: "248px" },
  alert: { value: "min(320px, calc(100vw - 48px))" },
  choice: { value: "58%" },
  progressBar: { value: "30%" },
  sheet: {
    width: { value: "calc(100% - 2 * {spacing.s})" },
    maxWidth: { value: "40rem" }
  },
  grip: { width: { value: "36px" }, height: { value: "5px" } },
  slider: { width: { value: "38px" }, height: { value: "24px" } },
  switch: {
    width: { value: "64px" },
    height: { value: "28px" },
    thumbWidth: { value: "39px" },
    thumbHeight: { value: "24px" }
  }
}

/** As most books are printed. */
export const aspectRatios = { cover: { value: "2 / 3" } }

export const radii = {
  ...px(tokens.radii),
  pixel: { value: "2px" },
  cover: { value: "{spacing.xs}" },
  /** As iOS cuts an icon of this size. */
  appIcon: { value: "22px" },
  full: { value: "999px" }
}

export const gridTemplateColumns = named("gridTemplateColumns", {
  /** Buttons, a title in the middle and buttons. */
  bar: "minmax({sizes.touch}, 1fr) minmax(0, auto) minmax({sizes.touch}, 1fr)",
  /** The title starts right after the button that leads back. */
  page: "auto minmax(0, 1fr) auto",
  /** One button, a title and one button. */
  smallBar: "{sizes.touch} minmax(0, 1fr) {sizes.touch}",
  halves: "1fr 1fr",
  /** Two on every iPhone, and more on an iPad. */
  covers: "repeat(auto-fill, minmax(128px, 1fr))"
})
