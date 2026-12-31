import { sva } from "../../styled-system/css"

export const tileStyle = sva({
  slots: ["root"],
  base: {
    root: {
      display: "grid",
      placeItems: "center",
      flex: "none",
      width: "30px",
      height: "30px",
      borderRadius: "tile",
      color: "#fff",
      "& svg": { width: "20px", height: "20px" }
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
