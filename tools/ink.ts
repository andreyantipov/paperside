/** Where the ink is in a picture, and whether the icons of the iPhone app stand in the middle of their buttons. */
/// <reference lib="dom" />
import type { Page } from "playwright-core"

export type Box = { readonly left: number; readonly top: number; readonly right: number; readonly bottom: number }

/** Runs in a page. The ink in each of these parts of a picture: what differs from its first point. */
export async function inkIn({ png, parts }: { png: string; parts: ReadonlyArray<Box> }) {
  const image = new Image()
  image.src = `data:image/png;base64,${png}`
  await image.decode()
  const canvas = new OffscreenCanvas(image.width, image.height).getContext("2d")!
  canvas.drawImage(image, 0, 0)
  return parts.map(({ left, top, right, bottom }): Box | undefined => {
    const [width, height] = [right - left, bottom - top]
    const { data } = canvas.getImageData(left, top, width, height)
    const ink = { left: width, top: height, right: 0, bottom: 0 }
    for (let at = 0; at < data.length; at += 4) {
      const off = [0, 1, 2].reduce((sum, part) => sum + Math.abs(data[at + part]! - data[part]!), 0)
      if (off < 150) continue
      const [x, y] = [(at / 4) % width, Math.floor(at / 4 / width)]
      ink.left = Math.min(ink.left, x)
      ink.right = Math.max(ink.right, x + 1)
      ink.top = Math.min(ink.top, y)
      ink.bottom = Math.max(ink.bottom, y + 1)
    }
    if (ink.right === 0) return undefined
    return { left: left + ink.left, top: top + ink.top, right: left + ink.right, bottom: top + ink.bottom }
  })
}

/** Buttons of the iPhone app with nothing but an icon, whose ink is not in their middle. In points. */
export const iconsOff = async (page: Page, look: Page) => {
  const problems: Array<string> = []
  const buttons = await page.evaluate(() =>
    [...document.querySelectorAll("button, a")].flatMap((button) => {
      const { x, y, width, height } = button.getBoundingClientRect()
      const icon = button.querySelectorAll("svg").length === 1 && button.textContent.trim() === ""
      const seen = width > 8 && x >= 0 && y >= 0 && x + width <= innerWidth && y + height <= innerHeight
      const above = document.elementFromPoint(x + width / 2, y + height / 2)
      if (!icon || !seen || button.closest("[inert]") || !above || !button.contains(above)) return []
      return [{ x, y, width, height, name: button.getAttribute("aria-label") ?? "" }]
    })
  )
  const png = buttons.length > 0 ? (await page.screenshot()).toString("base64") : ""
  const scale = await page.evaluate(() => devicePixelRatio)
  const parts = buttons.map(({ x, y, width, height }) => ({
    // Without the edge of the button, and without a light on its corner.
    left: Math.ceil((x + width * 0.2) * scale),
    top: Math.ceil((y + height * 0.2) * scale),
    right: Math.floor((x + width * 0.8) * scale),
    bottom: Math.floor((y + height * 0.8) * scale)
  }))
  const inks = parts.length > 0 ? await look.evaluate(inkIn, { png, parts }) : []
  buttons.forEach(({ x, y, width, height, name }, at) => {
    const ink = inks[at]
    if (!ink) return
    const off = [
      (ink.left + ink.right) / 2 / scale - x - width / 2,
      (ink.top + ink.bottom) / 2 / scale - y - height / 2
    ]
    if (off.some((by) => Math.abs(by) > 1.25))
      problems.push(`the icon of “${name}” is ${off.map((by) => by.toFixed(1)).join(" and ")} off the middle`)
  })
  return problems
}
