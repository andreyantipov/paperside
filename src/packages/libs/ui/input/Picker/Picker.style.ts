import { sva } from "@ui/styled-system/css"

export const pickerStyle = sva({
  slots: ["item"],
  base: {
    item: {
      display: "grid",
      placeItems: "center",
      width: "icon",
      height: "icon",
      color: "tint.blue",
      cursor: "pointer",
      "& svg": { strokeWidth: "semibold" }
    }
  }
})
