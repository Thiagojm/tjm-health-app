// Typed wrappers around the Rust commands (app/src-tauri/src/commands.rs).
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { tCode } from "$lib/i18n";

export type Profile = "lay" | "health-professional";
export const PROFILES: Profile[] = ["lay", "health-professional"];
export type Choice = "apply" | "keep-mine" | "take-new" | "keep-deleted";
export type Action =
  | "unchanged"
  | "create"
  | "replace"
  | "keep-user"
  | "merge"
  | "conflict"
  | "restore"
  | "append-rows"
  | "merge-rows"
  | "deleted";

export interface Recent {
  path: string;
  exists: boolean;
  /** Names of the record's people; empty when its config is unreadable. */
  people: string[];
}

export interface AppStateView {
  notices_accepted: boolean;
  recent: Recent[];
  git_available: boolean;
  app_version: string;
  update_check: boolean;
  /** Saved UI language; `null` follows the OS. */
  ui_language: string | null;
  /** Saved color theme (`light`/`dark`); `null` follows the OS. */
  ui_theme: string | null;
}

export interface UpdateInfo {
  version: string;
  notes: string | null;
  can_install: boolean;
  releases_url: string;
}

export type FolderInfo = { path: string; sync_warning: boolean } & (
  | { kind: "missing" }
  | { kind: "empty" }
  | { kind: "other" }
  | { kind: "record"; schema_version: number; read_only: boolean }
  | { kind: "adoptable"; people: string[]; git_repo: boolean }
);

export interface Identity {
  name: string;
  email: string;
}

/** A coded error or report line (`app/src-tauri/src/error.rs`). */
export interface Msg {
  code: string;
  params: Record<string, string>;
  /** pt-BR text, or the raw text of an OS or core error. */
  message: string;
}

export interface Report {
  steps: Msg[];
  violations: string[];
  warnings: Msg[];
  new_files: string[];
  backup: string | null;
}

export interface ItemView {
  path: string;
  action: Action;
  choice: Choice;
  needs_review: boolean;
  writes: boolean;
  diff_apply: string;
  diff_new: string;
}

export interface PlanView {
  kind: "adopt" | "config" | "upgrade";
  items: ItemView[];
  create_if_absent: string[];
  automatic: boolean;
  noop: boolean;
}

export interface Config {
  record: {
    language: string;
    country: string;
    number_format: string;
    profile: Profile;
    git: boolean;
  };
  people: Record<string, { name: string }>;
}

export interface RecordInfo {
  root: string;
  read_only: boolean;
  read_only_reason: string | null;
  schema_version: number;
  method_version: string | null;
  config: Config | null;
  people: { id: string; name: string }[];
  inbox_count: number;
  /** Names of the files waiting in `inbox/`. */
  inbox_files: string[];
  violations: string[];
  git_available: boolean;
  /** Method version check (null when not installed or read-only). */
  upgrade: UpgradeStatus | null;
  /** Unix seconds of this record's last backup made by the app. */
  last_backup: number | null;
  /** Onboarding choices by person id. */
  onboarding: Record<string, OnboardingState>;
  /** The fictitious demo record: read-only, deleted on close. */
  demo: boolean;
}

export interface OnboardingState {
  agent_done: boolean;
  dismissed: boolean;
}

/** Onboarding progress read from the files (roadmap phase 2 spec §4.2). */
export interface Onboarding {
  /** Interview block prompt key → done. */
  blocks: Record<string, boolean>;
  has_exams: boolean;
  has_analysis: boolean;
}

export interface BackupResult {
  path: string;
  files: number;
  bytes: number;
  sync_warning: boolean;
}

export interface UpgradeStatus {
  from: string;
  to: string;
  needed: boolean;
  newer: boolean;
  /** The record's data format is older than this app's (schema migration). */
  schema_outdated: boolean;
}

/** A short request to the agent (`method/locales/<lang>/prompts.toml`). */
export interface Prompt {
  key: string;
  /** Skill file that covers it; never shown. */
  skill: string;
  /** The short request, in the record's language. */
  text: string;
  /** One line about what happens. */
  hint: string;
}

export interface CopyResult {
  source: string;
  name: string | null;
  error: Msg | null;
}

export interface ActionView {
  id: string;
  action: string;
  category: string;
  priority: string;
  due: string;
  overdue: boolean;
  origin: string;
  source: string | null;
  problem_id: string;
  notes: string;
}

export interface ProblemView {
  id: string;
  title: string;
  kind: string;
  status: string;
  since: string;
  source: string | null;
  notes: string;
}

export interface TimelineItem {
  date: string;
  kind: string;
  title: string;
  path: string | null;
  attachments: string[];
  from_timeline: boolean;
  /** Analyses only: frontmatter `kind` (`prevention` or `specific`). */
  analysis_kind: string | null;
}

export interface Point {
  date: string;
  value: number;
  comparator: string | null;
  flag: string;
  ref_low: number | null;
  ref_high: number | null;
  converted: boolean;
}

export interface LabRow {
  date: string;
  label: string;
  value: string;
  unit: string;
  reference: string;
  flag: string;
  lab: string;
  source: string | null;
  notes: string;
  off_chart: string | null;
}

export interface AnalyteSeries {
  id: string;
  label: string;
  /** English label of a shipped analyte id (Phase 4C). */
  label_en: string | null;
  /** Other names, from the reference table. */
  synonyms: string[];
  unit: string;
  points: Point[];
  rows: LabRow[];
}

export interface Panel {
  panel: string;
  analytes: AnalyteSeries[];
}

export interface MetricChart {
  id: string;
  label: string;
  label_en: string | null;
  unit: string;
  lines: { metric: string; label: string; label_en: string | null; points: [string, number][] }[];
  rows: {
    date: string;
    metric: string;
    metric_en: string | null;
    value: string;
    unit: string;
    context: string;
    source: string;
    notes: string;
  }[];
}

/** One search hit (roadmap phase 4 spec §4.1). */
export interface Hit {
  kind: "document" | "lab" | "measurement" | "problem" | "action" | "other";
  path: string;
  line: number;
  date: string | null;
  /** Snippet around the match; `matched` is empty for a lab row found through its analyte. */
  before: string;
  matched: string;
  after: string;
  analyte: string | null;
  metric: string | null;
}

export interface SearchResult {
  hits: Hit[];
  truncated: boolean;
  unreadable: number;
}

export interface PersonData {
  id: string;
  actions: ActionView[];
  problems: ProblemView[];
  analyses: TimelineItem[];
  /** Health questions (`questions/`), newest first. */
  questions: TimelineItem[];
  timeline: TimelineItem[];
  labs: Panel[];
  measurements: MetricChart[];
  violations: string[];
  onboarding: Onboarding;
  imaging: ImagingItem[];
}

/** One imaging report (roadmap phase 2 spec §4.5). */
export interface ImagingItem {
  date: string;
  title: string;
  path: string;
  attachments: string[];
  /** File stem after the date, lower-cased (for example `us-abdomen`). */
  exam: string;
  /** Conclusion excerpt; empty when the report has none. */
  conclusion: string;
  /** Path of the newest earlier report of the same exam. */
  previous: string | null;
}

export interface Document {
  path: string;
  kind: string | null;
  title: string | null;
  date: string | null;
  attachments: string[];
  body: string;
}

export interface Change {
  all: boolean;
  people: string[];
}

export const api = {
  appState: () => invoke<AppStateView>("app_state"),
  forgetRecent: (path: string) => invoke<void>("forget_recent", { path }),
  acceptNotices: () => invoke<void>("accept_notices"),
  inspectFolder: (path: string) => invoke<FolderInfo>("inspect_folder", { path }),
  suggestId: (name: string) => invoke<string>("suggest_id", { name }),
  gitIdentityMissing: (path: string) => invoke<boolean>("git_identity_missing", { path }),
  installRecord: (a: {
    path: string;
    personId: string;
    personName: string;
    profile: Profile;
    git: boolean;
    language: string;
    country: string;
    identity: Identity | null;
  }) => invoke<Report>("install_record", a),
  planAdopt: (a: { path: string; people: Record<string, string>; profile: Profile; git: boolean }) =>
    invoke<PlanView>("plan_adopt", a),
  planAddPerson: (id: string, name: string) => invoke<PlanView>("plan_add_person", { id, name }),
  planSettings: (profile: Profile, git: boolean, language: string, country: string) =>
    invoke<PlanView>("plan_settings", { profile, git, language, country }),
  planUpgrade: () => invoke<PlanView>("plan_upgrade"),
  applyPlan: (choices: Record<string, Choice>, identity: Identity | null) =>
    invoke<Report>("apply_plan", { choices, identity }),
  cancelPlan: () => invoke<void>("cancel_plan"),
  openRecord: (path: string) => invoke<RecordInfo>("open_record", { path }),
  /** Opens the demo in `language` (the UI language, Phase 4C). */
  openDemo: (language: string) => invoke<RecordInfo>("open_demo", { language }),
  recordInfo: () => invoke<RecordInfo>("record_info"),
  closeRecord: () => invoke<void>("close_record"),
  /** Opens a save dialog in the backend; `null` when cancelled. `today` names the default file. */
  /** Native dialogs for the zip and the place; the new folder's path, or null on cancel. */
  restoreBackup: (zipTitle: string, folderTitle: string) =>
    invoke<string | null>("restore_backup", { zipTitle, folderTitle }),
  backupRecord: (today: string) => invoke<BackupResult | null>("backup_record", { today }),
  copyToInbox: (paths: string[]) => invoke<CopyResult[]>("copy_to_inbox", { paths }),
  prompts: (person: string) => invoke<Prompt[]>("prompts", { person }),
  setOnboarding: (person: string, change: { agentDone?: boolean; dismissed?: boolean }) =>
    invoke<OnboardingState>("set_onboarding", { person, agentDone: change.agentDone ?? null, dismissed: change.dismissed ?? null }),
  openFolder: () => invoke<void>("open_folder"),
  openLogDir: () => invoke<void>("open_log_dir"),
  /** `today` is the local date, so due dates turn overdue at local midnight. */
  loadPerson: (id: string, today: string) => invoke<PersonData>("load_person", { id, today }),
  readDocument: (path: string) => invoke<Document>("read_document", { path }),
  search: (person: string, query: string) => invoke<SearchResult>("search", { person, query }),
  openAttachment: (path: string) => invoke<void>("open_attachment", { path }),
  openExternal: (url: string) => invoke<void>("open_external", { url }),
  updateCheck: (manual: boolean) => invoke<UpdateInfo | null>("update_check", { manual }),
  updateInstall: () => invoke<void>("update_install"),
  setUpdateCheck: (enabled: boolean) => invoke<void>("set_update_check", { enabled }),
  setUiLanguage: (lang: string) => invoke<void>("set_ui_language", { lang }),
  /** `system` clears the saved choice. */
  setUiTheme: (theme: string) => invoke<void>("set_ui_theme", { theme }),
  onRecordChanged: (f: (c: Change) => void): Promise<UnlistenFn> =>
    listen<Change>("record-changed", (e) => f(e.payload)),
};

function isMsg(e: unknown): e is Msg {
  return typeof e === "object" && e !== null && "code" in e && "message" in e;
}

/** Error text from a rejected command: a coded error in the UI language. */
export function errorText(e: unknown): string {
  if (isMsg(e)) return tCode(`error.${e.code}`, e.params, e.message);
  return typeof e === "string" ? e : e instanceof Error ? e.message : JSON.stringify(e);
}

/** A report line in the UI language. */
export function msgText(m: Msg): string {
  return tCode(`msg.${m.code}`, m.params, m.message);
}
