/** Files on their way to the reader. They go one after another, since the reader takes one at a time. */
import { createStore } from "solid-js"
import { picco, PiccoError, run } from "../picco/picco.ts"
import { messageOf } from "@paperside/ui"

export interface Upload {
  readonly id: number
  readonly name: string
  progress: number
  error: string
  exists: boolean
}

export function createUploads(onArrival: () => void) {
  const [uploads, setUploads] = createStore<Array<Upload>>([])
  const waiting = new Map<number, { file: File; path: string }>()
  let nextId = 0
  let queue = Promise.resolve()

  const update = (id: number, values: Partial<Upload>) =>
    setUploads((all) => {
      const upload = all.find((item) => item.id === id)
      if (upload) Object.assign(upload, values)
    })
  const dismiss = (id: number) => {
    waiting.delete(id)
    setUploads((all) => all.filter((item) => item.id !== id))
  }

  const send = async (id: number, replace: boolean) => {
    const item = waiting.get(id)
    if (!item) return
    try {
      await run(picco.upload(item.file, item.path, replace, (progress) => update(id, { progress })))
      dismiss(id)
      onArrival()
    } catch (error) {
      const exists = error instanceof PiccoError && error.status === 409 && !replace
      update(id, { error: messageOf(error), exists })
    }
  }
  const start = (id: number, replace: boolean) => {
    update(id, { error: "", exists: false, progress: 0 })
    queue = queue.then(() => send(id, replace))
  }

  const add = (files: Iterable<File>, folder: string) => {
    for (const file of files) {
      const id = nextId++
      waiting.set(id, { file, path: `${folder}/${file.name}` })
      setUploads((all) => {
        all.push({ id, name: file.name, progress: 0, error: "", exists: false })
      })
      start(id, false)
    }
  }
  return { uploads, add, start, dismiss }
}
