/** Whether Picco is near. Every question to it finds out. */
import { createSignal } from "solid-js"

const [answers, setAnswers] = createSignal<boolean>()
/** Until a question fails, it is taken to be there. */
export const away = () => answers() === false
/** It has answered. */
export const near = () => answers() === true
export const meet = (isThere: boolean) => void setAnswers(isThere)
