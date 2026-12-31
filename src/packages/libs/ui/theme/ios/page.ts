/** What holds for the whole page, and how one page follows another. */
import { defineGlobalStyles } from "@pandacss/dev"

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

  "::view-transition-group(root)": { animationDuration: "0s" },
  "::view-transition-old(root), ::view-transition-new(root)": { mixBlendMode: "normal" },
  "::view-transition-old(tabs)": { display: "none" },
  "::view-transition-new(tabs)": { animation: "none" },

  // A book grows out of its cover, which swings open, and shrinks back under it.
  "::view-transition-group(book)": {
    zIndex: "1",
    animationDuration: "0.55s",
    animationTimingFunction: "token(easings.system)"
  },
  "::view-transition-old(book), ::view-transition-new(book)": {
    height: "100%",
    objectFit: "cover",
    objectPosition: "top",
    overflow: "clip",
    borderRadius: "cover",
    mixBlendMode: "normal",
    animation: "none",
    transformOrigin: "left"
  },
  "html[data-turn=open]::view-transition-old(book)": { animation: slide("openCover"), objectFit: "fill", zIndex: "1" },
  "html[data-turn=close]::view-transition-new(book)": {
    animation: slide("closeCover"),
    objectFit: "fill",
    zIndex: "1"
  },
  // Without a cover on the screen it comes from below and goes back there.
  "html[data-turn=open]::view-transition-new(book):only-child": { animation: slide("fromBelow"), objectFit: "cover" },
  "html[data-turn=close]::view-transition-old(book):only-child": { animation: slide("toBelow"), objectFit: "cover" },

  // A page comes in from the right and goes back to the right, over the one below it.
  "html[data-turn=forward]::view-transition-new(root)": { animation: slide("fromRight") },
  "html[data-turn=forward]::view-transition-old(root)": { animation: slide("toLeft") },
  "html[data-turn=back]::view-transition-new(root)": { animation: slide("fromLeft") },
  "html[data-turn=back]::view-transition-old(root)": { animation: slide("toRight"), zIndex: "1" }
})
