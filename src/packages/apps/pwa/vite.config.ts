import { fileURLToPath } from "node:url"
import panda from "@pandacss/dev/postcss"
import solid from "@solidjs/vite-plugin"
import { defineConfig } from "vite"

export default defineConfig({
  plugins: [solid()],
  css: { postcss: { plugins: [panda({ cwd: fileURLToPath(new URL("../../libs/ui", import.meta.url)) })] } },
  // `bun run app` starts the server that answers these, with a folder in place of the card.
  // It has to see the address in the browser, or it takes the app for another site.
  server: { proxy: { "/api": { target: "http://localhost:8138", changeOrigin: false } } },
  build: {
    target: "safari17",
    // The server in the firmware carries exactly these names.
    rolldownOptions: { output: { codeSplitting: false, entryFileNames: "app.js", assetFileNames: "app[extname]" } }
  }
})
