/** Whether Picco is near. Every question to it finds out. */
import { createSignal } from "solid-js"

const [answers, setAnswers] = createSignal<boolean>()
/** Until a question fails, it is taken to be there. */
export const away = () => answers() === false
/** It has answered. */
export const near = () => answers() === true

let missed = 0
/** One answer that is lost on the way is no reason to say that it is gone. */
export const meet = (isThere: boolean) => {
  missed = isThere ? 0 : missed + 1
  if (isThere || missed > 1 || answers() === undefined) setAnswers(isThere)
}
/** Somebody has asked for it and waits, so they hear at once that it is not there. */
export const miss = () => void setAnswers(false)
