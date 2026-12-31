import { sva } from "../../styled-system/css"

export const progressStyle = sva({
  slots: ["root", "track", "indicator"],
  base: {
    root: { flex: "none", width: "30%" },
    track: { height: "6px", borderRadius: "full", background: "track", overflow: "hidden" },
    indicator: { height: "100%", borderRadius: "full", background: "blue", transition: "width 0.2s" }
  }
})
