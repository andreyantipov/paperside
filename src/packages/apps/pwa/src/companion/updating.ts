/** Brings new firmware to Picco: from GitHub to the iPhone, from there to Picco, and waits until it runs. */
import { createSignal } from "solid-js"
import { messageOf } from "@paperside/ui"
import { download, isNewer, noteVersion, type Release } from "@pwa/picco/firmware.ts"
import { picco, PiccoError, run } from "@pwa/picco/picco.ts"
import { inTurn } from "./turns.ts"
import { fingerprint } from "./uploads.ts"

export type Step = { readonly title: string; readonly progress?: number }

const [step, setStep] = createSignal<Step>()
const [problem, setProblem] = createSignal("")
export { problem, step }

/** Kept until Picco has it, so that a second try needs no internet. */
let kept: { version: string; file: Blob } | undefined

const wait = (time: number) => new Promise((resolve) => setTimeout(resolve, time))

/** A lost connection is no reason to begin again. */
const patiently = async <T>(work: () => Promise<T>) => {
  for (let left = 40; ; left--) {
    try {
      return await work()
    } catch (error) {
      if (left === 0 || !(error instanceof PiccoError && error.passes)) throw error
      await wait(3000)
    }
  }
}

const runs = async (version: string) => {
  for (let left = 60; left > 0; left--) {
    await wait(3000)
    const status = await run(picco.knock).catch(() => undefined)
    if (status && !isNewer(version, status.version)) return noteVersion(status.version)
  }
  throw new Error("Picco did not come back with the new version. Wake it up and look here again.")
}

export const install = async ({ version, ...release }: Release) => {
  if (step()) return
  setProblem("")
  try {
    if (kept?.version !== version) {
      const file = await download({ version, ...release }, (progress) =>
        setStep({ title: "Downloading to iPhone", progress })
      )
      kept = { version, file }
    }
    const { file } = kept
    const id = await fingerprint(version, file)
    await inTurn(async () => {
      const onProgress = (progress: number) => setStep({ title: "Sending to Picco", progress })
      onProgress(0)
      await patiently(() => run(picco.upload({ file, id, onProgress })))
      setStep({ title: "Installing on Picco" })
      // Its answer can get lost. Then the version tells whether it went well.
      await patiently(() =>
        run(picco.install(id)).catch((error: unknown) => {
          if (!(error instanceof PiccoError && error.status === 0)) throw error
        })
      )
      await runs(version)
    })
    kept = undefined
  } catch (error) {
    setProblem(messageOf(error))
  } finally {
    setStep(undefined)
  }
}
