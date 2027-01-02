import { sva } from "@ui/styled-system/css"

export const pixelSignStyle = sva({
  slots: ["root", "grid", "pixel"],
  base: {
    root: {
      display: "grid",
      placeItems: "center",
      width: "sign",
      height: "sign",
      borderRadius: "full",
      background: "fill.control"
    },
    grid: { position: "relative", width: "pixels", height: "pixels" },
    pixel: {
      position: "absolute",
      top: "0",
      left: "0",
      width: "pixel",
      height: "pixel",
      borderRadius: "pixel",
      background: "tint.blue",
      transition: "pixel",
      _motionReduce: { transition: "none" }
    }
  }
})
