import {
  CatalogIcon,
  ControlsIcon,
  Detail,
  DisplayIcon,
  Group,
  LockIcon,
  Page,
  Row,
  Select,
  SettingsIcon,
  Stepper,
  Switch as Toggle,
  SyncIcon,
  TextField,
  TextIcon,
  Tile,
  WifiIcon
} from "@paperside/ui"
import { useParams } from "@solidjs/router"
import { createMemo, For, Match, Show, Switch } from "solid-js"
import { reader } from "@pwa/companion/settings.ts"
import { Connection } from "@pwa/companion/Connection.tsx"
import { update } from "@pwa/picco/firmware.ts"
import { isSecure } from "@pwa/picco/secure.ts"
import { near } from "@pwa/picco/presence.ts"
import type { Setting } from "@pwa/picco/schema.ts"
import { FromPicco } from "./FromPicco.tsx"

/** Shows what the iPhone knows, so it opens at once, with or without Picco. */
export function Settings() {
  const categories = createMemo(() => [...new Set(reader.settings().map((setting) => setting.category))])
  return (
    <Page title="Settings" status={<Connection />}>
      <Group>
        <Row href="/settings/update" title="Software Update" icon={<Tile color="gray" children={<SyncIcon />} />}>
          <Show when={update()}>{(release) => <Detail text={release().version} />}</Show>
        </Row>
      </Group>
      <FromPicco>
        <Group>
          <Row title="BOOX Picco" note={near() ? reader.status()?.network : undefined}>
            <Detail text={near() ? `${reader.status()?.battery}%` : "Not Connected"} />
          </Row>
        </Group>
        <Group>
          <Row href="/settings/wifi" title="Wi-Fi" icon={<Tile color="blue" children={<WifiIcon />} />} />
          <Row
            href="/settings/catalogs"
            title="Book Catalogs"
            icon={<Tile color="orange" children={<CatalogIcon />} />}
          />
          <Row href="/settings/secure" title="Secure Connection" icon={<Tile color="green" children={<LockIcon />} />}>
            <Detail text={isSecure() ? "On" : "Off"} />
          </Row>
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
      </FromPicco>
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
  const params = useParams()
  const category = () => params["category"] ?? ""
  return (
    <Page title={category()} back="/settings" status={<Connection />}>
      <FromPicco>
        <Group>
          <For each={reader.settings().filter((setting) => setting.category === category())} keyed={(item) => item.key}>
            {(setting) => (
              // A label presses its first button, which must not happen to a stepper.
              <Row title={setting().name} label={setting().type !== "value"} error={reader.refused(setting().key)}>
                <Control setting={setting()} onSave={(value) => void reader.set(setting().key, value)} />
              </Row>
            )}
          </For>
        </Group>
      </FromPicco>
    </Page>
  )
}

function Control(props: { setting: Setting; onSave: (value: number | string) => void }) {
  const as = <T extends Setting["type"]>(type: T) => {
    const setting = props.setting
    return setting.type === type ? (setting as Extract<Setting, { type: T }>) : undefined
  }
  return (
    <Switch>
      <Match when={as("toggle")}>
        {(setting) => <Toggle on={setting().value !== 0} onChange={(on) => props.onSave(on ? 1 : 0)} />}
      </Match>
      <Match when={as("enum")}>
        {(setting) => (
          <Select options={setting().options} value={setting().value} onChange={(value) => props.onSave(value)} />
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
