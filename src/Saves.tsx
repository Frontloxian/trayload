import { useCallback, useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { SaveEmu } from "./types";
import { dateTime } from "./util";

function size(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(0)} KB`;
  return `${(bytes / 1024 / 1024).toFixed(1)} MB`;
}

export default function Saves({ onSettings }: { onSettings: () => void }) {
  const [rows, setRows] = useState<SaveEmu[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [note, setNote] = useState<string | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [openKey, setOpenKey] = useState<string | null>(null);

  const load = useCallback(() => {
    invoke<SaveEmu[]>("list_saves")
      .then(setRows)
      .catch((e) => setError(String(e)));
  }, []);

  useEffect(() => {
    load();
    // Refresh when you come back from playing or from Explorer.
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  }, [load]);

  async function run(key: string, what: () => Promise<unknown>, done: string) {
    setError(null);
    setNote(null);
    setBusy(key);
    try {
      await what();
      setNote(done);
    } catch (e) {
      setError(String(e));
    }
    setBusy(null);
    load();
  }

  const snapshot = (e: SaveEmu) =>
    run(e.key, () => invoke("snapshot_create", { key: e.key }), `Snapshot of ${e.name} saved.`);

  const restore = (e: SaveEmu, id: string, created: number) => {
    const ok = window.confirm(
      `Restore the ${e.name} snapshot from ${dateTime(created)}?\n\nClose ${e.name} first. Files in the snapshot replace the ones with the same name. Trayload keeps a safety copy of what they replace, so you can undo this. Nothing else is deleted.`,
    );
    if (!ok) return;
    void run(
      e.key,
      () => invoke("snapshot_restore", { key: e.key, id }),
      `Restored. A safety copy of the previous files is in the list.`,
    );
  };

  const remove = (e: SaveEmu, id: string) => {
    if (!window.confirm("Delete this snapshot? Your emulator's own files are not touched.")) return;
    void run(e.key, () => invoke("snapshot_delete", { key: e.key, id }), "Snapshot deleted.");
  };

  const open = (e: SaveEmu, which: "emulator" | "snapshots") => {
    setError(null);
    invoke("open_saves_folder", { key: e.key, which }).catch((x) => setError(String(x)));
  };

  if (!rows) return <p className="muted">{error ?? "Looking for saves…"}</p>;

  return (
    <>
      <p className="muted small">
        Each emulator keeps its saves, save states and settings in its own folder. Take a snapshot before you try
        something risky, then restore it if needed. Snapshots stay on this PC. For a copy on a USB drive or another
        folder, use{" "}
        <button className="linklike" onClick={onSettings}>
          Settings, Backup
        </button>
        .
      </p>
      {error && <p className="error">{error}</p>}
      {note && (
        <p className="ok-note" aria-live="polite">
          {note}
        </p>
      )}
      {rows.length === 0 ? (
        <p className="muted">
          No installed emulator has saves to show yet. Install an emulator and play a game, then come back.
        </p>
      ) : (
        <ul className="cards">
          {rows.map((e) => (
            <li className="card" key={e.key}>
              <div className="card-main setup-head">
                <div>
                  <strong>{e.name}</strong>
                  <div className="muted small">
                    {e.files === 0
                      ? "No saves or settings found yet"
                      : `${e.files} file${e.files === 1 ? "" : "s"} · ${size(e.bytes)}${e.modified ? ` · last changed ${dateTime(e.modified)}` : ""}`}
                  </div>
                </div>
                <div className="card-actions">
                  <button className="btn" onClick={() => open(e, "emulator")}>
                    Open folder
                  </button>
                  <button className="btn primary" disabled={busy === e.key || e.files === 0} onClick={() => void snapshot(e)}>
                    {busy === e.key ? "Working…" : "Snapshot now"}
                  </button>
                </div>
              </div>
              <div className="snap-head">
                <button
                  className="linklike"
                  aria-expanded={openKey === e.key}
                  onClick={() => setOpenKey(openKey === e.key ? null : e.key)}
                >
                  {e.snapshots.length === 0
                    ? "No snapshots yet"
                    : `${e.snapshots.length} snapshot${e.snapshots.length === 1 ? "" : "s"} ${openKey === e.key ? "(hide)" : "(show)"}`}
                </button>
                {e.snapshots.length > 0 && (
                  <button className="linklike" onClick={() => open(e, "snapshots")}>
                    Open snapshots folder
                  </button>
                )}
              </div>
              {openKey === e.key && e.snapshots.length > 0 && (
                <ul className="snap-list">
                  {e.snapshots.map((s) => (
                    <li key={s.id}>
                      <span>
                        {dateTime(s.created)}{" "}
                        <span className={"pill " + (s.kind === "safety" ? "amber" : "muted")}>
                          {s.kind === "safety" ? "Safety copy" : "Snapshot"}
                        </span>
                      </span>
                      <span className="muted small">
                        {s.files} file{s.files === 1 ? "" : "s"} · {size(s.bytes)}
                      </span>
                      <span className="snap-actions">
                        <button className="btn" disabled={busy === e.key} onClick={() => restore(e, s.id, s.created)}>
                          Restore
                        </button>
                        <button className="btn" disabled={busy === e.key} onClick={() => remove(e, s.id)}>
                          Delete
                        </button>
                      </span>
                    </li>
                  ))}
                </ul>
              )}
            </li>
          ))}
        </ul>
      )}
    </>
  );
}
