import { createMemo, Errored, Loading, Show } from "solid-js"
import { Books } from "./books/books.tsx"
import { picco, run } from "./picco/picco.ts"
import { link, within } from "./route.ts"
import { Settings } from "./settings/settings.tsx"
import { BookIcon, SettingsIcon } from "./ui/icons.tsx"

export function App() {
  const settingsPage = createMemo(() => within("/settings"))
  return (
    <>
      <Reader />
      <Show when={settingsPage() !== undefined} fallback={<Books folder={within("/books") ?? ""} />}>
        <Settings page={settingsPage() ?? ""} />
      </Show>
      <nav>
        <a href={link("/books")} aria-current={settingsPage() === undefined ? "page" : undefined}>
          <BookIcon />
          Books
        </a>
        <a href={link("/settings")} aria-current={settingsPage() === undefined ? undefined : "page"}>
          <SettingsIcon />
          Settings
        </a>
      </nav>
    </>
  )
}

/** One quiet line about the reader itself. */
function Reader() {
  const status = createMemo(() => run(picco.status))
  return (
    <Errored fallback={<p class="reader">Picco is not connected</p>}>
      <Loading fallback={<p class="reader">Connecting…</p>}>
        <p class="reader">
          Picco · {status().battery}% · {status().network}
        </p>
      </Loading>
    </Errored>
  )
}
