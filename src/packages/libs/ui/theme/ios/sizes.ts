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
  /** Where a page that has nothing else on it says so. */
  middle: { value: "18vh" },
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
  page: { value: "44rem" },
  bar: { value: "calc(env(safe-area-inset-top) + 52px)" },
  fade: { value: "{spacing.s}" },
  tab: { value: "104px" },
  menu: { value: "248px" },
  alert: { value: "min(320px, calc(100vw - 48px))" },
  choice: { value: "58%" },
  progressBar: { value: "30%" },
  sheet: {
    width: { value: "calc(100% - 2 * {spacing.s})" },
    maxWidth: { value: "40rem" },
    maxHeight: { value: "calc(100dvh - env(safe-area-inset-top) - {spacing.xl})" }
  },
  grip: { width: { value: "36px" }, height: { value: "5px" } },
  slider: { width: { value: "38px" }, height: { value: "24px" } },
  stepper: { width: { value: "47px" }, height: { value: "32px" }, value: { value: "56px" } },
  switch: {
    width: { value: "64px" },
    height: { value: "28px" },
    thumbWidth: { value: "39px" },
    thumbHeight: { value: "24px" }
  }
}

export const radii = { ...px(tokens.radii), full: { value: "999px" } }

export const gridTemplateColumns = named("gridTemplateColumns", {
  /** A button, a title and a button. */
  bar: "{sizes.touch} minmax(0, 1fr) {sizes.touch}",
  halves: "1fr 1fr"
})
