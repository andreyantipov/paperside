import { createSignal } from "solid-js"

export const messageOf = (error: unknown) => (error instanceof Error ? error.message : String(error))

/** Runs `work` on a press, one at a time, and keeps why it failed. */
export function createWork() {
  const [busy, setBusy] = createSignal(false)
  const [error, setError] = createSignal("")
  const start = async (work: () => Promise<unknown>) => {
    setBusy(true)
    setError("")
    try {
      await work()
      return true
    } catch (cause) {
      setError(messageOf(cause))
      return false
    } finally {
      setBusy(false)
    }
  }
  return { busy, error, start }
}
