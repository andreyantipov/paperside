const FLOW = 650
const STEPS = 40

/** How far something on a spring has come after some seconds, from 0 to 1 and a little beyond. */
const spring = (time: number, speed: number, damping: number) => {
  const swing = speed * Math.sqrt(1 - damping ** 2)
  const rest = Math.exp(-damping * speed * time)
  return 1 - rest * (Math.cos(swing * time) + ((damping * speed) / swing) * Math.sin(swing * time))
}

/**
 * A drop that flows over by `distance`, to where it is without a transform: its front leaves at once, its back is held
 * and follows. Whole keyframes, because Safari moves them smoothly also while the next page is being made.
 */
const flow = (distance: number, width: number): Array<Keyframe> =>
  Array.from({ length: STEPS + 1 }, (_, step) => {
    if (step === STEPS) return { transform: "none" }
    const time = ((step / STEPS) * FLOW) / 1000
    const front = spring(time, 24, 0.8)
    const back = spring(time, 13, 0.72)
    const middle = distance * (1 - (front + back) / 2)
    const stretch = Math.max(1 + (Math.abs(distance) * (front - back)) / width, 0.8)
    return { transform: `translateX(${middle}px) scale(${stretch}, ${1 / Math.sqrt(stretch)})` }
  })

/** The glass under the open tab. It flows to another one like a drop, and can be taken there by a finger. */
export function createLens(current: () => number) {
  let bar!: HTMLElement
  let lens!: HTMLElement
  let drag: { x: number; from: number; last: number; time: number } | undefined
  let dragged = false

  const tabs = () => [...bar.querySelectorAll("a")]
  const width = () => lens.offsetWidth
  const rest = (index: number) => {
    lens.style.visibility = index < 0 ? "hidden" : ""
    if (index >= 0) lens.style.translate = `${index * 100}% 0`
  }
  const middle = () => {
    const { left, width } = lens.getBoundingClientRect()
    return left + width / 2
  }
  /** From wherever it is now, also in the middle of an earlier way. */
  const flowTo = (index: number) => {
    const before = middle()
    for (const animation of lens.getAnimations()) if (!(animation instanceof CSSTransition)) animation.cancel()
    rest(index)
    if (index < 0 || matchMedia("(prefers-reduced-motion: reduce)").matches) return
    const distance = before - middle()
    if (Math.abs(distance) > 1) lens.animate(flow(distance, width()), FLOW)
  }
  const end = () => {
    if (!drag) return
    drag = undefined
    delete bar.dataset["held"]
    if (!dragged) return
    const index = Math.round(Number.parseFloat(lens.style.translate) / width())
    delete lens.dataset["dragged"]
    lens.style.scale = ""
    flowTo(index)
    if (index !== current()) tabs()[index]?.click()
  }

  return {
    bar: (element: HTMLElement) => (bar = element),
    lens: (element: HTMLElement) => (lens = element),
    move: (index: number, before: number | undefined) => {
      if (before === undefined || before < 0) rest(index)
      else flowTo(index)
    },
    handlers: {
      onPointerDown: (event: PointerEvent) => {
        if (event.button !== 0 || !event.isPrimary) return
        dragged = false
        bar.dataset["held"] = ""
        drag = { x: event.clientX, from: Math.max(current(), 0) * width(), last: event.clientX, time: event.timeStamp }
      },
      onPointerMove: (event: PointerEvent) => {
        if (!drag) return
        if (!dragged) {
          if (Math.abs(event.clientX - drag.x) < 6) return
          dragged = true
          lens.dataset["dragged"] = ""
          // Not before, or a press would no longer reach the tab.
          bar.setPointerCapture(event.pointerId)
        }
        const x = drag.from + event.clientX - drag.x
        lens.style.translate = `${Math.min(Math.max(x, 0), (tabs().length - 1) * width())}px 0`
        // The faster it goes, the longer and flatter it gets.
        const speed = Math.abs(event.clientX - drag.last) / Math.max(event.timeStamp - drag.time, 1)
        const stretch = Math.min(speed * 0.15, 0.25)
        lens.style.scale = `${1.1 + stretch} ${1.1 - stretch / 2}`
        drag = { ...drag, last: event.clientX, time: event.timeStamp }
      },
      onPointerUp: end,
      onPointerCancel: end,
      // The click that ends a drag is not a press.
      onClick: (event: MouseEvent) => {
        if (dragged && event.isTrusted) event.preventDefault()
      }
    }
  }
}
