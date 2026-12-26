// One icon per navigation key and alert level (visual redesign spec §4.2),
// so the sidebar, page headers and alerts stay consistent.
import {
  Activity,
  ArchiveRestore,
  ArrowLeftRight,
  Check,
  ChevronRight,
  CirclePlay,
  ClipboardList,
  FilePlus,
  FileText,
  FlaskConical,
  FolderOpen,
  FolderSearch,
  HeartPulse,
  House,
  History,
  Inbox,
  Info,
  ListChecks,
  MessageCircleQuestionMark,
  ScanLine,
  Search,
  SearchX,
  Settings,
  Siren,
  Sparkles,
  Stethoscope,
  Syringe,
  TriangleAlert,
  Upload,
  UserPlus,
  X,
  type LucideIcon as Icon,
} from "@lucide/svelte";

export type { Icon };

/** Icon of each navigation entry (the Shell tab keys) and exam view. */
export const NAV_ICON: Record<string, Icon> = {
  overview: House,
  exams: FlaskConical,
  recommendations: HeartPulse,
  questions: MessageCircleQuestionMark,
  labs: FlaskConical,
  imaging: ScanLine,
  measurements: Activity,
  timeline: History,
  inbox: Inbox,
  start: ListChecks,
  settings: Settings,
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
  restore: ArchiveRestore,
  demo: CirclePlay,
  remove: X,
} satisfies Record<string, Icon>;

/** Icon of each timeline item kind (`TimelineItem.kind`). */
export const KIND_ICON: Record<string, Icon> = {
  lab: FlaskConical,
  imaging: ScanLine,
  visit: Stethoscope,
  analysis: Sparkles,
  question: MessageCircleQuestionMark,
  procedure: Syringe,
  other: FileText,
};

/** Icons of empty states and wizard steps. */
export const UI_ICON = {
  actions: ClipboardList,
  problems: Stethoscope,
  noResults: SearchX,
  upload: Upload,
  done: Check,
  expand: ChevronRight,
} satisfies Record<string, Icon>;
