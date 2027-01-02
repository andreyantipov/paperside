import { sva } from "@ui/styled-system/css"

export const installSheetStyle = sva({
  slots: ["icon", "steps"],
  base: {
    icon: { display: "block", width: "appIcon", height: "appIcon", borderRadius: "appIcon" },
    steps: { paddingTop: "l" }
  }
})
