import { defineConfig } from "@pandacss/dev"
import { globalCss, theme } from "./src/theme/ios.ts"

export default defineConfig({
  // Only the preset with the conditions and the properties: every colour and size is ours.
  presets: ["@pandacss/preset-base"],
  preflight: true,
  include: ["./src/**/*.tsx"],
  outdir: "styled-system",
  theme,
  globalCss
})
