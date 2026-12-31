import { sva } from "../../styled-system/css"

export const switchStyle = sva({
  slots: ["root", "thumb"],
  base: {
    root: {
      flex: "none",
      width: "[64px]",
      height: "[28px]",
      padding: "xxs",
      borderRadius: "full",
      background: "track",
      cursor: "pointer",
      transition: "[background 0.3s]",
      "&[data-checked]": { background: "green" }
    },
    thumb: {
      display: "block",
      width: "[39px]",
      height: "[24px]",
      borderRadius: "full",
      background: "onColor",
      boxShadow: "[0 1px 4px rgb(0 0 0 / 15%)]",
      transition: "[translate 0.35s token(easings.system)]",
      "&[data-checked]": { translate: "[21px 0]" }
    }
  }
})
