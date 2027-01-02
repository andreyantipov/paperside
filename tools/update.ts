/** Updates Picco from the app, with one press, while the connection breaks at the worst moments. */
import assert from "node:assert/strict"
import { Effect, FileSystem } from "effect"
import { apiOf, browser, press, runPicco, serveSite, shows, until } from "./browser.ts"
import { asked, breakLink, goWrong } from "./faults.ts"
import { cache } from "./project.ts"

const port = 8146
const GITHUB = "https://raw.githubusercontent.com/**"

export const testUpdate = Effect.gen(function* () {
  const files = yield* FileSystem.FileSystem
  const card = `${cache}/update/card`
  yield* files.remove(card, { recursive: true, force: true })
  yield* files.makeDirectory(card, { recursive: true })
  yield* serveSite(port)
  const address = yield* runPicco(card, port)

  const firmware = Buffer.concat([Buffer.from([0xe9]), Buffer.from(" 9.0.0")])
  const release = { version: "9.0.0", file: "paperside-9.0.0-picco.bin", size: firmware.length }
  const page = yield* Effect.flatMap(browser, (opened) =>
    Effect.promise(() => opened.newPage({ serviceWorkers: "block" }))
  )
  yield* Effect.promise(async () => {
    await breakLink(page)
    const headers = { "access-control-allow-origin": "*" }
    let online = false
    await page.route(GITHUB, (route) => {
      if (!online) return route.abort()
      const isNews = route.request().url().endsWith("/latest.json")
      return route.fulfill({ headers, body: isNews ? JSON.stringify(release) : firmware })
    })
    const version = async () => (await (await fetch(`${apiOf(port)}/status`)).json()).version

    await page.goto(address)
    await page.goto(`http://localhost:${port}/app/#/settings/update`)
    await shows(page, "0.1.0")
    await press(page, "Check for Updates")
    await shows(page, "The iPhone needs the internet")

    // The app learns of it by itself, and shows it on the tab.
    online = true
    await page.reload()
    await shows(page, "Paperside 9.0.0")
    assert.equal(await page.getByRole("img", { name: "New" }).count(), 1)

    // The first try does not reach Picco, and the answer to the last one is lost.
    await goWrong(page, [
      { ask: "^PUT /api/part", does: "breaks", times: 1 },
      { ask: "^POST /api/update", does: "loses" }
    ])
    await press(page, "Update")
    await until("Picco runs the new version", async () => (await version()) === "9.0.0")
    await shows(page, "9.0.0")
    await shows(page, "Check for Updates")
    const all = await asked(page)
    assert.equal(all.filter((one) => one.startsWith("PUT /api/part")).length, 2)
    assert.equal(all.filter((one) => one.startsWith("POST /api/update")).length, 1)
    assert.equal(await page.getByRole("img", { name: "New" }).count(), 0)
  })
  yield* Effect.log("Update: one press in the app, also with a bad connection")
}).pipe(Effect.scoped)
