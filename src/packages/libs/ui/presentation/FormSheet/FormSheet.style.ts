import { sva } from "@ui/styled-system/css"

export const formSheetStyle = sva({
  slots: ["problem"],
  // Below the whole bar, where the keyboard does not cover it.
  base: { problem: { gridColumn: "1 / -1", _empty: { display: "none" } } }
})
