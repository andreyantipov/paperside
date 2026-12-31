/** How things move, and where they stand before and after. */
import { named, poses } from "@ui/theme/format.ts"

export const easings = { system: { value: "cubic-bezier(0.32, 0.72, 0, 1)" } }

export const keyframes = {
  appear: { from: { opacity: "0" } },
  turn: { to: { rotate: "360deg" } },
  fromRight: { from: { transform: "translateX(100%)" } },
  fromLeft: { from: { transform: "translateX(-30%)" } },
  toRight: { to: { transform: "translateX(100%)" } },
  toLeft: { to: { transform: "translateX(-30%)" } }
}

export const animations = {
  appearLate: { value: "appear 0.2s 0.3s both" },
  turn: { value: "turn 0.8s linear infinite" }
}

export const transition = named("transition", {
  press: "scale 0.25s {easings.system}, opacity 0.2s",
  menu: "opacity 0.2s, scale 0.35s {easings.system}",
  alert: "opacity 0.2s, scale 0.3s {easings.system}",
  fade: "opacity 0.2s",
  segment: "left 0.35s {easings.system}, width 0.35s {easings.system}",
  switch: "background 0.3s",
  thumb: "translate 0.35s {easings.system}",
  turn: "rotate 0.3s {easings.system}",
  unfold: "height 0.35s {easings.system}",
  tab: "background 0.3s, color 0.2s",
  progress: "width 0.2s"
})

export const pose = poses({
  pressed: { scale: "1.12" },
  menuAway: { scale: "0.4" },
  alertAway: { scale: "1.1" },
  opened: { rotate: "90deg" },
  switchedOn: { translate: "21px 0" }
})
