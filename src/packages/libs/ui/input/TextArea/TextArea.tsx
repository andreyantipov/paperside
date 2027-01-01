import { createEffect } from "solid-js"
import * as Primitive from "./TextArea.primitive.ts"
import { textAreaStyle } from "./TextArea.style.ts"

const styles = textAreaStyle()

/** What somebody has written, and where the cursor is in it. */
export type Writing = { readonly text: string; readonly at: number }

/** A text of any length, which grows with what is written. `value` can change while somebody writes in it. */
export const TextArea = (props: {
  label: string
  value: string
  placeholder: string
  onChange: (text: string) => void
  /** What the return key does, if it does more than begin a line. */
  onReturn?: (now: Writing) => Writing | undefined
  /** What a touch does, if it does more than move the cursor. */
  onPress?: (now: Writing) => Writing | undefined
  /** Changes the text from outside, where the cursor is. */
  ref?: (change: (edit: (now: Writing) => Writing) => void) => void
}) => {
  let area!: HTMLTextAreaElement
  let wasWriting = false
  const put = ({ text, at }: Writing) => {
    area.value = text
    area.setSelectionRange(at, at)
  }
  const now = (): Writing => ({ text: area.value, at: area.selectionStart })
  const edit = (change: (now: Writing) => Writing | undefined) => {
    const next = change(now())
    if (!next) return false
    put(next)
    area.dispatchEvent(new InputEvent("input", { bubbles: true }))
    return true
  }
  createEffect(
    () => props.value,
    (value) => {
      if (value !== area.value) put({ text: value, at: Math.min(area.selectionStart, value.length) })
    }
  )
  return (
    <Primitive.Root
      ref={(element: HTMLTextAreaElement) => {
        area = element
        props.ref?.((change) => {
          area.focus()
          edit(change)
        })
      }}
      class={styles.root}
      aria-label={props.label}
      placeholder={props.placeholder}
      defaultValue={props.value}
      autoResize
      onInput={(event: InputEvent & { currentTarget: HTMLTextAreaElement }) =>
        props.onChange(event.currentTarget.value)
      }
      onPointerDown={() => void (wasWriting = document.activeElement === area)}
      onClick={() => {
        if (area.selectionStart !== area.selectionEnd || !edit((writing) => props.onPress?.(writing))) return
        // Nobody wanted to write, so the keyboard stays away.
        if (!wasWriting) area.blur()
      }}
      onKeyDown={(event: KeyboardEvent) => {
        if (event.key !== "Enter" || event.isComposing || area.selectionStart !== area.selectionEnd) return
        if (edit((writing) => props.onReturn?.(writing))) event.preventDefault()
      }}
    />
  )
}
