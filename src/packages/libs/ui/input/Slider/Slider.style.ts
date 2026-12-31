import { sva } from "@ui/styled-system/css"

export const sliderStyle = sva({
  slots: ["root", "control", "track", "indicator", "thumb"],
  base: {
    root: { flex: "auto", flexBasis: "1/2" },
    control: { display: "flex", alignItems: "center", height: "touch", marginInline: "sliderEnd", touchAction: "none" },
    track: { position: "relative", width: "full", height: "progress", borderRadius: "full", background: "fill.track" },
    indicator: { height: "full", borderRadius: "full", background: "tint.blue" },
    thumb: {
      width: "slider.width",
      height: "slider.height",
      borderRadius: "full",
      background: "label.onTint",
      boxShadow: "slider",
      outline: "none"
    }
  }
})
