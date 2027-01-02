/** What the two have exchanged. */
import { Detail, Group, Page, Row } from "@paperside/ui"
import { sync } from "@pwa/companion/companion.ts"
import { askToConnect, Connection } from "@pwa/companion/Connection.tsx"
import { booksHere } from "@pwa/companion/library.ts"
import { near } from "@pwa/picco/presence.ts"

const time = new Intl.DateTimeFormat(undefined, { dateStyle: "short", timeStyle: "short" })

export const Status = () => (
  <Page title="Sync" back="/settings" action={<Connection />}>
    <Group>
      <Row title="Picco" {...(near() ? {} : { onPress: askToConnect })}>
        <Detail text={near() ? "Connected" : "Not Connected"} />
      </Row>
      <Row title="Books on This iPhone">
        <Detail text={booksHere()} />
      </Row>
      <Row title="Last Sync">
        <Detail text={sync.last() ? time.format(sync.last()) : "Never"} />
      </Row>
    </Group>
  </Page>
)
