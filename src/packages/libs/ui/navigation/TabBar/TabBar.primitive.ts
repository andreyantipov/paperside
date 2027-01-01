const FLOW = 650
const STEPS = 40

/** How far something on a spring has come after some seconds, from 0 to 1 and a little beyond. */
const spring = (time: number, speed: number, damping: number) => {
  const swing = speed * Math.sqrt(1 - damping ** 2)
  const rest = Math.exp(-damping * speed * time)
  return 1 - rest * (Math.cos(swing * time) + ((damping * speed) / swing) * Math.sin(swing * time))
}

/** Every moment of the way, as whole keyframes: Safari moves them smoothly also while the next page is being made. */
const moments = (frame: (front: number, back: number) => Keyframe, end: Keyframe) =>
  Array.from({ length: STEPS + 1 }, (_, step) => {
    if (step === STEPS) return end
    const time = ((step / STEPS) * FLOW) / 1000
    // The front leaves at once and spills over. The back is held, and follows.
    return frame(spring(time, 23, 0.6), spring(time, 13, 0.72))
  })

/** What the drop may come closer to the edge of the bar than where it rests, and still be inside of it. */
const ROOM = 3

/** A drop that flows over by `distance`, to where it is without a transform. At the edge it spills no further than it. */
const flow = (distance: number, width: number, isAtEdge: boolean) =>
  moments(
    (ahead, back) => {
      const front = isAtEdge ? Math.min(ahead, 1 + ROOM / Math.abs(distance)) : ahead
      const middle = distance * (1 - (front + back) / 2)
      const stretch = Math.max(1 + (Math.abs(distance) * (front - back)) / width, 0.8)
      return { transform: `translateX(${middle}px) scale(${stretch}, ${1 / Math.sqrt(stretch)})` }
    },
    { transform: "none" }
  )

/** On its way a drop is no even pill: it has a long nose and a blunt back. `lean` is how much, and to the right above 0. */
const shape = (lean: number, height: number) => {
  const nose = (height / 2) * (1 + Math.min(Math.abs(lean), 0.6) * 1.2)
  const back = (height / 2) * (1 - Math.min(Math.abs(lean), 0.6) * 0.6)
  const [left, right] = lean < 0 ? [nose, back] : [back, nose]
  return `${left}px ${right}px ${right}px ${left}px / 50%`
}

/** Glass gives way at the edge, but less and less: however far the finger goes, never more than `most`. */
const give = (over: number, most: number) => Math.sign(over) * most * (1 - 1 / (Math.abs(over) / (most * 3) + 1))
/** The bar when the drop in it presses `spill` pixels over its edge: its other end stays, and this one flows out. */
const bulge = (spill: number, width: number, height: number) => ({
  transform: `translateX(${spill / 2}px) scale(${1 + Math.abs(spill) / width}, ${1 - Math.abs(spill) / width / 3})`,
  borderRadius: shape((spill / width) * 5, height)
})

/** The glass under the open tab. It flows to another one like a drop, and can be taken there by a finger. */
export function createLens(current: () => number) {
  let bar!: HTMLElement
  let lens!: HTMLElement
  let drag: { x: number; from: number; last: number; time: number } | undefined
  let dragged = false
  /** How far the finger has pulled the bar over its edge. */
  let spill = 0
  /** The tab that a finger has brought the glass to, before the page knows. */
  let taken: number | undefined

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
    if (index < 0 || matchMedia("(prefers-reduced-motion: reduce)").matches) return pull(0)
    const distance = before - middle()
    if (Math.abs(distance) <= 1 && !spill) return
    const isAtEdge = index === 0 || index === tabs().length - 1
    lens.animate(flow(distance, width(), isAtEdge), FLOW)
    // Apart from the way itself, which is left to the graphics chip.
    const lean = (front: number, back: number) => (-distance * (front - back)) / width()
    lens.animate(
      moments((front, back) => ({ borderRadius: shape(lean(front, back), lens.offsetHeight) }), {
        borderRadius: shape(0, lens.offsetHeight)
      }),
      FLOW
    )
    // What arrives at the edge makes the bar flow out, and is never seen outside of it.
    const from = spill
    pull(0)
    settle((front) => from * (1 - front) - (isAtEdge ? Math.max(front - 1, 0) * distance : 0))
  }
  const pull = (over: number) => {
    spill = over
    Object.assign(
      bar.style,
      over ? bulge(over, bar.offsetWidth, bar.offsetHeight) : { transform: "", borderRadius: "" }
    )
  }
  /** The bar on its way back, when it bulges by this much. */
  const settle = (over: (front: number) => number) => {
    const { offsetWidth, offsetHeight } = bar
    const still = { ...bulge(0, offsetWidth, offsetHeight), transform: "none" }
    bar.animate(
      moments((front) => bulge(over(front), offsetWidth, offsetHeight), still),
      FLOW
    )
  }
  const end = () => {
    if (!drag) return
    drag = undefined
    delete bar.dataset["held"]
    if (!dragged) return
    const index = Math.round(Number.parseFloat(lens.style.translate) / width())
    delete lens.dataset["dragged"]
    lens.style.scale = ""
    lens.style.borderRadius = ""
    flowTo(index)
    if (index === current()) return
    taken = index
    tabs()[index]?.click()
  }

  return {
    bar: (element: HTMLElement) => (bar = element),
    lens: (element: HTMLElement) => (lens = element),
    move: (index: number, before: number | undefined) => {
      if (before === undefined || before < 0) rest(index)
      else if (index !== taken) flowTo(index)
      taken = undefined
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
        const last = (tabs().length - 1) * width()
        pull(give(x - Math.min(Math.max(x, 0), last), width() / 6))
        // The faster it goes, the longer and flatter it gets. At the edge its nose grows towards it.
        const speed = (event.clientX - drag.last) / Math.max(event.timeStamp - drag.time, 1)
        const stretch = Math.min(Math.abs(speed) * 0.15, 0.25)
        // It grows on both sides, and stays inside of the bar.
        const grown = Math.max(((0.1 + stretch) * width()) / 2 - ROOM, 0)
        lens.style.translate = `${Math.min(Math.max(x, grown), last - grown)}px 0`
        lens.style.scale = `${1.1 + stretch} ${1.1 - stretch / 2}`
        lens.style.borderRadius = shape(spill ? (spill / width()) * 3 : Math.sign(speed) * stretch, lens.offsetHeight)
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
