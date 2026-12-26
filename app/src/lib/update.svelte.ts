// Shared update state: the startup check runs once per session; Settings can
// run a manual check, and the banner offers the update.
import { api, errorText, type UpdateInfo } from "$lib/api";
import { t } from "$lib/i18n";

class UpdateState {
  available: UpdateInfo | null = $state(null);
  dismissed = $state(false);
  installing = $state(false);
  error = $state("");
  private started = false;

  startup() {
    if (this.started) return;
    this.started = true;
    // Fails quietly: the backend logs and returns null.
    api.updateCheck(false).then((u) => (this.available = u)).catch(() => {});
  }

  /** Manual check; returns a message for Settings. */
  async manual(): Promise<string> {
    this.error = "";
    try {
      this.available = await api.updateCheck(true);
      this.dismissed = false;
      return this.available ? t("update.found", { version: this.available.version }) : t("update.latest");
    } catch (e) {
      return errorText(e);
    }
  }

  async install() {
    this.installing = true;
    this.error = "";
    try {
      await api.updateInstall();
    } catch (e) {
      this.error = errorText(e);
      this.installing = false;
    }
  }
}

export const update = new UpdateState();
