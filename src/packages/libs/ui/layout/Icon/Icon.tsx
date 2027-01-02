import { iconStyle } from "./Icon.style.ts"

const styles = iconStyle()

const icon = (d: string) => () => (
  <svg class={styles.root} viewBox="0 0 24 24" aria-hidden="true">
    <path d={d} />
  </svg>
)

export const BackIcon = icon("M14.500 5 8 12l6.500 7")
export const CloseIcon = icon("m6.500 6.500 11 11m0-11-11 11")
export const DoneIcon = icon("m5 12.500 4.500 5L19 6.500")
export const PlusIcon = icon("M12 4.500v15M4.500 12h15")
export const BooksIcon = icon("M4 4h4v16H4ZM8 4h4v16H8ZM12.800 5.200l3.900-1 4 15.500-3.900 1Z")
export const BookIcon = icon(
  "M12 6.500C10 5 7 4.500 3.500 4.500v13.500c3.500 0 6.500.500 8.500 2 2-1.500 5-2 8.500-2V4.500C17 4.500 14 5 12 6.500Zm0 0V20"
)
export const FileIcon = icon("M13 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V9ZM13 3v6h6")
export const FolderIcon = icon("M3 8V6.500a2 2 0 0 1 2-2h4l2 2.500h8a2 2 0 0 1 2 2V17a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z")
export const ShareIcon = icon(
  "M12 15V3.500m-4 4 4-4 4 4M8.500 10.500H7a1.500 1.500 0 0 0-1.500 1.500v7A1.500 1.500 0 0 0 7 20.500h10a1.500 1.500 0 0 0 1.500-1.500v-7a1.500 1.500 0 0 0-1.500-1.500h-1.500"
)
/** As Safari shows what goes onto the Home Screen. */
export const AddIcon = icon(
  "M7.500 4h9A3.500 3.500 0 0 1 20 7.500v9a3.500 3.500 0 0 1-3.500 3.500h-9A3.500 3.500 0 0 1 4 16.500v-9A3.500 3.500 0 0 1 7.500 4ZM12 8v8M8 12h8"
)
export const SaveIcon = icon(
  "M12 3.500V15m-4.500-4.500L12 15l4.500-4.500M5 12.500V18a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-5.500"
)
export const RenameIcon = icon(
  "m4 20 1-4.500L16.500 4a2 2 0 0 1 3 0l.5.500a2 2 0 0 1 0 3L8.500 19ZM14.500 6l3.500 3.500"
)
export const DeleteIcon = icon(
  "M4.500 6.500h15M9 6.500V4.500h6v2M6.500 6.500l1 13.500h9l1-13.500M10 10.500v5.500M14 10.500v5.500"
)
export const WifiIcon = icon(
  "M3 9.500a13 13 0 0 1 18 0M6.200 13a8.300 8.300 0 0 1 11.600 0M9.400 16.300a3.700 3.700 0 0 1 5.200 0M12 19.500h.01"
)
export const CameraIcon = icon(
  "M8.500 6.500 10 4.500h4l1.500 2H19a1.500 1.500 0 0 1 1.500 1.500v9.500A1.500 1.500 0 0 1 19 19H5a1.500 1.500 0 0 1-1.500-1.500V8A1.500 1.500 0 0 1 5 6.500ZM12 9a3.500 3.500 0 1 0 0 7 3.500 3.500 0 0 0 0-7Z"
)
export const LockIcon = icon(
  "M7 10.500h10a1.500 1.500 0 0 1 1.500 1.500v7a1.500 1.500 0 0 1-1.500 1.500H7A1.500 1.500 0 0 1 5.500 19v-7A1.500 1.500 0 0 1 7 10.500ZM8 10.500V7.500a4 4 0 0 1 8 0v3"
)
export const CatalogIcon = icon(
  "M12 3.500a8.500 8.500 0 1 0 0 17 8.500 8.500 0 0 0 0-17ZM3.500 12h17M12 3.500c5 5 5 12 0 17-5-5-5-12 0-17Z"
)
export const DisplayIcon = icon(
  "M7 3h10a1.500 1.500 0 0 1 1.500 1.500v15A1.500 1.500 0 0 1 17 21H7a1.500 1.500 0 0 1-1.500-1.500v-15A1.500 1.500 0 0 1 7 3ZM5.500 17.500h13"
)
export const TextIcon = icon(
  "m3.500 18 5-12.500 5 12.500M5.200 14h6.600M20.500 11v7m0-3.500a2.800 3.500 0 1 1-5.600 0 2.800 3.500 0 1 1 5.600 0Z"
)
export const ControlsIcon = icon(
  "M10 11V5.500a1.700 1.700 0 0 1 3.400 0V11l4.600 1.500a2 2 0 0 1 1.300 2.300L18.500 20.500H10L5.700 14.500a1.500 1.500 0 0 1 2.300-1.900l2 1.900Z"
)
export const SettingsIcon = icon(
  "M4 7h9M19 7h1M4 17h1M11 17h9M13.500 7a2.500 2.500 0 1 0 5 0 2.500 2.500 0 1 0-5 0M5.500 17a2.500 2.500 0 1 0 5 0 2.500 2.500 0 1 0-5 0"
)
export const ChoiceIcon = icon("m8 9.500 4-4.500 4 4.500M8 14.500l4 4.500 4-4.500")
export const ContentsIcon = icon("M8.500 6.500H20M8.500 12H20M8.500 17.500H20M4 6.500h.01M4 12h.01M4 17.500h.01")
export const MoreIcon = icon("m9.500 6 6 6-6 6")
export const SyncIcon = icon(
  "M19.500 9.500A8 8 0 0 0 5.500 7.500l-2 2.500M3.500 5v5h5M4.500 14.500a8 8 0 0 0 14 2l2-2.500M20.500 19v-5h-5"
)
export const DotsIcon = icon("M5.500 12h.01M12 12h.01M18.500 12h.01")
export const CloudIcon = icon(
  "M7 18.500a4 4 0 0 1-.500-7.970 5.500 5.500 0 0 1 10.700-1.400A4.700 4.700 0 0 1 17 18.500Z"
)
export const RowsIcon = icon("M4 6.500h16M4 12h16M4 17.500h16")
export const GridIcon = icon("M4.500 4.500h6v6h-6ZM13.500 4.500h6v6h-6ZM4.500 13.500h6v6h-6ZM13.500 13.500h6v6h-6Z")
export const AppsIcon = icon(
  "M5.500 4.500h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1h-4a1 1 0 0 1-1-1v-4a1 1 0 0 1 1-1ZM14.500 4.500h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1h-4a1 1 0 0 1-1-1v-4a1 1 0 0 1 1-1ZM5.500 13.500h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1h-4a1 1 0 0 1-1-1v-4a1 1 0 0 1 1-1ZM16.500 13.500v6M13.500 16.500h6"
)
const circle = "M12 4a8 8 0 1 0 0 16 8 8 0 0 0 0-16Z"
export const TodoIcon = icon(circle)
export const CheckedIcon = icon(`${circle}m-3.500 8.500 2.500 2.500 4.500-5.500`)
export const SearchIcon = icon("M10.500 4a6.500 6.500 0 1 0 0 13 6.500 6.500 0 0 0 0-13ZM15.500 15.500 20 20")
