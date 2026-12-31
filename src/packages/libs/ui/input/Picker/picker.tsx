import { For } from "solid-js"
import { DoneIcon } from "../../layout/Icon/icon.tsx"
import { Group, Row } from "../../layout/List/list.tsx"
import * as Primitive from "./picker.primitive.ts"
import { pickerStyle } from "./picker.style.ts"

const styles = pickerStyle()

/** A group of rows with a check mark on the chosen one. */
export const Picker = (props: {
  title: string
  options: ReadonlyArray<string>
  value: string
  onChange: (value: string) => void
}) => (
  <Primitive.Root
    aria-label={props.title}
    value={props.value}
    onValueChange={(value) => value !== null && props.onChange(value)}
  >
    <Group title={props.title}>
      <For each={props.options}>
        {(option) => (
          <Row label title={option}>
            <Primitive.Item class={styles.item} value={option}>
              <Primitive.Indicator>
                <DoneIcon />
              </Primitive.Indicator>
            </Primitive.Item>
          </Row>
        )}
      </For>
    </Group>
  </Primitive.Root>
)
