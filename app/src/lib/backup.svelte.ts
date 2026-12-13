// Backup run state, shared by Settings and the backup reminder (roadmap
// phase 1 spec §4.3): one run at a time, its result shown in Settings.
import { api, errorText, type BackupResult } from "$lib/api";
import { localISO } from "$lib/i18n";

class BackupState {
  busy = $state(false);
  result: BackupResult | null = $state(null);
  error = $state("");
  private run_id = 0;

  /** Opens the save dialog and writes the zip; `done` runs after a success. */
  async run(done: () => void) {
    if (this.busy) return;
    const id = ++this.run_id;
    this.busy = true;
    this.error = "";
    this.result = null;
    try {
      const r = await api.backupRecord(localISO());
      if (id !== this.run_id) return;
      this.result = r;
      if (r) done();
    } catch (e) {
      if (id === this.run_id) this.error = errorText(e);
    } finally {
      if (id === this.run_id) this.busy = false;
    }
  }

  /** Forgets the shown result (another record was opened). */
  reset() {
    this.run_id++;
    this.busy = false;
    this.result = null;
    this.error = "";
  }
}

export const backup = new BackupState();
