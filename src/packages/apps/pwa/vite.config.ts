import { readFileSync } from "node:fs"
import { fileURLToPath } from "node:url"
import panda from "@pandacss/dev/postcss"
import solid from "@solidjs/vite-plugin"
import { defineConfig, searchForWorkspaceRoot } from "vite"

/** The app has the version of the firmware that it comes with. */
const { version } = JSON.parse(readFileSync(`${searchForWorkspaceRoot(process.cwd())}/package.json`, "utf8"))

export default defineConfig({
  plugins: [solid()],
  define: { APP_VERSION: JSON.stringify(version) },
  resolve: { tsconfigPaths: true },
  css: { postcss: { plugins: [panda({ cwd: fileURLToPath(new URL("../../libs/ui", import.meta.url)) })] } },
  // `pnpm run app` starts an emulated Picco. The server in its firmware answers these.
  // It has to see the address in the browser, or it takes the app for another site.
  server: { proxy: { "/api": { target: "http://localhost:8138", changeOrigin: false } } },
  build: {
    target: "safari17",
    // For the license file of a release.
    license: true,
    // One file is what the server carries, so its size is no reason to split it.
    chunkSizeWarningLimit: 1000,
    // The server in the firmware carries exactly these names.
    rolldownOptions: { output: { codeSplitting: false, entryFileNames: "app.js", assetFileNames: "app[extname]" } }
  }
})
