import { sva } from "@ui/styled-system/css"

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
      color: "label.onTint",
      "& svg": { width: "iconM", height: "iconM" }
    }
  },
  variants: {
    color: {
      blue: { root: { background: "tint.blue" } },
      green: { root: { background: "tint.green" } },
      orange: { root: { background: "tint.orange" } },
      indigo: { root: { background: "tint.indigo" } },
      gray: { root: { background: "tint.gray" } },
      /** As on Picco. */
      paper: { root: { background: "picco.paper", color: "picco.ink", "& svg": { width: "tile", height: "tile" } } }
    }
  }
})
