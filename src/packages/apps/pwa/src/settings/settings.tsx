import { Dynamic } from "@solidjs/web"
import { createMemo, For, Match, refresh, Switch } from "solid-js"
import { picco, run } from "../picco/picco.ts"
import type { Setting } from "../picco/schema.ts"
import { link } from "../route.ts"
import { createWork, Group, Page, Problem } from "../ui/ui.tsx"
import { Catalogs } from "./catalogs.tsx"
import { Networks } from "./networks.tsx"

/** `page` is "" for the list of pages, "wifi", "catalogs", or a category of the reader's own settings. */
export function Settings(props: { page: string }) {
  const settings = createMemo(() => run(picco.settings))
  const categories = createMemo(() => [...new Set(settings().map((setting) => setting.category))])

  return (
    <Switch
      fallback={
        <Page title={props.page} back="/settings">
          <Group>
            <For each={settings().filter((setting) => setting.category === props.page)} keyed={(item) => item.key}>
              {(setting) => <SettingRow setting={setting()} onChange={() => refresh(settings)} />}
            </For>
          </Group>
        </Page>
      }
    >
      <Match when={props.page === ""}>
        <Page title="Settings">
          <Group>
            <PageLink page="wifi" title="Wi-Fi networks" />
            <PageLink page="catalogs" title="Book catalogs" />
          </Group>
          <Group title="On the reader">
            <For each={categories()}>{(category) => <PageLink page={category} title={category} />}</For>
          </Group>
        </Page>
      </Match>
      <Match when={props.page === "wifi"}>
        <Networks />
      </Match>
      <Match when={props.page === "catalogs"}>
        <Catalogs />
      </Match>
    </Switch>
  )
}

const PageLink = (props: { page: string; title: string }) => (
  <a class="row" href={link(`/settings/${props.page}`)}>
    <span class="name">{props.title}</span>
    <span class="more" />
  </a>
)

function SettingRow(props: { setting: Setting; onChange: () => void }) {
  const work = createWork()
  const save = async (value: number | string) => {
    await work.start(() => run(picco.changeSetting(props.setting.key, value)))
    // Also after a refusal, so that the control goes back to what the reader has.
    props.onChange()
  }
  return (
    <>
      {/* A label presses its first button, which must not happen to a stepper. */}
      <Dynamic component={props.setting.type === "value" ? "div" : "label"} class="row">
        <span class="name">{props.setting.name}</span>
        <Control setting={props.setting} busy={work.busy()} onSave={save} />
      </Dynamic>
      <Problem text={work.error()} />
    </>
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
          <input
            type="checkbox"
            role="switch"
            disabled={props.busy}
            checked={setting().value !== 0}
            onChange={(event) => props.onSave(event.currentTarget.checked ? 1 : 0)}
          />
        )}
      </Match>
      <Match when={as("enum")}>
        {(setting) => (
          <select disabled={props.busy} onChange={(event) => props.onSave(event.currentTarget.selectedIndex)}>
            <For each={setting().options} keyed={false}>
              {(option, index) => <option selected={index === setting().value}>{option()}</option>}
            </For>
          </select>
        )}
      </Match>
      <Match when={as("value")}>
        {(setting) => (
          <span class="stepper">
            <button
              aria-label="Less"
              disabled={props.busy || setting().value <= setting().min}
              onClick={() => props.onSave(Math.max(setting().min, setting().value - setting().step))}
            >
              −
            </button>
            <output>{setting().value}</output>
            <button
              aria-label="More"
              disabled={props.busy || setting().value >= setting().max}
              onClick={() => props.onSave(Math.min(setting().max, setting().value + setting().step))}
            >
              +
            </button>
          </span>
        )}
      </Match>
      <Match when={as("text")}>
        {(setting) => (
          <input
            type="text"
            autocapitalize="none"
            placeholder="Not set"
            value={setting().value}
            onChange={(event) => props.onSave(event.currentTarget.value)}
          />
        )}
      </Match>
    </Switch>
  )
}
