import solid from "@solidjs/vite-plugin"
import { defineConfig } from "vite"

export default defineConfig({
  plugins: [solid()],
  // `bun run app` starts the server that answers these, with a folder in place of the card.
  server: { proxy: { "/api": "http://localhost:8138" } },
  build: {
    target: "safari17",
    // The server in the firmware carries exactly these names.
    rolldownOptions: { output: { codeSplitting: false, entryFileNames: "app.js", assetFileNames: "app[extname]" } }
  }
})
