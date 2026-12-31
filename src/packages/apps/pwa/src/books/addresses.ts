/** Where the books are in the app. A book closes into the page that it was opened from. */
export const LIBRARY = "/books"
export const COLLECTIONS = "/collections"

export const addressOf = (page: typeof LIBRARY | typeof COLLECTIONS, path: string) =>
  `${page}${path.split("/").map(encodeURIComponent).join("/")}`
