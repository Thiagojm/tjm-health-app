// Shared update state: the startup check runs once per session; "Sobre" can
// run a manual check, and the banner offers the update.
import { api, errorText, type UpdateInfo } from "$lib/api";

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

  /** Manual check; returns a message for "Sobre". */
  async manual(): Promise<string> {
    this.error = "";
    try {
      this.available = await api.updateCheck(true);
      this.dismissed = false;
      return this.available ? `Versão ${this.available.version} disponível.` : "Você já está na versão mais recente.";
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
