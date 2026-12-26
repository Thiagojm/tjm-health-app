// One alerts area for every notice (roadmap phase 1 spec §4.2). The record
// screen sets `record`; the update alert comes from `update.svelte.ts`.
import { api } from "$lib/api";
import { t } from "$lib/i18n";
import { update } from "$lib/update.svelte";

/** Priority order: earlier ids show first. */
const ORDER = ["read-only", "demo", "urgent", "overdue", "upgrade", "newer-method", "update", "backup"] as const;
export type AlertId = (typeof ORDER)[number];

export interface Alert {
  id: AlertId;
  level: "urgent" | "warn" | "info";
  title?: string;
  text: string;
  detail?: string;
  /** Shown as an error line under the text. */
  error?: string;
  action?: { label: string; run: () => void };
  dismissible: boolean;
  dismissLabel?: string;
}

class Alerts {
  record: Alert[] = $state([]);
  /** Root of the open record; dismissals are kept per record. */
  root = $state("");
  /** Dismissed alert ids by record root, for this app session only. */
  private dismissed: Record<string, AlertId[]> = $state({});

  visible: Alert[] = $derived.by(() => {
    const all = [...this.record];
    const u = updateAlert();
    if (u) all.push(u);
    return all
      .filter((a) => !(this.dismissed[this.root] ?? []).includes(a.id))
      .sort((a, b) => ORDER.indexOf(a.id) - ORDER.indexOf(b.id));
  });

  dismiss(id: AlertId) {
    // The update keeps its own flag, which a manual check in Settings resets.
    if (id === "update") update.dismissed = true;
    else {
      const list = (this.dismissed[this.root] ??= []);
      if (!list.includes(id)) list.push(id);
    }
  }
}

function updateAlert(): Alert | null {
  const u = update.available;
  if (!u || update.dismissed) return null;
  if (update.installing) {
    return { id: "update", level: "info", text: t("update.installing", { version: u.version }), dismissible: false };
  }
  return {
    id: "update",
    level: "info",
    text: t("update.available", { version: u.version }),
    error: update.error || undefined,
    action: u.can_install
      ? { label: t("update.install_now"), run: () => update.install() }
      : { label: t("update.download"), run: () => api.openExternal(u.releases_url) },
    dismissible: true,
    dismissLabel: t("update.not_now"),
  };
}

export const alerts = new Alerts();
