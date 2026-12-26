// The one next step Início shows, and the actions listed under it (simpler
// navigation spec §4.4). Pure functions, kept apart from the components.
import type { ActionView, Onboarding, OnboardingState, PersonData, RecordInfo } from "$lib/api";
import { isAfter } from "$lib/prompts";
import { topActions, urgentActions } from "$lib/recommendations";

/** Setup steps, in order (roadmap phase 2 spec §4.2). */
export const SETUP = ["agent", "interview", "exams", "analysis"] as const;
export type SetupStep = (typeof SETUP)[number];

/** Request of each setup step; opening the folder has none. */
const SETUP_REQUEST: Record<SetupStep, string | null> = {
  agent: null, interview: "interview", exams: "import_inbox", analysis: "analysis",
};

/** `request` is a key of the request catalog; null shows none. */
export type NextStep = { request: string | null } & (
  | { state: "urgent"; action: ActionView; more: number }
  | { state: "setup"; step: SetupStep; done: number }
  | { state: "inbox"; count: number }
  | { state: "overdue"; action: ActionView }
  | { state: "analysis"; first: boolean }
  | { state: "clear" }
);

/** Done flags of the setup steps, in the order of `SETUP`. */
export function onboardingSteps(o: Onboarding, s: OnboardingState): boolean[] {
  const blocks = Object.values(o.blocks);
  return [s.agent_done, blocks.length > 0 && blocks.every(Boolean), o.has_exams, o.has_analysis];
}

/** Labs newer than the newest analysis, or labs and no analysis. */
export function newLabs(data: PersonData): boolean {
  const newest = (dates: string[]) => dates.reduce((a, b) => (isAfter(b, a) ? b : a));
  const labs = data.timeline.filter((i) => i.kind === "lab").map((i) => i.date);
  if (!labs.length) return false;
  if (!data.analyses.length) return true;
  return isAfter(newest(labs), newest(data.analyses.map((a) => a.date)));
}

/** The first matching state. The order is the one of the agent's `next-step` skill. */
export function nextStep(data: PersonData, info: RecordInfo, choices: OnboardingState): NextStep {
  // The demo shows the requests although it is read-only.
  const locked = info.read_only && !info.demo;
  const request = (key: string | null) => (locked ? null : key);

  const urgent = urgentActions(data);
  if (urgent.length) {
    return { state: "urgent", action: urgent[0], more: urgent.length - 1, request: request("prepare_visit") };
  }
  if (!locked) {
    const steps = onboardingSteps(data.onboarding, choices);
    const first = steps.indexOf(false);
    if (first >= 0 && !choices.dismissed) {
      const step = SETUP[first];
      return { state: "setup", step, done: steps.filter(Boolean).length, request: SETUP_REQUEST[step] };
    }
    if (info.inbox_count) return { state: "inbox", count: info.inbox_count, request: "import_inbox" };
  }
  const overdue = data.actions.filter((a) => a.overdue);
  if (overdue.length) {
    // The oldest one, as the agent answers.
    const action = overdue.reduce((a, b) => (b.due < a.due ? b : a));
    return { state: "overdue", action, request: request("next_step") };
  }
  if (newLabs(data)) return { state: "analysis", first: !data.analyses.length, request: request("analysis") };
  return { state: "clear", request: request("next_step") };
}

/** At most 3 open actions, without the one on the card. */
export function homeActions(data: PersonData, step: NextStep): ActionView[] {
  const shown = "action" in step ? step.action.id : null;
  return topActions(data.actions.filter((a) => a.id !== shown), 3);
}
