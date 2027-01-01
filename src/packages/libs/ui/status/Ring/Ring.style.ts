import { sva } from "@ui/styled-system/css"

export const ringStyle = sva({
  slots: ["root", "track", "value"],
  base: {
    // It begins at the top.
    root: { flex: "none", width: "icon", height: "icon", fill: "none", strokeWidth: "regular", pose: "fromTop" },
    track: { stroke: "fill.track" },
    value: { stroke: "tint.blue" }
  },
  variants: {
    around: {
      true: { root: { position: "absolute", inset: "0", width: "full", height: "full", strokeWidth: "thin" } }
    }
  }
})
