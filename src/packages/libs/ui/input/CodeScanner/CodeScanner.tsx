import { onSettled } from "solid-js"
import * as Primitive from "./CodeScanner.primitive.ts"
import { codeScannerStyle } from "./CodeScanner.style.ts"

const styles = codeScannerStyle()

/** What the camera sees, for as long as it is shown. It says what each QR code in front of it holds. */
export const CodeScanner = (props: {
  onCode: (text: string) => void
  /** There is no camera, or nobody allows it. */
  onTrouble: () => void
}) => {
  let video!: HTMLVideoElement
  onSettled(() => {
    let isGone = false
    let close = () => {}
    const begin = async () => {
      const camera = await Primitive.openCamera(video)
      const reader = new Primitive.Reader()
      const stop = Primitive.eachFrame(() => {
        const look = async () => {
          const code = await camera.readFrame(reader, true)
          if (typeof code === "string" && !isGone) props.onCode(code)
        }
        look().catch(() => {})
      }, video)
      close = () => {
        stop()
        camera.stop()
      }
      // It was closed while the iPhone asked about the camera.
      if (isGone) close()
    }
    begin().catch(() => void (isGone || props.onTrouble()))
    return () => {
      isGone = true
      close()
    }
  })
  return <video ref={video} class={styles.root} aria-label="Camera" muted playsinline />
}
