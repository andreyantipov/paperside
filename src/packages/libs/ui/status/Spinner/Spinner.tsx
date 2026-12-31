import { spinnerStyle } from "./Spinner.style.ts"

const styles = spinnerStyle()

export const Spinner = () => (
  <div class={styles.root} role="status" aria-label="Loading">
    <span class={styles.ring} />
  </div>
)
