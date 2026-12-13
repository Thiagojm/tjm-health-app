// Runs a change plan (base spec §4.6): applied at once when automatic,
// otherwise kept for `PlanPreview` until the user applies or cancels.
// Shared by Settings and "+ Pessoa" (roadmap phase 2 spec §4.3).
import { api, errorText, type Choice, type PlanView, type Report } from "$lib/api";

export class PlanRunner {
  plan: PlanView | null = $state(null);
  report: Report | null = $state(null);
  busy = $state(false);
  error = $state("");

  /** `done` runs after the plan was applied. */
  constructor(private done: () => void | Promise<void>) {}

  async run(make: () => Promise<PlanView>) {
    this.busy = true;
    this.error = "";
    this.report = null;
    try {
      const p = await make();
      if (p.automatic) {
        // Nothing edited by the user is touched, so apply directly.
        this.report = await api.applyPlan({}, null);
        await this.done();
      } else {
        this.plan = p;
      }
    } catch (e) {
      this.error = errorText(e);
    } finally {
      this.busy = false;
    }
  }

  async apply(choices: Record<string, Choice>) {
    this.busy = true;
    try {
      this.report = await api.applyPlan(choices, null);
      await this.done();
    } catch (e) {
      this.error = errorText(e);
    } finally {
      this.plan = null;
      this.busy = false;
    }
  }

  async cancel() {
    await api.cancelPlan();
    this.plan = null;
  }
}
