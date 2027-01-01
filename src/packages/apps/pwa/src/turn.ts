/** Pages slide as they do in an iPhone app, and a book opens out of its cover and closes into it. */
import { useBeforeLeave, useLocation } from "@solidjs/router"
import { createEffect, createSignal, flush } from "solid-js"

const [moving, setMoving] = createSignal<string>()
/** The address of the book that is on its way out of its cover, or back. */
export const movingBook = moving

let running: Promise<unknown> = Promise.resolve()
/** Once the page stands still. */
export const arrival = () => running

/** The collections are one step further than the library. */
export const inTab = (path: string) => path.replace(/^\/collections/, "/books/collections")
const below = (path: string, other: string) => inTab(path).startsWith(`${inTab(other)}/`)

/**
 * A book grows out of its cover, and shrinks back into it. The browser would change its width and height, which it has
 * to lay out anew for every frame. So it has its full size all the time, and is only drawn smaller: that is left to
 * the graphics chip, which keeps pace with the screen while the app does something else.
 */
const grow = () => {
  const moves = document
    .getAnimations()
    .map(({ effect }) => effect)
    .find(
      (effect): effect is KeyframeEffect =>
        effect instanceof KeyframeEffect && effect.pseudoElement === "::view-transition-group(book)"
    )
  // Without a cover on the screen there is nothing to grow from.
  const steps = moves?.getKeyframes() ?? []
  if (steps.length < 2) return
  // They are read before the style below gives the book its full size, since the last of them tells how it looks now.
  document.documentElement.dataset["grows"] = ""
  moves?.setKeyframes(
    steps.map(({ transform, width, height }) => ({
      transform: `${transform} scale(${parseFloat(`${width}`) / innerWidth}, ${parseFloat(`${height}`) / innerHeight})`
    }))
  )
}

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
    const isBook = opens || closes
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
      delete document.documentElement.dataset["grows"]
    }
    // A page that is late simply appears without the slide.
    transition.updateCallbackDone.catch(() => {})
    transition.ready.then(
      () => void (isBook && grow()),
      () => {}
    )
    running = transition.finished.then(end, end)
  })
}
