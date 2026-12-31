/** The line under a title: how the iPhone and Picco stand. */
import { sync } from "./companion.ts"
import { library } from "./library.ts"
import { reader } from "./settings.ts"
import { transfer } from "./uploads.ts"
import { away } from "@pwa/picco/presence.ts"

/** The time of today, or else the day. */
const timeOf = (moment: number) => {
  const date = new Date(moment)
  const today = date.toDateString() === new Date().toDateString()
  return today
    ? `at ${date.toLocaleTimeString("en", { hour: "numeric", minute: "2-digit" })}`
    : `on ${date.toLocaleDateString("en", { month: "long", day: "numeric" })}`
}
export const syncState = () => {
  const waits = transfer.uploads.some((upload) => !upload.error) || library.pending() > 0 || reader.waiting() > 0
  if (sync.asked() || (waits && !away())) return "Syncing…"
  if (sync.unanswered()) return "No answer. Wake Picco up and keep it near."
  if (waits) return "Syncs when Picco is near"
  const moment = sync.syncedAt()
  return moment ? `Synced ${timeOf(moment)}` : ""
}
