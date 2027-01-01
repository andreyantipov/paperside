import { sva } from "@ui/styled-system/css"

export const switchStyle = sva({
  slots: ["root", "thumb"],
  base: {
    root: {
      flex: "none",
      width: "switch.width",
      height: "switch.height",
      padding: "xxs",
      borderRadius: "full",
      background: "fill.track",
      cursor: "pointer",
      transition: "switch",
      "&[data-checked]": { background: "tint.green" },
      "&[data-disabled]": { opacity: "disabled", cursor: "default" }
    },
    thumb: {
      display: "block",
      width: "switch.thumbWidth",
      height: "switch.thumbHeight",
      borderRadius: "full",
      background: "label.onTint",
      boxShadow: "switch",
      transition: "thumb",
      "&[data-checked]": { pose: "switchedOn" }
    }
  }
})
