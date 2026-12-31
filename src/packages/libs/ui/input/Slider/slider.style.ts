import { sva } from "../../styled-system/css"

export const sliderStyle = sva({
  slots: ["root", "control", "track", "indicator", "thumb"],
  base: {
    root: { flex: "1 1 50%" },
    control: { display: "flex", alignItems: "center", height: "44px", marginInline: "19px", touchAction: "none" },
    track: { position: "relative", width: "100%", height: "6px", borderRadius: "full", background: "track" },
    indicator: { height: "100%", borderRadius: "full", background: "blue" },
    thumb: {
      width: "38px",
      height: "24px",
      borderRadius: "full",
      background: "#fff",
      boxShadow: "0 1px 6px rgb(0 0 0 / 22%)",
      outline: "none"
    }
  }
})
