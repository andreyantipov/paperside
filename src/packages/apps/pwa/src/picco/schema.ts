/** What the server in src/cargo/webserver says about the reader. */
import { Schema } from "effect"

export const Status = Schema.Struct({
  version: Schema.String,
  battery: Schema.Number,
  network: Schema.String,
  /** The one that is read on it, or was last. */
  book: Schema.String,
  /** Its address with HTTPS. */
  secure: Schema.NullOr(Schema.String),
  /** Whether this iPhone is in the network that Picco has opened. */
  direct: Schema.optional(Schema.Boolean)
})

export const Entry = Schema.Struct({ name: Schema.String, size: Schema.Number, folder: Schema.Boolean })
export type Entry = typeof Entry.Type

/** Where the reading of a book stopped. The offset counts the characters of the chapter before the page. */
export const Place = Schema.Struct({
  chapter: Schema.Number,
  offset: Schema.NullOr(Schema.Number),
  part: Schema.Number
})
export type Place = typeof Place.Type

/** Everything that is on the card of Picco, whose name tells it from another card. */
export const Library = Schema.Struct({
  card: Schema.String,
  entries: Schema.Array(
    Schema.Struct({
      path: Schema.String,
      size: Schema.Number,
      folder: Schema.Boolean,
      place: Schema.NullOr(Place)
    })
  )
})
export type Library = typeof Library.Type

/** What Picco has of an upload that was cut. */
export const Part = Schema.Struct({ size: Schema.Number })

/** An app that did not come with Picco, as the server lists it. */
export const Installed = Schema.Struct({
  id: Schema.String,
  name: Schema.String,
  version: Schema.String,
  icon: Schema.Array(Schema.String),
  /** Its texts are the same here and there. */
  texts: Schema.Boolean
})
export type Installed = typeof Installed.Type

/** The name of a text, and what tells it from another one under this name. */
export const Texts = Schema.Struct({
  texts: Schema.Array(Schema.Struct({ name: Schema.String, tag: Schema.String })),
  /** Those that were deleted. A new card has neither these nor any text. */
  gone: Schema.Array(Schema.String)
})

const common = {
  key: Schema.String,
  name: Schema.String,
  category: Schema.String,
  /** The switch on the side of Picco sets it. What an older app remembers does not say. */
  locked: Schema.optional(Schema.Boolean)
}
export const Setting = Schema.Union([
  Schema.Struct({ ...common, type: Schema.Literal("toggle"), value: Schema.Number }),
  Schema.Struct({
    ...common,
    type: Schema.Literal("enum"),
    value: Schema.Number,
    options: Schema.Array(Schema.String)
  }),
  Schema.Struct({
    ...common,
    type: Schema.Literal("value"),
    value: Schema.Number,
    min: Schema.Number,
    max: Schema.Number,
    step: Schema.Number
  }),
  Schema.Struct({ ...common, type: Schema.Literal("text"), value: Schema.String })
])
export type Setting = typeof Setting.Type

export const Network = Schema.Struct({ index: Schema.Number, ssid: Schema.String, hasPassword: Schema.Boolean })
export type Network = typeof Network.Type

export const Catalog = Schema.Struct({
  index: Schema.Number,
  name: Schema.String,
  url: Schema.String,
  username: Schema.String,
  hasPassword: Schema.Boolean
})
export type Catalog = typeof Catalog.Type

/** What the iPhone remembers of the reader, to show and change it also without it. */
export const Known = Schema.Struct({
  status: Status,
  settings: Schema.Array(Setting),
  networks: Schema.Array(Network),
  catalogs: Schema.Array(Catalog)
})
export type Known = typeof Known.Type
