/** An icon as Picco draws it: as many rows as it has letters in each of them, and `#` is black. */
export const PixelIcon = (props: { rows: ReadonlyArray<string> }) => {
  const path = () =>
    props.rows
      .flatMap((row, y) =>
        [...row.matchAll(/#+/g)].map(({ 0: run, index }) => `M${index} ${y}h${run.length}v1H${index}Z`)
      )
      .join("")
  return (
    <svg viewBox={`0 0 ${props.rows.length} ${props.rows.length}`} aria-hidden="true">
      <path d={path()} fill="currentColor" />
    </svg>
  )
}
