import type { ParentComponent } from "solid-js"
import { css, cva, type RecipeVariantProps } from "../../styled-system/css"

const Icon: ParentComponent = (props) => (
  <svg
    class={css({
      flex: "none",
      width: "1.41rem",
      height: "1.41rem",
      fill: "none",
      stroke: "currentColor",
      strokeWidth: "1.8",
      strokeLinecap: "round",
      strokeLinejoin: "round"
    })}
    viewBox="0 0 24 24"
    aria-hidden="true"
  >
    {props.children}
  </svg>
)

const icon = (d: string) => () => (
  <Icon>
    <path d={d} />
  </Icon>
)

export const BackIcon = icon("M14.500 5 8 12l6.500 7")
export const CloseIcon = icon("m6.500 6.500 11 11m0-11-11 11")
export const DoneIcon = icon("m5 12.500 4.500 5L19 6.500")
export const PlusIcon = icon("M12 4.500v15M4.500 12h15")
export const BooksIcon = icon("M4 4h4v16H4ZM8 4h4v16H8ZM12.800 5.200l3.900-1 4 15.500-3.900 1Z")
export const BookIcon = icon("M12 6.500C10 5 7 4.500 3.500 4.500v13.500c3.500 0 6.500.500 8.500 2 2-1.500 5-2 8.500-2V4.500C17 4.500 14 5 12 6.500Zm0 0V20")
export const FileIcon = icon("M13 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V9ZM13 3v6h6")
export const FolderIcon = icon("M3 8V6.500a2 2 0 0 1 2-2h4l2 2.500h8a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z")
export const NewFolderIcon = icon(
  "M3 8V6.500a2 2 0 0 1 2-2h4l2 2.500h8a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2ZM12 10v6m-3-3h6"
)
export const SendIcon = icon("M12 15V3.500M7.500 8 12 3.500 16.500 8M5 12.500V18a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-5.500")
export const SaveIcon = icon("M12 3.500V15m-4.500-4.500L12 15l4.500-4.500M5 12.500V18a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-5.500")
export const RenameIcon = icon("m4 20 1-4.500L16.500 4a2 2 0 0 1 3 0l.5.500a2 2 0 0 1 0 3L8.500 19ZM14.500 6l3.500 3.500")
export const DeleteIcon = icon("M4.500 6.500h15M9 6.500V4.500h6v2M6.500 6.500l1 13.500h9l1-13.500M10 10.500v5.500M14 10.500v5.500")
export const WifiIcon = icon("M3 9.500a13 13 0 0 1 18 0M6.200 13a8.300 8.300 0 0 1 11.600 0M9.400 16.300a3.700 3.700 0 0 1 5.200 0M12 19.500h.01")
export const CatalogIcon = icon("M12 3.500a8.500 8.500 0 1 0 0 17 8.500 8.500 0 0 0 0-17ZM3.500 12h17M12 3.500c5 5 5 12 0 17-5-5-5-12 0-17Z")
export const DisplayIcon = icon("M7 3h10a1.500 1.500 0 0 1 1.500 1.500v15A1.500 1.500 0 0 1 17 21H7a1.500 1.500 0 0 1-1.500-1.500v-15A1.500 1.500 0 0 1 7 3ZM5.500 17.500h13")
export const TextIcon = icon("m3.500 18 5-12.500 5 12.500M5.200 14h6.600M20.500 11v7m0-3.500a2.800 3.500 0 1 1-5.600 0 2.800 3.500 0 1 1 5.600 0Z")
export const ControlsIcon = icon("M10 11V5.500a1.700 1.700 0 0 1 3.400 0V11l4.600 1.500a2 2 0 0 1 1.300 2.300L18.500 20.500H10L5.700 14.500a1.500 1.500 0 0 1 2.300-1.900l2 1.900Z")
export const SettingsIcon = icon(
  "M4 7h9M19 7h1M4 17h1M11 17h9M13.500 7a2.500 2.500 0 1 0 5 0 2.500 2.500 0 1 0-5 0M5.500 17a2.500 2.500 0 1 0 5 0 2.500 2.500 0 1 0-5 0"
)
export const ChoiceIcon = icon("m8 9.500 4-4.500 4 4.500M8 14.500l4 4.500 4-4.500")
export const MoreIcon = icon("m9.500 6 6 6-6 6")

const tile = cva({
  base: {
    display: "grid",
    placeItems: "center",
    flex: "none",
    width: "30px",
    height: "30px",
    borderRadius: "tile",
    color: "#fff",
    "& svg": { width: "20px", height: "20px" }
  },
  variants: {
    color: {
      blue: { background: "blue" },
      green: { background: "green" },
      orange: { background: "orange" },
      indigo: { background: "indigo" },
      gray: { background: "gray" }
    }
  }
})
export type TileColor = NonNullable<NonNullable<RecipeVariantProps<typeof tile>>["color"]>

/** An icon on a coloured square, as in the settings of the iPhone. */
export const Tile: ParentComponent<{ color: TileColor }> = (props) => (
  <span class={tile({ color: props.color })}>{props.children}</span>
)
