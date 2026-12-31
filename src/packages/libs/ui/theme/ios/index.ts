/** The look of the current iOS, light and dark after the system. */
import { colors } from "./colors.ts"
import { animations, easings, keyframes, pose, transition } from "./motion.ts"
import { aspectRatios, gridTemplateColumns, radii, sizes, spacing } from "./sizes.ts"
import { borders, floatingShadows, layerStyles, opacity, shadows } from "./surfaces.ts"
import { fonts, fontWeights, strokeWidth, textStyles } from "./text.ts"

export { globalCss } from "./page.ts"

export const theme = {
  tokens: { animations, aspectRatios, borders, easings, fonts, fontWeights, opacity, radii, shadows, sizes, spacing },
  semanticTokens: { colors, shadows: floatingShadows },
  layerStyles,
  textStyles,
  keyframes
}

/** What the look needs besides tokens. A component says which one it is, and never how it is done. */
export const utilities = { gridTemplateColumns, pose, strokeWidth, transition }
