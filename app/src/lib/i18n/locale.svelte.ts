// The UI language as reactive state (roadmap Phase 4B): every `t()`,
// `label()` and format call reads it, so the UI follows a change at once.
export type Locale = "pt-BR" | "en";

export const locale = $state<{ current: Locale }>({ current: "pt-BR" });
