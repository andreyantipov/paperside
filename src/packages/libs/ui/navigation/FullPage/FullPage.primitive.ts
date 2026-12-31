/** How far a finger goes before it is clear what it wants, how far it pulls to close, and how fast is enough. */
const START = 8
const FAR = 120
const FAST = 0.5

export type Pull = {
  /** Also follows a finger inside of this, such as the window of a frame, which keeps its touches to itself. */
  readonly watch: (target: EventTarget) => void
  /** The page that is pulled. */
  readonly hold: (page: HTMLElement) => void
}

/** A page that follows the finger down and closes there, or springs back. */
export function createPull(onClose: () => unknown): Pull {
  let page: HTMLElement | undefined
  let start = { x: 0, y: 0, time: 0 }
  let way: "open" | "pull" | "other" = "other"
  let down = 0

  const place = (x: number, y: number) => {
    if (!page) return
    down = y
    const part = Math.min(Math.max(y, 0) / innerHeight, 1)
    page.style.transform = `translate(${x}px, ${y}px) scale(${1 - part * 0.4})`
    page.style.borderRadius = `${Math.min(y / 2, 40)}px`
  }
  const release = () => {
    if (!page) return
    const from = page.style.transform
    page.style.transform = page.style.borderRadius = ""
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return
    page.animate({ transform: [from, "none"] }, { duration: 350, easing: "cubic-bezier(0.32, 0.72, 0, 1)" })
  }

  const onStart = (event: TouchEvent) => {
    const touch = event.touches[0]!
    const selects = (event.target as Node).ownerDocument?.getSelection()?.type === "Range"
    if (way === "pull") release()
    way = event.touches.length === 1 && !selects ? "open" : "other"
    // On the screen, since a frame moves along with the page.
    start = { x: touch.screenX, y: touch.screenY, time: event.timeStamp }
  }
  const onMove = (event: TouchEvent) => {
    if (way === "other") return
    const touch = event.touches[0]!
    const x = touch.screenX - start.x
    const y = touch.screenY - start.y
    if (way === "open" && Math.hypot(x, y) >= START) way = y > Math.abs(x) ? "pull" : "other"
    if (way === "other") return
    event.preventDefault()
    event.stopImmediatePropagation()
    if (way === "pull") place(x, y)
  }
  const onEnd = (event: TouchEvent) => {
    if (way !== "pull") return
    way = "other"
    event.stopImmediatePropagation()
    const closes = event.type === "touchend" && (down > FAR || down / (event.timeStamp - start.time) > FAST)
    if (closes) onClose()
    else release()
  }

  const watch = (target: EventTarget) => {
    const first = { capture: true, passive: false }
    target.addEventListener("touchstart", onStart as EventListener, first)
    target.addEventListener("touchmove", onMove as EventListener, first)
    target.addEventListener("touchend", onEnd as EventListener, first)
    target.addEventListener("touchcancel", onEnd as EventListener, first)
  }
  return {
    watch,
    hold: (held) => {
      page = held
      watch(held)
    }
  }
}
