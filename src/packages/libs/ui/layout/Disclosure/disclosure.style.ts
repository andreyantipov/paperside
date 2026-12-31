import { sva } from "../../styled-system/css"

export const disclosureStyle = sva({
  slots: ["trigger", "title", "arrow", "panel"],
  base: {
    trigger: {
      display: "block",
      width: "100%",
      paddingInline: "16px",
      textAlign: "start",
      cursor: "pointer",
      "&:active": { background: "pressed" },
      "&[data-open] [data-arrow]": { rotate: "90deg" }
    },
    title: { display: "flex", alignItems: "center", justifyContent: "space-between", minHeight: "52px" },
    arrow: { color: "blue", transition: "rotate 0.3s token(easings.system)", "& svg": { width: "18px", strokeWidth: "2.6" } },
    panel: {
      overflow: "hidden",
      height: "var(--collapsible-panel-height)",
      transition: "height 0.35s token(easings.system)",
      "& > :first-child [data-body]": { borderTop: "0.5px solid token(colors.separator)" }
    }
  }
})
