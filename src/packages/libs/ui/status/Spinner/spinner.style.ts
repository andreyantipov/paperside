import { sva } from "../../styled-system/css"

export const spinnerStyle = sva({
  slots: ["root", "ring"],
  base: {
    // It waits a moment before it appears, so a quick answer does not flash.
    root: { display: "grid", placeItems: "center", paddingTop: "[18vh]", animation: "appear 0.2s 0.3s both" },
    ring: {
      width: "iconL",
      height: "iconL",
      border: "3px solid token(colors.fill)",
      borderTopColor: "gray",
      borderRadius: "full",
      animation: "turn 0.8s linear infinite"
    }
  }
})
