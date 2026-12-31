/** What was saved under this name, if it can still be read: an older app may have written it. */
export const recall = <T>(key: string, read: (text: string) => T): T | undefined => {
  try {
    const text = localStorage.getItem(key)
    return text === null ? undefined : read(text)
  } catch {
    return undefined
  }
}
