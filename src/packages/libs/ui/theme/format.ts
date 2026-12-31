/** How the values of a theme are written for Panda. Knows no theme. */

/** After the setting of the system. */
export const mode = (light: string, dark: string) => ({ value: { base: light, _osDark: dark } })

export const px = <Name extends string>(points: Record<Name, number>) =>
  Object.fromEntries(Object.entries<number>(points).map(([name, value]) => [name, { value: `${value}px` }])) as Record<
    Name,
    { value: string }
  >

type Text = { readonly size: number; readonly line: number; readonly weight: number; readonly spacing: number }

/** Text that grows with the size chosen on the phone, where `body` points are one `rem`. */
export const textIn =
  (body: number) =>
  ({ size, line, weight, spacing }: Text) => ({
    value: {
      fontSize: `${size / body}rem`,
      lineHeight: `${line / body}rem`,
      fontWeight: `${weight}`,
      letterSpacing: `${spacing}px`
    }
  })

type Property = "transition" | "strokeWidth" | "gridTemplateColumns"
type Styles = { readonly [Name in Property]?: string }
type Token = (path: string) => string | undefined

/** A property that takes only these names. `{easings.system}` in a value stands for the token of that name. */
export const named = <Name extends string>(property: Property, values: Record<Name, string>) => ({
  values: Object.keys(values) as Array<Name>,
  transform: (name: Name, { token }: { token: Token }): Styles => ({
    [property]: values[name].replaceAll(/\{(.+?)\}/g, (_, path) => token(path) ?? "")
  })
})

/** The property `pose`: how a component stands in a state, compared to how it was drawn. */
export const poses = <Name extends string, Pose>(values: Record<Name, Pose>) => ({
  className: "pose",
  values: Object.keys(values) as Array<Name>,
  transform: (name: Name) => values[name]
})
