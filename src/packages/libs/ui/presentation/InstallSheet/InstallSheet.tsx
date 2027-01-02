import { Show } from "solid-js"
import { AddIcon, ContentsIcon, DotsIcon, ShareIcon } from "@ui/layout/Icon/Icon.tsx"
import { Group, Row } from "@ui/layout/List/List.tsx"
import { Tile } from "@ui/layout/Tile/Tile.tsx"
import { PromptSheet } from "@ui/presentation/PromptSheet/PromptSheet.tsx"
import type { SheetController } from "@ui/presentation/Sheet/Sheet.tsx"
import { installSheetStyle } from "./InstallSheet.style.ts"

const styles = installSheetStyle()

/** Safari on an iPhone. There an app is a page until it is on the Home Screen, and only the person can put it there. */
export const isInSafari =
  navigator.userAgent.includes("iPhone") && (navigator as { standalone?: boolean }).standalone === false

/** Since iOS 27 the menu of a page is at the other end of its address. */
const isMenuFirst = Number(/Version\/(\d+)/.exec(navigator.userAgent)?.[1]) >= 27

/** How an app gets from Safari onto the Home Screen, with the signs that Safari has. */
export const InstallSheet = (props: {
  controller: SheetController
  name: string
  /** Its picture on the Home Screen. */
  icon: string
}) => (
  <PromptSheet
    controller={props.controller}
    picture={<img class={styles.icon} src={props.icon} alt="" />}
    title={`Install ${props.name}`}
  >
    <div class={styles.steps}>
      <Group>
        <Row
          title="Tap the menu"
          note={isMenuFirst ? "Left of the address" : "Right of the address"}
          icon={
            <Tile color="gray">
              <Show when={isMenuFirst} fallback={<DotsIcon />}>
                <ContentsIcon />
              </Show>
            </Tile>
          }
        />
        <Row title="Tap Share" icon={<Tile color="gray" children={<ShareIcon />} />} />
        <Row
          title="Tap Add to Home Screen"
          note="Under View More"
          icon={<Tile color="gray" children={<AddIcon />} />}
        />
      </Group>
    </div>
  </PromptSheet>
)
