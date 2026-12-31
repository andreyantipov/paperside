/** How things move, and where they stand before and after. */
import tokens from "@paperside/tokens" with { type: "json" }
import { named, poses } from "@ui/theme/format.ts"

export const easings = {
  system: { value: "cubic-bezier(0.32, 0.72, 0, 1)" },
  /** Goes a little too far and comes back, like glass on a spring. For something that takes 0.55 s. */
  spring: {
    value:
      "linear(0, 0.057, 0.195, 0.368, 0.545, 0.706, 0.84, 0.942, 1.013, 1.056, 1.078, 1.083, 1.078, 1.066, 1.052, 1.037, 1.024, 1.013, 1.004, 0.999, 0.995, 0.993, 0.993, 0.994, 1)"
  }
}

export const keyframes = {
  appear: { from: { opacity: "0" } },
  turn: { to: { rotate: "360deg" } },
  fromRight: { from: { transform: "translateX(100%)" } },
  fromLeft: { from: { transform: "translateX(-30%)" } },
  toRight: { to: { transform: "translateX(100%)" } },
  fromBelow: { from: { transform: "translateY(100%)" } },
  toBelow: { to: { transform: "translateY(100%)" } },
  // Around the back of the book.
  openCover: { to: { transform: "perspective(1600px) rotateY(-105deg)" } },
  closeCover: { from: { transform: "perspective(1600px) rotateY(-105deg)" } },
  sheen: { from: { backgroundPosition: "120% 0" }, to: { backgroundPosition: "-60% 0" } },
  toLeft: { to: { transform: "translateX(-30%)" } }
}

export const animations = {
  appearLate: { value: "appear 0.2s 0.3s both" },
  sheen: { value: "sheen 0.9s 0.1s ease-out both" },
  turn: { value: "turn 0.8s linear infinite" }
}

export const transition = named("transition", {
  press: "scale 0.55s {easings.spring}, opacity 0.2s, filter 0.3s",
  menu: "opacity 0.2s, scale 0.55s {easings.spring}",
  alert: "opacity 0.2s, scale 0.3s {easings.system}",
  fade: "opacity 0.2s",
  shrink: "scale 0.3s {easings.system}",
  segment: "left 0.35s {easings.system}, width 0.35s {easings.system}",
  switch: "background 0.3s",
  thumb: "translate 0.35s {easings.system}",
  turn: "rotate 0.3s {easings.system}",
  unfold: "height 0.35s {easings.system}",
  tab: "color 0.2s",
  lens: "translate 0.55s {easings.spring}, scale 0.55s {easings.spring}",
  none: "none",
  progress: "width 0.2s"
})

export const pose = poses({
  pressed: { scale: "1.12", filter: "brightness(1.15)" },
  held: { scale: "1.04" },
  sunk: { scale: "0.96" },
  /** From the size of a large title to that of a title. */
  shrunk: { scale: `${tokens.text.title.size / tokens.text.largeTitle.size}` },
  menuAway: { scale: "0.4" },
  alertAway: { scale: "1.1" },
  opened: { rotate: "90deg" },
  switchedOn: { translate: "21px 0" }
})
