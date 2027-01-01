import { Group, Page, Row } from "@paperside/ui"
import { Show } from "solid-js"
import { Connection } from "@pwa/companion/Connection.tsx"
import { isSecure } from "@pwa/picco/secure.ts"
import { Step } from "@pwa/Step.tsx"

/** For an app that was added before the installation went over HTTPS. */
export const Secure = () => (
  <Page title="Secure Connection" back="/settings" status={<Connection />}>
    <Show
      when={!isSecure()}
      fallback={
        <Group>
          <Row title="The connection is secure" />
        </Group>
      }
    >
      <Group note="This icon keeps its old address, which is not encrypted, so the app has to be added again.">
        <Step number={1} title="Open paperside.local in Safari" note="It shows how to install Paperside securely." />
        <Step number={2} title="Remove this icon" note="Do it after its last sync." />
      </Group>
    </Show>
  </Page>
)
