import { createHash } from "node:crypto"
import { readFileSync } from "node:fs"
import { fileURLToPath } from "node:url"
import panda from "@pandacss/dev/postcss"
import solid from "@solidjs/vite-plugin"
import { defineConfig, type Plugin, searchForWorkspaceRoot } from "vite"

const { version } = JSON.parse(readFileSync(`${searchForWorkspaceRoot(process.cwd())}/package.json`, "utf8"))

/**
 * The pages of a book are made in the browser, with styles, pictures and fonts of their own. Scripts are not among them:
 * only those of the app run. New firmware and other apps are on GitHub.
 */
const POLICY = [
  "default-src 'self'",
  "connect-src 'self' https://raw.githubusercontent.com",
  "style-src 'self' 'unsafe-inline' blob:",
  "img-src 'self' blob: data:",
  "font-src blob: data:",
  "media-src blob:",
  "frame-src blob:",
  "object-src 'none'"
].join("; ")

/** What only the finished app has: its policy, and the worker that keeps it on the iPhone. */
const finished: Plugin = {
  name: "finished",
  apply: "build",
  transformIndexHtml: () => [
    { tag: "meta", attrs: { "http-equiv": "Content-Security-Policy", content: POLICY }, injectTo: "head-prepend" }
  ],
  generateBundle: {
    order: "post",
    handler(_, bundle) {
      const hash = createHash("sha256")
      for (const file of Object.values(bundle)) hash.update(file.type === "chunk" ? file.code : file.source)
      const still = ["icon.png", "manifest.webmanifest"]
      for (const name of still) hash.update(readFileSync(new URL(`public/${name}`, import.meta.url)))
      const names = Object.keys(bundle).filter((name) => /\.(?:js|css)$/.test(name))
      const source = readFileSync(new URL("worker.js", import.meta.url), "utf8")
        .replace("FILES = []", `FILES = ${JSON.stringify(["./", ...names, ...still])}`)
        .replace('VERSION = ""', `VERSION = "${hash.digest("hex").slice(0, 16)}"`)
      this.emitFile({ type: "asset", fileName: "worker.js", source })
    }
  }
}

export default defineConfig({
  // The page of the project is at the root of the same site.
  base: "/app/",
  plugins: [solid(), finished],
  define: { APP_VERSION: JSON.stringify(version) },
  resolve: { tsconfigPaths: true },
  css: { postcss: { plugins: [panda({ cwd: fileURLToPath(new URL("../../libs/ui", import.meta.url)) })] } },
  // `pnpm run app` starts an emulated Picco, which has its link at the same port.
  server: { port: 8139, strictPort: true },
  build: {
    target: "safari17",
    // For the license file of a release.
    license: true,
    // All of it is kept on the iPhone, so its size is no reason to split it.
    chunkSizeWarningLimit: 1000,
    rolldownOptions: { output: { codeSplitting: false } }
  }
})
