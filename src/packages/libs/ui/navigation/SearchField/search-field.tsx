import { SearchIcon } from "../../layout/Icon/icon.tsx"
import * as Primitive from "./search-field.primitive.ts"
import { searchFieldStyle } from "./search-field.style.ts"

const styles = searchFieldStyle()

export const SearchField = (props: { placeholder?: string; value: string; onInput: (value: string) => void }) => (
  <label class={styles.root}>
    <SearchIcon />
    <Primitive.Root
      class={styles.field}
      type="search"
      aria-label={props.placeholder ?? "Search"}
      placeholder={props.placeholder ?? "Search"}
      value={props.value}
      autocomplete="off"
      enterkeyhint="search"
      onInput={(event) => props.onInput(event.currentTarget.value)}
    />
  </label>
)
