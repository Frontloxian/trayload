import { invoke } from "@tauri-apps/api/core";

let applied: string[] = [];

// A theme only has to give a background and a text color. Anything it leaves out is worked out from
// those, so a theme of a few hex colors still looks finished. Order matters: each line may use the
// ones above it.
const DERIVED: [string, string][] = [
  ["--panel", "color-mix(in srgb, var(--ground), var(--text) 7%)"],
  ["--sidebar", "color-mix(in srgb, var(--ground), var(--text) 3%)"],
  ["--border", "color-mix(in srgb, var(--ground), var(--text) 16%)"],
  ["--line", "color-mix(in srgb, var(--ground), var(--text) 20%)"],
  ["--muted", "color-mix(in srgb, var(--text) 60%, var(--ground))"],
  ["--active", "color-mix(in srgb, var(--ground), var(--primary) 30%)"],
  ["--card-top", "color-mix(in srgb, var(--panel), var(--text) 3%)"],
  ["--card-bottom", "color-mix(in srgb, var(--panel) 60%, var(--ground))"],
  ["--glow", "color-mix(in srgb, var(--accent) 16%, transparent)"],
];

interface ActiveTheme {
  scheme: string;
  colors: Record<string, string>;
}

/** Applies the turned-on theme addon (or puts the normal colors back). */
export async function refreshTheme(): Promise<void> {
  let theme: ActiveTheme = { scheme: "", colors: {} };
  try {
    theme = await invoke<ActiveTheme>("active_theme");
  } catch {
    /* normal colors */
  }
  const root = document.documentElement;
  for (const k of applied) root.style.removeProperty(k);
  applied = [];
  const has = Object.keys(theme.colors).length > 0;
  if (has) {
    for (const [k, v] of Object.entries(theme.colors)) {
      root.style.setProperty(k, v);
      applied.push(k);
    }
    for (const [k, v] of DERIVED) {
      if (!(k in theme.colors)) {
        root.style.setProperty(k, v);
        applied.push(k);
      }
    }
  }
  if (has && theme.scheme === "light") {
    root.dataset.scheme = "light";
    root.style.colorScheme = "light";
  } else {
    delete root.dataset.scheme;
    root.style.colorScheme = "";
  }
}
