/** The material of everything that floats above a page. */
import { css } from "../../styled-system/css"

export const glass = css.raw({
  background: "glass",
  backdropFilter: "blur(24px) saturate(180%)",
  boxShadow: "inset 0 0 0 0.5px token(colors.glassEdge), token(shadows.glass)"
})

const button = css.raw({
  display: "grid",
  placeItems: "center",
  flex: "none",
  width: "44px",
  height: "44px",
  borderRadius: "full",
  color: "label",
  cursor: "pointer",
  transition: "scale 0.25s token(easings.system), opacity 0.2s",
  _active: { scale: "1.12" },
  _disabled: { opacity: "0.4" }
})
export const roundButton = css(glass, button)
export const confirmButton = css(glass, button, { color: "#fff", background: "blue" })
