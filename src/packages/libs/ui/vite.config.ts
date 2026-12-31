import panda from "@pandacss/dev/postcss"
import solid from "@solidjs/vite-plugin"
import { defineConfig } from "vite"

/** Only for the gallery: the apps bundle the components themselves. */
export default defineConfig({
  root: "gallery",
  plugins: [solid()],
  resolve: { tsconfigPaths: true },
  css: { postcss: { plugins: [panda()] } },
  server: { port: 5174, strictPort: true }
})
