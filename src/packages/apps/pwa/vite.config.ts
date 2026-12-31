import { fileURLToPath } from "node:url"
import panda from "@pandacss/dev/postcss"
import solid from "@solidjs/vite-plugin"
import { defineConfig } from "vite"

export default defineConfig({
  plugins: [solid()],
  css: { postcss: { plugins: [panda({ cwd: fileURLToPath(new URL("../../libs/ui", import.meta.url)) })] } },
  // `bun run app` starts an emulated Picco. The server in its firmware answers these.
  // It has to see the address in the browser, or it takes the app for another site.
  server: { proxy: { "/api": { target: "http://localhost:8138", changeOrigin: false } } },
  build: {
    target: "safari17",
    // One file is what the server carries, so its size is no reason to split it.
    chunkSizeWarningLimit: 1000,
    // The server in the firmware carries exactly these names.
    rolldownOptions: { output: { codeSplitting: false, entryFileNames: "app.js", assetFileNames: "app[extname]" } }
  }
})
