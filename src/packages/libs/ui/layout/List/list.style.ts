import { sva } from "../../styled-system/css"

export const groupStyle = sva({
  slots: ["root", "title", "rows", "note"],
  base: {
    root: { marginInline: "l", marginBottom: "xxl" },
    title: { textStyle: "headline", color: "secondary", paddingInline: "l", paddingBottom: "s" },
    rows: {
      borderRadius: "group",
      background: "card",
      overflow: "hidden",
      "[role=dialog] &": { background: "sheetCard" },
      // A line between two rows starts where the text does.
      "& > :not(:first-child) [data-body]": { borderTop: "0.5px solid token(colors.separator)" }
    },
    note: { textStyle: "footnote", color: "secondary", paddingInline: "l", paddingTop: "s" }
  }
})

export const rowStyle = sva({
  slots: ["root", "body", "title", "note", "more", "problem"],
  base: {
    root: {
      display: "flex",
      alignItems: "center",
      gap: "m",
      width: "full",
      paddingLeft: "l",
      textAlign: "start",
      // The group cuts off what is outside of the row.
      _focusVisible: { outlineOffset: "[-3px]", borderRadius: "group" }
    },
    body: {
      display: "flex",
      alignItems: "center",
      flex: "1",
      gap: "m",
      minWidth: "0",
      minHeight: "row",
      paddingBlock: "s",
      marginRight: "l"
    },
    title: { flex: "[1 1 40%]", minWidth: "0", overflowWrap: "anywhere" },
    note: { display: "block", textStyle: "footnote", color: "secondary" },
    more: { color: "tertiary", marginRight: "-xs", "& svg": { width: "iconM", strokeWidth: "2.6" } },
    problem: { textStyle: "footnote", color: "red", paddingInline: "l", paddingBottom: "m" }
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
      scrollSnapType: "[x mandatory]",
      overscrollBehaviorX: "contain",
      scrollbarWidth: "none"
    },
    row: { flex: "none", width: "full", scrollSnapAlign: "start" },
    remove: {
      flex: "none",
      paddingInline: "xl",
      color: "onColor",
      background: "red",
      cursor: "pointer",
      scrollSnapAlign: "end"
    }
  }
})
