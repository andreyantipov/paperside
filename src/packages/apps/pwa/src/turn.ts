/** Pages slide as they do in an iPhone app: deeper ones in from the right, and back out to the right. */
import { useBeforeLeave, useLocation } from "@solidjs/router"
import { createEffect } from "solid-js"

const below = (path: string, other: string) => path.startsWith(`${other}/`)

export function useTurns() {
  const location = useLocation()
  let arrived = () => {}
  createEffect(
    () => location.pathname,
    () => arrived()
  )
  useBeforeLeave((leave) => {
    // The back gesture of the iPhone moves the page itself, and has no path here.
    if (typeof leave.to !== "string" || !document.startViewTransition) return
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return
    const from = leave.from.pathname
    const to = leave.to.split("?")[0]!
    const turn = below(to, from) ? "forward" : below(from, to) ? "back" : undefined
    if (!turn) return
    leave.preventDefault()
    document.documentElement.dataset["turn"] = turn
    const transition = document.startViewTransition(async () => {
      const arrival = new Promise<void>((resolve) => (arrived = resolve))
      leave.retry(true)
      await arrival
    })
    const end = () => delete document.documentElement.dataset["turn"]
    // A page that is late simply appears without the slide.
    transition.updateCallbackDone.catch(() => {})
    transition.ready.catch(() => {})
    transition.finished.then(end, end)
  })
}
