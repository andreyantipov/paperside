/** The glass under the open tab. It springs to another one, and can be taken there by a finger. */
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
  const wobble = () => {
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return
    lens.animate({ scale: ["1", "1.2 0.88", "0.94 1.06", "1.02 0.98", "1"] }, { duration: 550, easing: "ease-out" })
  }
  const end = () => {
    if (!drag) return
    drag = undefined
    delete bar.dataset["held"]
    if (!dragged) return
    const index = Math.round(Number.parseFloat(lens.style.translate) / width())
    delete lens.dataset["dragged"]
    lens.style.scale = ""
    rest(index)
    if (index !== current()) tabs()[index]?.click()
  }

  return {
    bar: (element: HTMLElement) => (bar = element),
    lens: (element: HTMLElement) => (lens = element),
    move: (index: number, before: number | undefined) => {
      rest(index)
      if (before !== undefined && before !== index) wobble()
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
