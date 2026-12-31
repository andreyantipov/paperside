import { sva } from "../../styled-system/css"

export const progressStyle = sva({
  slots: ["root", "track", "indicator"],
  base: {
    root: { flex: "none", width: "[30%]" },
    track: { height: "progress", borderRadius: "full", background: "track", overflow: "hidden" },
    indicator: { height: "full", borderRadius: "full", background: "blue", transition: "[width 0.2s]" }
  }
})
