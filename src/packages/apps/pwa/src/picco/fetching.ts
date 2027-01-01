/** Gets a file of this size from the internet, and tells how much of it is here. */
export const fetchFile = async (url: string, size: number, onProgress: (part: number) => void) => {
  const reply = await fetch(url)
  if (!reply.ok || !reply.body) throw new Error("It could not be downloaded. Try again later.")
  const parts: Array<Uint8Array<ArrayBuffer>> = []
  let here = 0
  for (const reader = reply.body.getReader(); ;) {
    const { done, value } = await reader.read()
    if (done) break
    parts.push(value)
    here += value.length
    onProgress(here / size)
  }
  if (here !== size) throw new Error("It did not arrive completely. Try again.")
  return new Blob(parts)
}
