/** Lines that can be checked. A text has them as `- [ ] Milk`, and the iPhone shows a circle, as its own notes do. */
import type { Writing } from "@paperside/ui"

const OPEN = "○ "
const DONE = "◉ "
const START = /^\s*[○◉] ?/

export const shownOf = (text: string) =>
  text.replace(/^(\s*)- \[ \] ?/gm, `$1${OPEN}`).replace(/^(\s*)- \[[xX]\] ?/gm, `$1${DONE}`)
export const textOf = (shown: string) => shown.replace(/^(\s*)○ ?/gm, "$1- [ ] ").replace(/^(\s*)◉ ?/gm, "$1- [x] ")

const lineAt = ({ text, at }: Writing) => {
  const start = at === 0 ? 0 : text.lastIndexOf("\n", at - 1) + 1
  const end = text.indexOf("\n", at)
  return { start, line: text.slice(start, end < 0 ? text.length : end) }
}

/** Gives the line with the cursor a circle, or takes it away. */
export const toggleItem = (now: Writing): Writing => {
  const { start, line } = lineAt(now)
  const had = START.exec(line)?.[0].length ?? 0
  const mark = had > 0 ? "" : OPEN
  return {
    text: now.text.slice(0, start) + mark + now.text.slice(start + had),
    at: Math.max(start, now.at - had + mark.length)
  }
}

/** Checks the line whose circle was touched. */
export const check = (now: Writing): Writing | undefined => {
  const { start, line } = lineAt(now)
  const circle = line.search(/[○◉]/)
  if (!START.test(line) || now.at > start + circle + 1) return undefined
  const mark = line[circle] === "○" ? "◉" : "○"
  return {
    text: now.text.slice(0, start + circle) + mark + now.text.slice(start + circle + 1),
    at: start + line.length
  }
}

/** The line after one with a circle has one as well. An empty one ends the list. */
export const nextItem = (now: Writing): Writing | undefined => {
  const { start, line } = lineAt(now)
  const had = START.exec(line)?.[0].length ?? 0
  if (had === 0 || now.at < start + had) return undefined
  if (line.slice(had).trim() === "") return toggleItem(now)
  return { text: `${now.text.slice(0, now.at)}\n${OPEN}${now.text.slice(now.at)}`, at: now.at + 1 + OPEN.length }
}
