import { Group, Page, Row, Tile } from "@paperside/ui"

/** On the Home Screen it is standalone. Safari on a Mac says no as well, and has nothing to install. */
export const isInSafari = () =>
  navigator.userAgent.includes("iPhone") && (navigator as { standalone?: boolean }).standalone === false

/** What Safari shows before the app is on the Home Screen, where it keeps its files and opens without Picco. */
export const Install = () => (
  <Page title="Install Paperside">
    <Group
      title="Add to Home Screen"
      note="From there, Paperside also opens without Picco, with the books that you opened or added on this iPhone."
    >
      <Row title="Open the Share menu" note="Tap ••• next to the address, then Share." icon={<Step number={1} />} />
      <Row title="Choose Add to Home Screen" note="It may be under View More." icon={<Step number={2} />} />
      <Row title="Tap Add" note="Leave Open as Web App on." icon={<Step number={3} />} />
      <Row title="Open Paperside from the Home Screen" icon={<Step number={4} />} />
    </Group>
    <Group>
      <Row title="Continue in Safari" color="blue" href="/books" />
    </Group>
  </Page>
)

const Step = (props: { number: number }) => <Tile color="blue">{props.number}</Tile>
