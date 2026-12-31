import { sva } from "../../styled-system/css"

// Not `_active`: the router marks links to the pages above the open one with `data-active`.
export const buttonStyle = sva({
  slots: ["root"],
  base: {
    root: {
      display: "inline-grid",
      placeItems: "center",
      flex: "none",
      borderRadius: "full",
      cursor: "pointer",
      _disabled: { opacity: "0.4" }
    }
  },
  variants: {
    kind: {
      /** A round one of glass, for the bar of a page or a sheet. */
      round: {
        root: {
          layerStyle: "glass",
          width: "touch",
          height: "touch",
          color: "label",
          transition: "[scale 0.25s token(easings.system), opacity 0.2s]",
          "&:active": { scale: "[1.12]" }
        }
      },
      confirm: {
        root: {
          width: "touch",
          height: "touch",
          color: "onColor",
          background: "blue",
          boxShadow: "glass",
          transition: "[scale 0.25s token(easings.system), opacity 0.2s]",
          "&:active": { scale: "[1.12]" }
        }
      },
      large: {
        root: {
          minHeight: "row",
          paddingInline: "xl",
          textStyle: "headline",
          color: "blue",
          background: "fill",
          "&:active": { opacity: "0.6" }
        }
      },
      small: {
        root: {
          minHeight: "field",
          paddingInline: "l",
          textStyle: "subheadline",
          color: "blue",
          background: "fill",
          "&:active": { opacity: "0.6" }
        }
      }
    },
    color: { label: { root: { color: "label" } }, red: { root: { color: "red" } } }
  },
  defaultVariants: { kind: "large" }
})
