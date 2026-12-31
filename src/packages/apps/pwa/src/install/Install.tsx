import { Group, LockIcon, Page, Row, Tile } from "@paperside/ui"
import { Show } from "solid-js"
import { isSecure, useSecureAddress } from "@pwa/picco/secure.ts"
import { Step } from "./Step.tsx"

/** On the Home Screen it is standalone. Safari on a Mac says no as well, and has nothing to install. */
export const isInSafari = () =>
  navigator.userAgent.includes("iPhone") && (navigator as { standalone?: boolean }).standalone === false

/** What Safari shows before the app is on the Home Screen, where it keeps its files and opens without Picco. */
export function Install() {
  const secureAddress = useSecureAddress()
  return (
    <Page title="Install Paperside">
      <Show when={isSecure()}>
        <Group>
          <Row title="The connection is secure" icon={<Lock />} />
        </Group>
      </Show>
      <Show when={secureAddress()}>
        <Group note="Optional. Do this first, because the icon keeps the connection that it was made with.">
          <Row title="Set Up a Secure Connection" href="/install/secure" icon={<Lock />} />
        </Group>
      </Show>
      <Group
        title="Add to Home Screen"
        note="From there, Paperside also opens without Picco, with the books that you opened or added on this iPhone."
      >
        <Step number={1} title="Open the Share menu" note="Tap ••• next to the address, then Share." />
        <Step number={2} title="Choose Add to Home Screen" note="It may be under View More." />
        <Step number={3} title="Tap Add" note="Leave Open as Web App on." />
        <Step number={4} title="Open Paperside from the Home Screen" />
      </Group>
      <Group>
        <Row title="Continue in Safari" color="blue" href="/books" />
      </Group>
    </Page>
  )
}

const Lock = () => (
  <Tile color="green">
    <LockIcon />
  </Tile>
)
