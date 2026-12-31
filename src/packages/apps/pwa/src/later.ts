/** What takes a while, without holding up what shows it. */
import { type Accessor, createEffect, createSignal } from "solid-js"

/**
 * Nothing until the first answer, and the last answer until the next one. A memo with a promise would have what shows it
 * made anew, and a finger that is on it at that moment would press nothing.
 */
export const createLater = <T extends object>(ask: () => T | undefined | Promise<T | undefined>) => {
  const [answer, setAnswer] = createSignal<T>()
  createEffect(
    () => ({ asked: ask() }),
    ({ asked }) => {
      let isWanted = true
      const take = (value: T | undefined) => void (isWanted && setAnswer(() => value))
      if (asked instanceof Promise) void asked.then(take)
      else take(asked)
      return () => void (isWanted = false)
    }
  )
  return answer as Accessor<T | undefined>
}
