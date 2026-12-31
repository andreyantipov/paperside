export { Button as Remove } from "@ui-sdk/solid/button"

/** Calls `onHold` when a row is held, as iOS opens the menu of a thing. The press that follows does nothing. */
export function createHold(onHold: () => (() => void) | undefined) {
  let timer: ReturnType<typeof setTimeout> | undefined
  let held = false
  let start = { x: 0, y: 0 }
  const cancel = () => clearTimeout(timer)
  const hold = () => {
    cancel()
    if (held) return
    held = true
    onHold()?.()
  }
  return {
    /** Whether this click only ends a hold. */
    ends: (event: MouseEvent) => {
      if (held) event.preventDefault()
      return held
    },
    handlers: {
      onPointerDown: (event: PointerEvent) => {
        held = false
        start = { x: event.clientX, y: event.clientY }
        if (onHold() && event.button === 0) timer = setTimeout(hold, 500)
      },
      onPointerMove: (event: PointerEvent) => {
        if (Math.hypot(event.clientX - start.x, event.clientY - start.y) > 10) cancel()
      },
      onPointerUp: cancel,
      onPointerCancel: cancel,
      // The right button of a mouse and the menu key of a keyboard.
      onContextMenu: (event: MouseEvent) => {
        if (!onHold()) return
        event.preventDefault()
        hold()
      }
    }
  }
}
