import { sva } from "@ui/styled-system/css"

export const promptSheetStyle = sva({
  slots: ["close", "body", "title", "text", "actions"],
  base: {
    close: { display: "flex", justifyContent: "flex-end", paddingInline: "l", paddingTop: "xs" },
    body: { display: "flex", flexDirection: "column", alignItems: "center", paddingInline: "l", textAlign: "center" },
    title: { textStyle: "title", marginTop: "xl" },
    text: { textStyle: "body", color: "label.secondary", marginTop: "xs", textWrap: "balance" },
    actions: {
      display: "flex",
      flexDirection: "column",
      gap: "xs",
      paddingInline: "l",
      paddingTop: "xl",
      paddingBottom: "l"
    }
  }
})
