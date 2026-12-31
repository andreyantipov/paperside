/** Picco answers one question at a time. What takes long would make the others look unanswered, so they wait here. */
let last: Promise<unknown> = Promise.resolve()

export const inTurn = <T>(work: () => Promise<T>): Promise<T> => {
  const result = last.then(work)
  last = result.catch(() => {})
  return result
}
