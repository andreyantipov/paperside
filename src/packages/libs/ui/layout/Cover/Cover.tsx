import { Show, type ParentComponent } from "solid-js"
import { CloudIcon, DotsIcon } from "@ui/layout/Icon/Icon.tsx"
import { Ring } from "@ui/status/Ring/Ring.tsx"
import { createHold } from "./Cover.primitive.ts"
import { coversStyle, coverStyle, jacketStyle } from "./Cover.style.ts"

const styles = coverStyle()

/** Books side by side, as on a shelf. */
export const Covers: ParentComponent = (props) => <section class={coversStyle().root}>{props.children}</section>

type JacketProps = {
  readonly title: string
  readonly author?: string | undefined
  /** The address of the picture. Without one the cover is drawn. */
  readonly picture?: string | undefined
  /** As small as an icon, for a row. */
  readonly small?: boolean
  /** The open book grows out of this cover, or goes back into it. */
  readonly opens?: boolean
}

const TONES = ["blue", "gray", "green", "brown", "plum"] as const
/** The same book always has the same colour. */
const toneOf = (title: string) =>
  TONES[[...title].reduce((sum, letter) => sum + letter.codePointAt(0)!, 0) % TONES.length]!

/** The front of a book. */
export const Jacket = (props: JacketProps) => {
  const drawn = () =>
    jacketStyle({ tone: toneOf(props.title), small: props.small ?? false, opens: props.opens ?? false })
  return (
    <span class={drawn().root} data-in-row={props.small ? "" : undefined}>
      <Show
        when={props.picture}
        fallback={
          <span class={drawn().drawn} aria-hidden="true">
            <Show when={!props.small}>
              <span class={drawn().name}>{props.title}</span>
              <span class={drawn().writer}>{props.author}</span>
            </Show>
          </span>
        }
      >
        {(picture) => (
          <span class={drawn().printed}>
            <img class={drawn().picture} src={picture()} alt="" draggable="false" />
          </span>
        )}
      </Show>
    </span>
  )
}

export type CoverProps = JacketProps & {
  /** How far it is read. */
  readonly note?: string | undefined
  /** It still has to come from somewhere else. */
  readonly remote?: boolean
  /** How much of it has come, from 0 to 1, while it does. */
  readonly arrived?: number | undefined
  readonly onPress: () => void
  /** Opens what else can be done with it. */
  readonly onMore: () => void
}

export const Cover = (props: CoverProps) => {
  const hold = createHold(() => props.onMore)
  return (
    <div class={styles.root}>
      <button
        class={styles.press}
        aria-label={[props.title, props.author, props.note].filter(Boolean).join(", ")}
        onClick={(event) => void (hold.ends(event) || props.onPress())}
        {...hold.handlers}
      >
        <Jacket title={props.title} author={props.author} picture={props.picture} opens={props.opens ?? false} />
      </button>
      <div class={styles.foot}>
        <span class={styles.note}>{props.note}</span>
        <Show when={props.remote}>
          <span class={styles.remote}>
            <Show when={props.arrived !== undefined} fallback={<CloudIcon />}>
              <Ring value={props.arrived ?? 0} />
            </Show>
          </span>
        </Show>
        <button class={styles.more} aria-label={`More about ${props.title}`} onClick={() => props.onMore()}>
          <DotsIcon />
        </button>
      </div>
    </div>
  )
}
