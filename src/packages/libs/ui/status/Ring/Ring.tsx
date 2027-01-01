import { ringStyle } from "./Ring.style.ts"

/** How much has come, in the place of an icon or around a round button. `value` goes from 0 to 1. */
export const Ring = (props: { value: number; around?: boolean }) => {
  const styles = () => ringStyle({ around: props.around ?? false })
  const radius = () => (props.around ? 11 : 8)
  return (
    <svg class={styles().root} viewBox="0 0 24 24" aria-hidden="true">
      <circle class={styles().track} cx="12" cy="12" r={radius()} />
      <circle
        class={styles().value}
        cx="12"
        cy="12"
        r={radius()}
        pathLength="1"
        stroke-dasharray={`${props.value} 1`}
      />
    </svg>
  )
}
