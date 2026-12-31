import { sva } from "@ui/styled-system/css"

export const problemStyle = sva({
  slots: ["root"],
  base: { root: { textStyle: "footnote", color: "tint.red", paddingInline: "l", paddingBottom: "m" } }
})
