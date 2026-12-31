import { sva } from "../../styled-system/css"

export const tileStyle = sva({
  slots: ["root"],
  base: {
    root: {
      display: "grid",
      placeItems: "center",
      flex: "none",
      width: "tile",
      height: "tile",
      borderRadius: "tile",
      color: "onColor",
      "& svg": { width: "iconM", height: "iconM" }
    }
  },
  variants: {
    color: {
      blue: { root: { background: "blue" } },
      green: { root: { background: "green" } },
      orange: { root: { background: "orange" } },
      indigo: { root: { background: "indigo" } },
      gray: { root: { background: "gray" } }
    }
  }
})
