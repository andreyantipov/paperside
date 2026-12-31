import { sva } from "../../styled-system/css"

export const noticeStyle = sva({
  slots: ["root", "title", "text"],
  base: {
    root: {
      display: "flex",
      flexDirection: "column",
      alignItems: "center",
      padding: "18vh 32px 32px",
      textAlign: "center",
      "& > svg": { width: "56px", height: "56px", marginBottom: "12px", strokeWidth: "1.2", color: "secondary" },
      "& > button": { marginTop: "20px" }
    },
    title: { textStyle: "title" },
    text: { textStyle: "subheadline", color: "secondary", marginTop: "4px" }
  }
})
