/** What holds for the whole page, and how one page follows another. */
import { defineGlobalStyles } from "@pandacss/dev"

const settle = "settle 0.45s token(easings.system) both"
const slide = (name: string) => `${name} 0.42s token(easings.system) both`

export const globalCss = defineGlobalStyles({
  // Not `dvh`: with it, a page opened from the Home Screen was higher than the screen and scrolled for nothing.
  html: {
    height: "100%",
    fontFamily: "system",
    fontSize: "17px",
    color: "label.primary",
    background: "background.page",
    colorScheme: "light dark",
    WebkitTextSizeAdjust: "100%",
    WebkitTapHighlightColor: "transparent",
    WebkitFontSmoothing: "antialiased",
    // Scrolls, but is not made larger with two fingers: it is an app, and its text follows the settings of the iPhone.
    touchAction: "pan-x pan-y",
    // The size of the text that is chosen in the settings of the iPhone.
    "@supports (-webkit-touch-callout: none)": { font: "-apple-system-body" }
  },
  // As in an app of iOS, only the text in a field can be selected.
  body: {
    textStyle: "body",
    display: "flex",
    flexDirection: "column",
    minHeight: "100%",
    overflowX: "clip",
    userSelect: "none"
  },
  "input, textarea": { userSelect: "text" },
  "a, button, label, [role=menuitem]": { WebkitTouchCallout: "none", touchAction: "manipulation" },
  ":focus-visible": { outline: "3px solid token(colors.tint.blue)", outlineOffset: "2px" },

  "::view-transition-group(root), ::view-transition-group(tabs)": { animationDuration: "0s" },
  "::view-transition-old(root), ::view-transition-new(root)": { mixBlendMode: "normal" },
  "::view-transition-old(tabs)": { display: "none" },
  "::view-transition-new(tabs)": { animation: "none" },

  // A book grows out of its cover, which fades as it does, and shrinks back into it. It is laid out in its full size all
  // the time and only drawn smaller, by the app in `turn.ts`.
  "::view-transition-group(book)": {
    zIndex: "1",
    transformOrigin: "0 0",
    animationDuration: "0.45s",
    animationTimingFunction: "token(easings.system)"
  },
  "html[data-grows]::view-transition-group(book)": { width: "100% !important", height: "100% !important" },
  "::view-transition-old(book), ::view-transition-new(book)": {
    width: "100%",
    height: "100%",
    objectFit: "fill",
    mixBlendMode: "normal",
    animation: settle
  },
  "::view-transition-image-pair(book)": { overflow: "hidden", borderRadius: "token(radii.tile)", animation: settle },
  // The cover keeps its shape.
  "html[data-turn=open]::view-transition-old(book)": {
    height: "auto",
    transformOrigin: "50% 0",
    animation: `vanish 0.2s 0.06s linear both, ${settle}`,
    zIndex: "1"
  },
  "html[data-turn=close]::view-transition-new(book)": {
    height: "auto",
    transformOrigin: "50% 0",
    animation: `appear 0.12s linear both, ${settle}`,
    zIndex: "1"
  },
  // Without a cover on the screen it comes from below and goes back there.
  "html[data-turn=open]::view-transition-new(book):only-child": { animation: slide("fromBelow") },
  "html[data-turn=close]::view-transition-old(book):only-child": { animation: slide("toBelow") },

  // A page comes in from the right and goes back to the right, over the one below it.
  "html[data-turn=forward]::view-transition-new(root)": { animation: slide("fromRight") },
  "html[data-turn=forward]::view-transition-old(root)": { animation: slide("toLeft") },
  "html[data-turn=back]::view-transition-new(root)": { animation: slide("fromLeft") },
  "html[data-turn=back]::view-transition-old(root)": { animation: slide("toRight"), zIndex: "1" }
})
