import { sva } from "@ui/styled-system/css"

export const codeScannerStyle = sva({
  slots: ["root"],
  base: {
    root: {
      display: "block",
      width: "viewfinder",
      height: "viewfinder",
      objectFit: "cover",
      borderRadius: "sheet",
      background: "fill.control"
    }
  }
})
