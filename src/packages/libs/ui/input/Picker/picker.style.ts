import { sva } from "../../styled-system/css"

export const pickerStyle = sva({
  slots: ["item"],
  base: {
    item: {
      display: "grid",
      placeItems: "center",
      width: "24px",
      height: "24px",
      color: "blue",
      cursor: "pointer",
      "& svg": { strokeWidth: "2.4" }
    }
  }
})
