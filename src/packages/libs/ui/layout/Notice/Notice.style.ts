import { sva } from "@ui/styled-system/css"

export const noticeStyle = sva({
  slots: ["root", "title", "text"],
  base: {
    root: {
      display: "flex",
      flexDirection: "column",
      alignItems: "center",
      paddingTop: "middle",
      paddingInline: "xxl",
      paddingBottom: "xxl",
      textAlign: "center",
      "& > svg": {
        width: "symbol",
        height: "symbol",
        marginBottom: "m",
        strokeWidth: "thin",
        color: "label.secondary"
      },
      "& > button": { marginTop: "xl" }
    },
    title: { textStyle: "title" },
    text: { textStyle: "subheadline", color: "label.secondary", marginTop: "xs" }
  }
})
