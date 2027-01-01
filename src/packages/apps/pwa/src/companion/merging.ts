/**
 * Brings together what was changed here and on Picco since both had the same text. On Picco boxes are checked and nothing
 * else, so its lines stay where they were. Returns nothing if that is not so: then both texts have to stay.
 */
export const merge = (shared: string, ours: string, theirs: string): string | undefined => {
  if (ours === theirs) return ours
  const [before, after, here] = [shared.split("\n"), theirs.split("\n"), ours.split("\n")]
  const isCheck = (line: string, index: number) =>
    line === before[index] || withoutMark(line) === withoutMark(before[index]!)
  if (before.length !== after.length || !after.every(isCheck)) return undefined
  const result = [...here]
  after.forEach((line, index) => {
    const old = before[index]!
    if (line === old) return
    // The same line can be there several times. One that was rewritten here stays as it is.
    const nth = before.slice(0, index).filter((other) => other === old).length
    const places = here.flatMap((other, at) => (other === old ? [at] : []))
    const place = places[nth] ?? places.at(-1)
    if (place !== undefined) result[place] = line
  })
  return result.join("\n")
}

const withoutMark = (line: string) => line.replace(/^(\s*- \[)[ xX]\]/, "$1]")
