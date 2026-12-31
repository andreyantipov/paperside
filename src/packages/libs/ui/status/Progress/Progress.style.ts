import { sva } from "@ui/styled-system/css"

export const progressStyle = sva({
  slots: ["root", "track", "indicator"],
  base: {
    root: { flex: "none", width: "progressBar" },
    track: { height: "progress", borderRadius: "full", background: "fill.track", overflow: "hidden" },
    indicator: { height: "full", borderRadius: "full", background: "tint.blue", transition: "progress" }
  }
})
