import { sva } from "../../styled-system/css"

export const iconStyle = sva({
  slots: ["root"],
  base: {
    root: {
      flex: "none",
      width: "icon",
      height: "icon",
      fill: "none",
      stroke: "currentColor",
      strokeWidth: "1.8",
      strokeLinecap: "round",
      strokeLinejoin: "round"
    }
  }
})
