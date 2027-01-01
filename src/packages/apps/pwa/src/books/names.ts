import { library } from "@pwa/companion/library.ts"

/** The path for a name that somebody has typed, if the card can have it in this folder. */
export const pathFor = (folder: string, name: string) => {
  if (/^\.|[\\/:*?"<>|]|\.$/.test(name.trim())) throw new Error("This name cannot be used.")
  return `${folder}/${name.trim()}`
}
export const freePathFor = (folder: string, name: string) => {
  const path = pathFor(folder, name)
  if (library.has(path)) throw new Error("This name is taken.")
  return path
}
