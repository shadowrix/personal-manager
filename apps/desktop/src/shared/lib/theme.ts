export const THEMES = [
  { id: "blue", label: "Blue", accent: "#8B9CF7" },
  { id: "purple", label: "Purple", accent: "#C4A1FF" },
  { id: "green", label: "Green", accent: "#69D6A0" },
  { id: "red", label: "Red", accent: "#F08080" },
] as const;

export type ThemeId = (typeof THEMES)[number]["id"];

export function normalizeTheme(theme: string | undefined): ThemeId {
  if (theme === "purple" || theme === "green" || theme === "red" || theme === "blue") {
    return theme;
  }
  return "blue";
}

export function applyTheme(theme: string | undefined) {
  const id = normalizeTheme(theme);
  const selected = THEMES.find((item) => item.id === id) ?? THEMES[0];
  document.documentElement.dataset.theme = selected.id;
  document.documentElement.style.setProperty("--accent", selected.accent);
}
