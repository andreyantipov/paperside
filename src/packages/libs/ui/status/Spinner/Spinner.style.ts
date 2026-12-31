import { sva } from "@ui/styled-system/css"

export const spinnerStyle = sva({
  slots: ["root", "ring"],
  base: {
    // It waits a moment before it appears, so a quick answer does not flash.
    root: { display: "grid", placeItems: "center", paddingTop: "middle", animation: "appearLate" },
    ring: {
      width: "iconL",
      height: "iconL",
      border: "ring",
      borderTopColor: "tint.gray",
      borderRadius: "full",
      animation: "turn"
    }
  }
})
