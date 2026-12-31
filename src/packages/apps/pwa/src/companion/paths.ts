/** Names on the card. The card itself is "", and what is in it begins with "/". */
export const nameOf = (path: string) => path.slice(path.lastIndexOf("/") + 1)
export const folderOf = (path: string) => path.slice(0, path.lastIndexOf("/"))
export const canRead = (path: string) => path.toLowerCase().endsWith(".epub")

export const formats = [".epub", ".xtc", ".xtch", ".txt", ".md"]
/** The same as in the library of Picco: a card also has fonts, pictures and music, and texts that belong to them. */
const NO_BOOKS = /^\/((fonts|dictionaries|plugins|sleep|sleep-overlay)\/|(my clippings|crash_report)\.txt$)/i
export const isBook = (path: string) =>
  !NO_BOOKS.test(path) && formats.some((format) => path.toLowerCase().endsWith(format))

/** The thing itself, and what is in it if it is a folder. */
export const isWithin = (path: string, folder: string) => path === folder || path.startsWith(`${folder}/`)
export const moved = (path: string, from: string, to: string) => `${to}${path.slice(from.length)}`
