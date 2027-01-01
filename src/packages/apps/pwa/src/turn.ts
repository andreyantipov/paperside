/** Pages slide as they do in an iPhone app, and a book opens out of its cover and closes into it. */
import { useBeforeLeave, useLocation } from "@solidjs/router"
import { createEffect, createSignal, flush } from "solid-js"

const [moving, setMoving] = createSignal<string>()
/** The address of the book that is on its way out of its cover, or back. */
export const movingBook = moving

/** The collections are one step further than the library. */
export const inTab = (path: string) => path.replace(/^\/collections/, "/books/collections")
const below = (path: string, other: string) => inTab(path).startsWith(`${inTab(other)}/`)

export function useTurns() {
  const location = useLocation()
  let arrived = () => {}
  createEffect(
    () => location.pathname + location.search,
    () => arrived()
  )
  useBeforeLeave((leave) => {
    // The back gesture of the iPhone moves the page itself, and has no path here.
    if (typeof leave.to !== "string" || !document.startViewTransition) return
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return
    const from = leave.from.pathname
    const to = leave.to.split("?")[0]!
    const opens = leave.to.includes("?read")
    const closes = leave.from.query["read"] !== undefined
    const turn = opens ? "open" : closes ? "close" : below(to, from) ? "forward" : below(from, to) ? "back" : undefined
    if (!turn) return
    leave.preventDefault()
    document.documentElement.dataset["turn"] = turn
    // The cover and the open book are never named at once, or neither would move.
    if (opens) setMoving(to)
    const transition = document.startViewTransition(async () => {
      const arrival = new Promise<void>((resolve) => (arrived = resolve))
      if (opens) setMoving(undefined)
      leave.retry(true)
      await arrival
      if (!closes) return
      setMoving(from)
      flush()
    })
    const end = () => {
      setMoving(undefined)
      delete document.documentElement.dataset["turn"]
    }
    // A page that is late simply appears without the slide.
    transition.updateCallbackDone.catch(() => {})
    transition.ready.catch(() => {})
    transition.finished.then(end, end)
  })
}
