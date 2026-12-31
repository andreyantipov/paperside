/**
 * Counts the characters of a chapter as CrossPoint does in lib/Epub/Epub/VisibleTextUtils.h, so that a number
 * means the same place on Picco and on the iPhone, whatever the size of the text.
 */
const HIDDEN = /^(?:head|style|script|title|rp)$/i
const PAIR = /[\uD800-\uDBFF][\uDC00-\uDFFF]/g
const lengthOf = (text: string) => text.replace(PAIR, "_").length

function* textsOf(document: Document) {
  const { SHOW_ELEMENT, SHOW_TEXT, SHOW_CDATA_SECTION, FILTER_ACCEPT, FILTER_REJECT, FILTER_SKIP } = NodeFilter
  const walker = document.createTreeWalker(document.body, SHOW_ELEMENT | SHOW_TEXT | SHOW_CDATA_SECTION, (node) =>
    node.nodeType !== Node.ELEMENT_NODE
      ? FILTER_ACCEPT
      : HIDDEN.test((node as Element).localName)
        ? FILTER_REJECT
        : FILTER_SKIP
  )
  for (let node = walker.nextNode(); node; node = walker.nextNode()) yield node as Text
}

/** How many characters come before this point of the chapter. */
export function offsetOf(document: Document, node: Node, at: number) {
  const point = document.createRange()
  point.setStart(node, at)
  let count = 0
  for (const text of textsOf(document)) {
    if (text === node) return count + lengthOf(text.data.slice(0, at))
    if (point.comparePoint(text, 0) >= 0) break
    count += lengthOf(text.data)
  }
  return count
}

export const lengthOfChapter = (document: Document) =>
  textsOf(document).reduce((count, text) => count + lengthOf(text.data), 0)

/** The first letter from this offset on. A space has no place on a page of its own. */
export function letterAt(document: Document, offset: number) {
  let left = offset
  for (const text of textsOf(document)) {
    const length = lengthOf(text.data)
    if (left < length) {
      const start = [...text.data].slice(0, left).join("").length
      const spaces = text.data.slice(start).search(/\S/)
      if (spaces >= 0) {
        const range = document.createRange()
        range.setStart(text, start + spaces)
        range.setEnd(text, start + spaces + 1)
        return range
      }
      left = 0
    } else {
      left -= length
    }
  }
  return null
}
