import { sva } from "../../styled-system/css"

export const noticeStyle = sva({
  slots: ["root", "title", "text"],
  base: {
    root: {
      display: "flex",
      flexDirection: "column",
      alignItems: "center",
      paddingTop: "[18vh]",
      paddingInline: "xxl",
      paddingBottom: "xxl",
      textAlign: "center",
      "& > svg": { width: "[56px]", height: "[56px]", marginBottom: "m", strokeWidth: "1.2", color: "secondary" },
      "& > button": { marginTop: "xl" }
    },
    title: { textStyle: "title" },
    text: { textStyle: "subheadline", color: "secondary", marginTop: "xs" }
  }
})
