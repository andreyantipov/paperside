import { sva } from "../../styled-system/css"

export const pickerStyle = sva({
  slots: ["item"],
  base: {
    item: {
      display: "grid",
      placeItems: "center",
      width: "icon",
      height: "icon",
      color: "blue",
      cursor: "pointer",
      "& svg": { strokeWidth: "2.4" }
    }
  }
})
