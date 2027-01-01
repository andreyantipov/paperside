import { sva } from "@ui/styled-system/css"

const line = { content: "''", position: "absolute", insetBlock: "0", borderRadius: "full" } as const

export const sliderStyle = sva({
  slots: ["root", "value", "control", "track", "indicator", "thumb"],
  base: {
    // Its parts stand in the row themselves: the number at the end of the title, and the line below both.
    root: { display: "contents" },
    value: { color: "label.secondary", fontVariantNumeric: "tabular-nums" },
    control: {
      display: "flex",
      alignItems: "center",
      flex: "none",
      width: "full",
      height: "touch",
      paddingInline: "sliderEnd",
      touchAction: "none"
    },
    // The thumb moves between the ends of the track, and the line reaches as far as the thumb does.
    track: {
      position: "relative",
      width: "full",
      height: "progress",
      _before: { ...line, insetInline: "-sliderEnd", background: "fill.track" }
    },
    indicator: { height: "full", _before: { ...line, left: "-sliderEnd", right: "0", background: "tint.blue" } },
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
