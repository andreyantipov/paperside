/** What the server in src/cargo/webserver says about the reader. */
import { Schema } from "effect"

export const Status = Schema.Struct({
  version: Schema.String,
  battery: Schema.Number,
  network: Schema.String,
  /** Its address with HTTPS. */
  secure: Schema.NullOr(Schema.String)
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

const common = { key: Schema.String, name: Schema.String, category: Schema.String }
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

export const Catalog = Schema.Struct({
  index: Schema.Number,
  name: Schema.String,
  url: Schema.String,
  username: Schema.String,
  hasPassword: Schema.Boolean
})
