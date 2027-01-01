import { Row, Tile } from "@paperside/ui"

/** One line of instructions, with its number. */
export const Step = (props: { number: number; title: string; note?: string | undefined; onPress?: () => void }) => (
  <Row
    title={props.title}
    note={props.note}
    color={props.onPress ? "blue" : "label"}
    icon={<Tile color="blue">{props.number}</Tile>}
    {...(props.onPress ? { onPress: props.onPress } : {})}
  />
)
