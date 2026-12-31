import { sva } from "../../styled-system/css"

export const groupStyle = sva({
  slots: ["root", "title", "rows", "note"],
  base: {
    root: { marginInline: "16px", marginBottom: "28px" },
    title: { textStyle: "headline", color: "secondary", padding: "0 16px 8px" },
    rows: {
      borderRadius: "group",
      background: "card",
      overflow: "hidden",
      "[role=dialog] &": { background: "sheetCard" },
      // A line between two rows starts where the text does.
      "& > :not(:first-child) [data-body]": { borderTop: "0.5px solid token(colors.separator)" }
    },
    note: { textStyle: "footnote", color: "secondary", padding: "8px 16px 0" }
  }
})

export const rowStyle = sva({
  slots: ["root", "body", "title", "note", "more", "problem"],
  base: {
    root: {
      display: "flex",
      alignItems: "center",
      gap: "14px",
      width: "100%",
      paddingLeft: "16px",
      textAlign: "start"
    },
    body: {
      display: "flex",
      alignItems: "center",
      flex: "1",
      gap: "12px",
      minWidth: "0",
      minHeight: "52px",
      paddingBlock: "8px",
      marginRight: "16px"
    },
    title: { flex: "1 1 40%", minWidth: "0", overflowWrap: "anywhere" },
    note: { display: "block", textStyle: "footnote", color: "secondary" },
    more: { color: "tertiary", marginRight: "-6px", "& svg": { width: "18px", strokeWidth: "2.6" } },
    problem: { textStyle: "footnote", color: "red", padding: "0 16px 10px" }
  },
  variants: {
    press: {
      true: { root: { cursor: "pointer", "&:active": { background: "pressed" }, _disabled: { opacity: "0.4" } } }
    },
    color: { label: {}, blue: { root: { color: "blue" } }, red: { root: { color: "red" } } }
  }
})

export const detailStyle = sva({
  slots: ["root"],
  base: { root: { color: "secondary", whiteSpace: "nowrap" } }
})

export const removableStyle = sva({
  slots: ["root", "row", "remove"],
  base: {
    root: {
      display: "flex",
      overflowX: "auto",
      scrollSnapType: "x mandatory",
      overscrollBehaviorX: "contain",
      scrollbarWidth: "none"
    },
    row: { flex: "none", width: "100%", scrollSnapAlign: "start" },
    remove: {
      flex: "none",
      paddingInline: "22px",
      color: "#fff",
      background: "red",
      cursor: "pointer",
      scrollSnapAlign: "end"
    }
  }
})
