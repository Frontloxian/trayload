import { invoke } from "@tauri-apps/api/core";

let applied: string[] = [];

/** Applies the colors of the turned-on theme addon (or puts the normal colors back). */
export async function refreshTheme(): Promise<void> {
  let vars: Record<string, string> = {};
  try {
    vars = await invoke<Record<string, string>>("active_theme");
  } catch {
    /* normal colors */
  }
  const root = document.documentElement;
  for (const k of applied) root.style.removeProperty(k);
  applied = Object.keys(vars);
  for (const [k, v] of Object.entries(vars)) root.style.setProperty(k, v);
}
