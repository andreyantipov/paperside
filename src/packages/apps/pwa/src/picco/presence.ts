/** Whether Picco is near. Every question to it finds out; until one fails it is taken to be. */
import { createSignal } from "solid-js"

const [away, setAway] = createSignal(false)
export { away }
export const meet = (answers: boolean) => void setAway(!answers)
