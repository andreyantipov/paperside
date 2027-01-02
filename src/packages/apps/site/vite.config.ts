import { fileURLToPath } from "node:url"
import panda from "@pandacss/dev/postcss"
import solid from "@solidjs/vite-plugin"
import { defineConfig } from "vite"

export default defineConfig({
  plugins: [solid()],
  resolve: { tsconfigPaths: true },
  css: { postcss: { plugins: [panda({ cwd: fileURLToPath(new URL("../../libs/ui", import.meta.url)) })] } },
  build: { target: "safari17", assetsInlineLimit: 0 }
})
