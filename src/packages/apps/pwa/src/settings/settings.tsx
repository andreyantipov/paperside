import { useParams } from "@solidjs/router"
import { createContext, createMemo, For, Match, refresh, Switch, useContext, type ParentComponent } from "solid-js"
import { picco, run } from "../picco/picco.ts"
import type { Setting } from "../picco/schema.ts"
import { Choice, field, Stepper, Switch as Toggle } from "../ui/controls.tsx"
import { CatalogIcon, ControlsIcon, DisplayIcon, SettingsIcon, TextIcon, Tile, WifiIcon } from "../ui/icons.tsx"
import { Detail, Group, Row } from "../ui/list.tsx"
import { Page } from "../ui/page.tsx"
import { createWork } from "../ui/work.ts"

const Context = createContext<{ settings: () => ReadonlyArray<Setting>; reload: () => void }>()

/** Keeps the settings of the reader while its pages change. */
export const ReaderSettings: ParentComponent = (props) => {
  const settings = createMemo(() => run(picco.settings))
  return <Context value={{ settings, reload: () => refresh(settings) }}>{props.children}</Context>
}

export function Settings() {
  const { settings } = useContext(Context)
  const status = createMemo(() => run(picco.status))
  const categories = createMemo(() => [...new Set(settings().map((setting) => setting.category))])
  return (
    <Page title="Settings">
      <Group>
        <Row title="BOOX Picco" note={status().network}>
          <Detail text={`${status().battery}%`} />
        </Row>
      </Group>
      <Group>
        <Row href="/settings/wifi" title="Wi-Fi" icon={<Tile color="blue" children={<WifiIcon />} />} />
        <Row href="/settings/catalogs" title="Book Catalogs" icon={<Tile color="orange" children={<CatalogIcon />} />} />
      </Group>
      <Group>
        <For each={categories()}>
          {(category) => (
            <Row
              href={`/settings/reader/${encodeURIComponent(category)}`}
              title={category}
              icon={<CategoryTile name={category} />}
            />
          )}
        </For>
      </Group>
    </Page>
  )
}

const CategoryTile = (props: { name: string }) => (
  <Switch fallback={<Tile color="gray" children={<SettingsIcon />} />}>
    <Match when={props.name === "Display"}>
      <Tile color="blue" children={<DisplayIcon />} />
    </Match>
    <Match when={props.name === "Reader"}>
      <Tile color="indigo" children={<TextIcon />} />
    </Match>
    <Match when={props.name === "Controls"}>
      <Tile color="green" children={<ControlsIcon />} />
    </Match>
  </Switch>
)

/** One category of the reader's own settings. */
export function Category() {
  const { settings, reload } = useContext(Context)
  const params = useParams()
  const category = () => decodeURIComponent(params["category"] ?? "")
  return (
    <Page title={category()} back="/settings">
      <Group>
        <For each={settings().filter((setting) => setting.category === category())} keyed={(item) => item.key}>
          {(setting) => <SettingRow setting={setting()} onChange={reload} />}
        </For>
      </Group>
    </Page>
  )
}

function SettingRow(props: { setting: Setting; onChange: () => void }) {
  const work = createWork()
  const save = async (value: number | string) => {
    await work.start(() => run(picco.changeSetting(props.setting.key, value)))
    // Also after a refusal, so that the control goes back to what the reader has.
    props.onChange()
  }
  return (
    // A label presses its first button, which must not happen to a stepper.
    <Row title={props.setting.name} label={props.setting.type !== "value"} error={work.error()}>
      <Control setting={props.setting} busy={work.busy()} onSave={save} />
    </Row>
  )
}

function Control(props: { setting: Setting; busy: boolean; onSave: (value: number | string) => void }) {
  const as = <T extends Setting["type"]>(type: T) => {
    const setting = props.setting
    return setting.type === type ? (setting as Extract<Setting, { type: T }>) : undefined
  }
  return (
    <Switch>
      <Match when={as("toggle")}>
        {(setting) => (
          <Toggle on={setting().value !== 0} disabled={props.busy} onChange={(on) => props.onSave(on ? 1 : 0)} />
        )}
      </Match>
      <Match when={as("enum")}>
        {(setting) => (
          <Choice
            options={setting().options}
            value={setting().value}
            disabled={props.busy}
            onChange={(value) => props.onSave(value)}
          />
        )}
      </Match>
      <Match when={as("value")}>
        {(setting) => (
          <Stepper
            value={setting().value}
            min={setting().min}
            max={setting().max}
            step={setting().step}
            disabled={props.busy}
            onChange={(value) => props.onSave(value)}
          />
        )}
      </Match>
      <Match when={as("text")}>
        {(setting) => (
          <input
            class={field}
            type="text"
            autocapitalize="none"
            placeholder="Not Set"
            value={setting().value}
            onChange={(event) => props.onSave(event.currentTarget.value)}
          />
        )}
      </Match>
    </Switch>
  )
}
