// Color theme (visual redesign spec §4.6, R13). The choice comes from
// Settings (saved with `api.setUiTheme`); "system" follows the OS. The
// resolved theme is set as `data-theme` on <html>, which switches the CSS
// tokens, and kept in `theme.dark` so ECharts options are rebuilt.
export type ThemeChoice = "system" | "light" | "dark";
export const THEMES: ThemeChoice[] = ["system", "light", "dark"];

const query = typeof window === "undefined" ? null : window.matchMedia("(prefers-color-scheme: dark)");

export const theme = $state({ choice: "system" as ThemeChoice, dark: false });

function apply() {
  theme.dark = theme.choice === "system" ? (query?.matches ?? false) : theme.choice === "dark";
  if (typeof document !== "undefined") document.documentElement.dataset.theme = theme.dark ? "dark" : "light";
}

/** Chooses the theme; the caller saves it. A saved value outside the list
 *  follows the OS. */
export function setTheme(choice: string | null | undefined) {
  theme.choice = THEMES.includes(choice as ThemeChoice) ? (choice as ThemeChoice) : "system";
  apply();
}

query?.addEventListener("change", apply);
apply();
