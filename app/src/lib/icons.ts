// One icon per navigation key and alert level (visual redesign spec §4.2),
// so the sidebar, page headers, tiles and alerts stay consistent.
import {
  Activity,
  ArrowLeftRight,
  CirclePlay,
  FilePlus,
  FlaskConical,
  FolderOpen,
  FolderSearch,
  HeartPulse,
  History,
  Inbox,
  Info,
  LayoutDashboard,
  ListChecks,
  ScanLine,
  Search,
  Settings,
  Siren,
  TriangleAlert,
  UserPlus,
  X,
  type LucideIcon as Icon,
} from "@lucide/svelte";

export type { Icon };

/** Icon of each record view (the Shell tab keys). */
export const NAV_ICON: Record<string, Icon> = {
  overview: LayoutDashboard,
  recommendations: HeartPulse,
  labs: FlaskConical,
  imaging: ScanLine,
  measurements: Activity,
  timeline: History,
  inbox: Inbox,
  start: ListChecks,
  settings: Settings,
  about: Info,
};

/** Icon of each alert level (`Alert.level`). */
export const ALERT_ICON: Record<string, Icon> = {
  info: Info,
  warn: TriangleAlert,
  urgent: Siren,
};

/** Icons of the app-wide actions. */
export const ACTION_ICON = {
  search: Search,
  openFolder: FolderOpen,
  switchRecord: ArrowLeftRight,
  addPerson: UserPlus,
  create: FilePlus,
  open: FolderSearch,
  demo: CirclePlay,
  remove: X,
} satisfies Record<string, Icon>;
