import { sva } from "../../styled-system/css"

export const sliderStyle = sva({
  slots: ["root", "control", "track", "indicator", "thumb"],
  base: {
    root: { flex: "[1 1 50%]" },
    control: { display: "flex", alignItems: "center", height: "touch", marginInline: "[19px]", touchAction: "none" },
    track: { position: "relative", width: "full", height: "progress", borderRadius: "full", background: "track" },
    indicator: { height: "full", borderRadius: "full", background: "blue" },
    thumb: {
      width: "[38px]",
      height: "[24px]",
      borderRadius: "full",
      background: "onColor",
      boxShadow: "[0 1px 6px rgb(0 0 0 / 22%)]",
      outline: "none"
    }
  }
})
