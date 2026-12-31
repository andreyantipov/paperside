import { createMemo, createSignal, For, refresh, Show } from "solid-js"
import { fileUrl, picco, run } from "../picco/picco.ts"
import type { Entry } from "../picco/schema.ts"
import { link } from "../route.ts"
import { BookIcon, FileIcon, FolderIcon } from "../ui/icons.tsx"
import { createWork, Group, Page, Problem, Sheet } from "../ui/ui.tsx"
import { createUploads } from "./uploads.ts"

const sizeOf = (bytes: number) =>
  bytes < 1e6 ? `${Math.max(1, Math.round(bytes / 1e3))} KB` : `${(bytes / 1e6).toFixed(1)} MB`
const isBook = (name: string) => /\.(epub|xtc|xtch|txt|md)$/i.test(name)
const byName = (a: Entry, b: Entry) =>
  Number(b.folder) - Number(a.folder) || a.name.localeCompare(b.name, undefined, { numeric: true })

/** `folder` is a path without the first slash; the card itself is "". */
export function Books(props: { folder: string }) {
  const path = () => (props.folder === "" ? "" : `/${props.folder}`)
  const parent = () => `/books${path().slice(0, path().lastIndexOf("/"))}`
  const entries = createMemo(async () => [...(await run(picco.files(path() || "/")))].sort(byName))
  const reload = () => refresh(entries)
  const uploads = createUploads(reload)
  const [selected, setSelected] = createSignal<Entry>()
  const [naming, setNaming] = createSignal(false)
  const creation = createWork()
  const removal = createWork()

  const createFolder = async (name: string) => {
    if (await creation.start(() => run(picco.createFolder(`${path()}/${name}`)))) {
      setNaming(false)
      reload()
    }
  }
  const removeFolder = async () => {
    if (await removal.start(() => run(picco.removeFile(path())))) location.hash = link(parent())
  }

  return (
    <Page
      title={props.folder.split("/").pop() || "Books"}
      back={props.folder === "" ? undefined : parent()}
      action={
        <label class="add">
          Add
          <input
            type="file"
            multiple
            onChange={(event) => {
              uploads.add([...(event.currentTarget.files ?? [])], path())
              event.currentTarget.value = ""
            }}
          />
        </label>
      }
    >
      <Show when={uploads.uploads.length > 0}>
        <Group title="Sending">
          <For each={uploads.uploads}>
            {(upload) => (
              <div class="row upload">
                <span class="name">{upload.name}</span>
                <Show
                  when={upload.error}
                  fallback={<progress aria-label={upload.name} value={upload.progress} />}
                >
                  <Problem text={upload.error} />
                  <button onClick={() => uploads.start(upload.id, upload.exists)}>
                    {upload.exists ? "Replace" : "Try again"}
                  </button>
                  <button onClick={() => uploads.dismiss(upload.id)}>Skip</button>
                </Show>
              </div>
            )}
          </For>
        </Group>
      </Show>

      <Show when={entries().length > 0} fallback={<p class="notice">Nothing here yet. Tap Add to send a book.</p>}>
        <Group>
          <For each={entries()}>
            {(entry) =>
              entry.folder ? (
                <a class="row" href={link(`/books${path()}/${entry.name}`)}>
                  <FolderIcon />
                  <span class="name">{entry.name}</span>
                  <span class="more" />
                </a>
              ) : (
                <button class="row" onClick={() => setSelected(entry)}>
                  {isBook(entry.name) ? <BookIcon /> : <FileIcon />}
                  <span class="name">{entry.name}</span>
                  <span class="detail">{sizeOf(entry.size)}</span>
                </button>
              )
            }
          </For>
        </Group>
      </Show>

      <Group>
        <button class="row action" onClick={() => setNaming(true)}>
          New folder
        </button>
        <Show when={props.folder !== "" && entries().length === 0}>
          <button class="row action danger" disabled={removal.busy()} onClick={removeFolder}>
            Delete this folder
          </button>
        </Show>
      </Group>
      <Problem text={removal.error()} />

      <Show when={selected()} keyed>
        {(entry) => (
          <FileSheet
            entry={entry}
            folder={path()}
            onClose={() => setSelected(undefined)}
            onChange={() => {
              setSelected(undefined)
              reload()
            }}
          />
        )}
      </Show>
      <Show when={naming()}>
        <Sheet title="New folder" onClose={() => setNaming(false)}>
          <NameForm initial="" submit="Create" busy={creation.busy()} error={creation.error()} onSubmit={createFolder} />
        </Sheet>
      </Show>
    </Page>
  )
}

function FileSheet(props: { entry: Entry; folder: string; onClose: () => void; onChange: () => void }) {
  const path = () => `${props.folder}/${props.entry.name}`
  const [renaming, setRenaming] = createSignal(false)
  const [deleting, setDeleting] = createSignal(false)
  const work = createWork()

  const rename = async (name: string) => {
    if (await work.start(() => run(picco.move(path(), `${props.folder}/${name}`)))) props.onChange()
  }
  const remove = async () => {
    if (await work.start(() => run(picco.removeFile(path())))) props.onChange()
  }

  return (
    <Sheet title={props.entry.name} onClose={() => props.onClose()}>
      <Show
        when={renaming()}
        fallback={
          <>
            <Show
              when={deleting()}
              fallback={
                <div class="group">
                  <a class="row action" href={fileUrl(path())} download={props.entry.name}>
                    Save to this iPhone
                  </a>
                  <button class="row action" onClick={() => setRenaming(true)}>
                    Rename
                  </button>
                  <button class="row action danger" onClick={() => setDeleting(true)}>
                    Delete
                  </button>
                </div>
              }
            >
              <p>The file will be gone from the reader.</p>
              <button class="wide danger" disabled={work.busy()} onClick={remove}>
                Delete
              </button>
            </Show>
            <Problem text={work.error()} />
          </>
        }
      >
        <NameForm
          initial={props.entry.name}
          submit="Rename"
          busy={work.busy()}
          error={work.error()}
          onSubmit={rename}
        />
      </Show>
    </Sheet>
  )
}

function NameForm(props: {
  initial: string
  submit: string
  busy: boolean
  error: string
  onSubmit: (name: string) => void
}) {
  const [name, setName] = createSignal(() => props.initial)
  return (
    <form
      onSubmit={(event) => {
        event.preventDefault()
        props.onSubmit(name().trim())
      }}
    >
      <input aria-label="Name" required value={name()} onInput={(event) => setName(event.currentTarget.value)} />
      <Problem text={props.error} />
      <button class="wide main" disabled={props.busy || name().trim() === ""}>
        {props.submit}
      </button>
    </form>
  )
}
