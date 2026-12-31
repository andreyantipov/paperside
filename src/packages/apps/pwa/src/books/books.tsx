import { useNavigate, useParams } from "@solidjs/router"
import { createMemo, createSignal, For, refresh, Show } from "solid-js"
import { css } from "../../styled-system/css"
import { fileUrl, picco, run } from "../picco/picco.ts"
import type { Entry } from "../picco/schema.ts"
import { ConfirmDelete } from "../ui/confirm.tsx"
import {
  BookIcon,
  BooksIcon,
  DeleteIcon,
  FileIcon,
  FolderIcon,
  NewFolderIcon,
  PlusIcon,
  RenameIcon,
  SaveIcon,
  SendIcon,
  Tile
} from "../ui/icons.tsx"
import { Detail, Group, Row } from "../ui/list.tsx"
import { BarMenu } from "../ui/menu.tsx"
import { capsuleButton, Notice, Page } from "../ui/page.tsx"
import { FormSheet, Sheet } from "../ui/sheet.tsx"
import { createUploads, type Upload } from "./uploads.ts"

const sizeOf = (bytes: number) =>
  bytes < 1e6 ? `${Math.max(1, Math.round(bytes / 1e3))} KB` : `${(bytes / 1e6).toFixed(1)} MB`
const isBook = (name: string) => /\.(epub|xtc|xtch|txt|md)$/i.test(name)
const byName = (a: Entry, b: Entry) =>
  Number(b.folder) - Number(a.folder) || a.name.localeCompare(b.name, undefined, { numeric: true })
const pageOf = (path: string) => `/books${path.split("/").map(encodeURIComponent).join("/")}`

/** The files of one folder. The card itself is "", and a folder in it is "/Name". */
export function Books() {
  const params = useParams()
  const navigate = useNavigate()
  const path = createMemo(() => (params["folder"] ? `/${decodeURIComponent(params["folder"])}` : ""))
  const parent = () => pageOf(path().slice(0, path().lastIndexOf("/")))
  const entries = createMemo(async () => [...(await run(picco.files(path() || "/")))].sort(byName))
  const reload = () => refresh(entries)
  const uploads = createUploads(reload)
  const [selected, setSelected] = createSignal<Entry>()
  const [open, setOpen] = createSignal<"file" | "rename" | "delete" | "folder" | "delete folder">()
  const close = () => setOpen(undefined)
  const file = () => `${path()}/${selected()?.name}`
  let picker!: HTMLInputElement

  return (
    <Page
      title={path().split("/").pop() || "Books"}
      back={path() === "" ? undefined : parent()}
      action={
        <BarMenu
          label="Add"
          icon={<PlusIcon />}
          items={[
            { title: "Send Books", icon: SendIcon, onSelect: () => picker.click() },
            { title: "New Folder", icon: NewFolderIcon, onSelect: () => setOpen("folder") }
          ]}
        />
      }
    >
      <input
        ref={picker}
        type="file"
        multiple
        hidden
        aria-label="Books to send"
        onChange={(event) => {
          uploads.add([...(event.currentTarget.files ?? [])], path())
          event.currentTarget.value = ""
        }}
      />
      <Show when={uploads.uploads.length > 0}>
        <Group title="Sending">
          <For each={uploads.uploads}>
            {(upload) => (
              <UploadRow
                upload={upload}
                onStart={() => uploads.start(upload.id, upload.exists)}
                onDismiss={() => uploads.dismiss(upload.id)}
              />
            )}
          </For>
        </Group>
      </Show>

      <Show
        when={entries().length > 0}
        fallback={
          <Show
            when={path() !== ""}
            fallback={<Notice icon={<BooksIcon />} title="No Books" text="Tap + to send books to Picco." />}
          >
            <Notice icon={<FolderIcon />} title="Empty Folder" text="Tap + to send books to this folder.">
              <button class={capsuleButton} onClick={() => setOpen("delete folder")}>
                Delete Folder
              </button>
            </Notice>
          </Show>
        }
      >
        <Group>
          <For each={entries()}>
            {(entry) =>
              entry.folder ? (
                <Row href={pageOf(`${path()}/${entry.name}`)} title={entry.name} icon={<FileTile entry={entry} />} />
              ) : (
                <Row
                  title={entry.name}
                  icon={<FileTile entry={entry} />}
                  onClick={() => {
                    setSelected(entry)
                    setOpen("file")
                  }}
                >
                  <Detail text={sizeOf(entry.size)} />
                </Row>
              )
            }
          </For>
        </Group>
      </Show>

      <Sheet title={selected()?.name ?? ""} open={open() === "file"} onClose={close}>
        <Group>
          <Row title="Save to iPhone" icon={<SaveIcon />} color="blue" href={fileUrl(file())} download={selected()?.name ?? ""} />
          <Row title="Rename" icon={<RenameIcon />} color="blue" onClick={() => setOpen("rename")} />
        </Group>
        <Group>
          <Row title="Delete" icon={<DeleteIcon />} color="red" onClick={() => setOpen("delete")} />
        </Group>
      </Sheet>
      <FormSheet
        title="Rename"
        fields={[{ name: "name", label: "Name", required: true, value: selected()?.name ?? "" }]}
        open={open() === "rename"}
        onClose={close}
        onSubmit={({ name }) => run(picco.move(file(), `${path()}/${name.trim()}`)).then(reload)}
      />
      <ConfirmDelete
        title={`Delete “${selected()?.name}”?`}
        text="It will be gone from Picco."
        open={open() === "delete"}
        onClose={close}
        onConfirm={() => run(picco.removeFile(file())).then(reload)}
      />
      <FormSheet
        title="New Folder"
        fields={[{ name: "name", label: "Name", required: true }]}
        open={open() === "folder"}
        onClose={close}
        onSubmit={({ name }) => run(picco.createFolder(`${path()}/${name.trim()}`)).then(reload)}
      />
      <ConfirmDelete
        title="Delete this folder?"
        text="It is empty, so no books will be lost."
        open={open() === "delete folder"}
        onClose={close}
        onConfirm={() => run(picco.removeFile(path())).then(() => navigate(parent()))}
      />
    </Page>
  )
}

const FileTile = (props: { entry: Entry }) => (
  <Tile color={props.entry.folder ? "blue" : isBook(props.entry.name) ? "orange" : "gray"}>
    {props.entry.folder ? <FolderIcon /> : isBook(props.entry.name) ? <BookIcon /> : <FileIcon />}
  </Tile>
)

const smallButton = css({
  flex: "none",
  minHeight: "34px",
  paddingInline: "14px",
  borderRadius: "full",
  textStyle: "subheadline",
  color: "blue",
  background: "fill",
  cursor: "pointer",
  _active: { opacity: "0.6" }
})

const UploadRow = (props: { upload: Upload; onStart: () => void; onDismiss: () => void }) => (
  <Row title={props.upload.name} error={props.upload.error}>
    <Show
      when={props.upload.error}
      fallback={
        <progress
          aria-label={props.upload.name}
          value={props.upload.progress}
          class={css({
            appearance: "none",
            flex: "none",
            width: "30%",
            height: "6px",
            borderRadius: "full",
            background: "track",
            overflow: "hidden",
            "&::-webkit-progress-bar": { background: "track" },
            "&::-webkit-progress-value": { background: "blue", borderRadius: "full" }
          })}
        />
      }
    >
      <button class={smallButton} onClick={() => props.onStart()}>
        {props.upload.exists ? "Replace" : "Try Again"}
      </button>
      <button class={smallButton} onClick={() => props.onDismiss()}>
        Skip
      </button>
    </Show>
  </Row>
)
