import {
  CatalogIcon,
  ControlsIcon,
  Detail,
  DisplayIcon,
  Group,
  Page,
  Row,
  Select,
  SettingsIcon,
  Stepper,
  Switch as Toggle,
  TextField,
  TextIcon,
  Tile,
  WifiIcon
} from "@paperside/ui"
import { useParams } from "@solidjs/router"
import {
  action,
  createContext,
  createMemo,
  createOptimistic,
  createSignal,
  For,
  Match,
  refresh,
  Switch,
  useContext,
  type ParentComponent
} from "solid-js"
import { picco, run } from "@pwa/picco/picco.ts"
import type { Setting } from "@pwa/picco/schema.ts"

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
        <Row
          href="/settings/catalogs"
          title="Book Catalogs"
          icon={<Tile color="orange" children={<CatalogIcon />} />}
        />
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
  const category = () => params["category"] ?? ""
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
  const [busy, setBusy] = createOptimistic(false)
  const [error, setError] = createSignal<unknown>()
  const save = action(function* (value: number | string) {
    setBusy(true)
    try {
      yield run(picco.changeSetting(props.setting.key, value))
      setError(undefined)
    } catch (cause) {
      setError(() => cause)
    }
    // Also after a refusal, so that the control goes back to what the reader has.
    props.onChange()
  })
  return (
    // A label presses its first button, which must not happen to a stepper.
    <Row title={props.setting.name} label={props.setting.type !== "value"} error={error()}>
      <Control setting={props.setting} busy={busy()} onSave={(value) => void save(value)} />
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
          <Select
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
            label={props.setting.name}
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
          <TextField placeholder="Not Set" value={setting().value} onChange={(value) => props.onSave(value)} />
        )}
      </Match>
    </Switch>
  )
}
