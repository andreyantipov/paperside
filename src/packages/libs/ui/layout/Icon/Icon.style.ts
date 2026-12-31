import { sva } from "@ui/styled-system/css"

export const iconStyle = sva({
  slots: ["root"],
  base: {
    root: {
      flex: "none",
      width: "icon",
      height: "icon",
      fill: "none",
      stroke: "currentColor",
      strokeWidth: "regular",
      strokeLinecap: "round",
      strokeLinejoin: "round"
    }
  }
})
