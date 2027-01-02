import { Group, Page, Row, Tile } from "@paperside/ui"

/**
 * What the code on Picco leads to. Safari gives the icon the address of this page, with the code in it, so the app knows
 * its Picco from the first moment on.
 */
export const Install = () => (
  <Page title="Add Paperside">
    <Group note="After that it opens without internet, and knows your Picco.">
      <Step number={1} title="Tap Share" note="It may be behind ••• next to the address." />
      <Step number={2} title="Tap Add to Home Screen" note="If it is not there, tap View More first." />
      <Step number={3} title="Tap Add" />
      <Step number={4} title="Open it from the Home Screen" />
    </Group>
  </Page>
)

const Step = (props: { number: number; title: string; note?: string }) => (
  <Row title={props.title} note={props.note} icon={<Tile color="blue">{props.number}</Tile>} />
)
