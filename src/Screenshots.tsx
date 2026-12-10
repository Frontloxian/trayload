import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Dialog } from "./Overlays";
import type { Shot, ShotEmu } from "./types";
import { dateTime } from "./util";

const PAGE = 24;

// Pictures are loaded once and kept for the session, a few at a time.
const cache = new Map<string, string>();

function key(emu: string, s: Shot) {
  return `${emu}/${s.rel}`;
}

function Thumb({ emu, shot, onOpen }: { emu: string; shot: Shot; onOpen: () => void }) {
  const k = key(emu, shot);
  const [src, setSrc] = useState<string | null>(cache.get(k) ?? null);
  const [failed, setFailed] = useState(false);
  const ref = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    if (src || failed) return;
    const el = ref.current;
    if (!el) return;
    let live = true;
    // Only load a picture when it scrolls into view.
    const io = new IntersectionObserver((entries) => {
      if (!entries.some((e) => e.isIntersecting)) return;
      io.disconnect();
      invoke<string>("get_screenshot", { key: emu, rel: shot.rel })
        .then((url) => {
          cache.set(k, url);
          if (live) setSrc(url);
        })
        .catch(() => live && setFailed(true));
    });
    io.observe(el);
    return () => {
      live = false;
      io.disconnect();
    };
  }, [emu, shot.rel, k, src, failed]);

  return (
    <button ref={ref} className="shot" onClick={onOpen} title={`${shot.name}\n${dateTime(shot.modified)}`}>
      {src ? <img src={src} alt={shot.name} /> : <span className="muted small">{failed ? "Can't show this one" : "…"}</span>}
    </button>
  );
}

export default function Screenshots() {
  const [rows, setRows] = useState<ShotEmu[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [filter, setFilter] = useState("all");
  const [shown, setShown] = useState(PAGE);
  const [view, setView] = useState<{ emu: ShotEmu; shot: Shot } | null>(null);
  const [big, setBig] = useState<string | null>(null);
  const [bigErr, setBigErr] = useState<string | null>(null);

  const load = useCallback(() => {
    invoke<ShotEmu[]>("list_screenshots")
      .then(setRows)
      .catch((e) => setError(String(e)));
  }, []);

  useEffect(() => {
    load();
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  }, [load]);

  useEffect(() => {
    setBig(null);
    setBigErr(null);
    if (!view) return;
    const k = key(view.emu.key, view.shot);
    const hit = cache.get(k);
    if (hit) {
      setBig(hit);
      return;
    }
    let live = true;
    invoke<string>("get_screenshot", { key: view.emu.key, rel: view.shot.rel })
      .then((u) => {
        cache.set(k, u);
        if (live) setBig(u);
      })
      .catch((e) => live && setBigErr(String(e)));
    return () => {
      live = false;
    };
  }, [view]);

  if (!rows) return <p className="muted">{error ?? "Looking for screenshots…"}</p>;
  if (rows.length === 0) {
    return (
      <>
        {error && <p className="error">{error}</p>}
        <p className="muted">
          No screenshots found yet. Take one in an emulator (each has its own key for it) and it appears here. Trayload
          only looks inside the "Screenshots" folders of emulators it installed.
        </p>
      </>
    );
  }

  const all = rows
    .filter((r) => filter === "all" || r.key === filter)
    .flatMap((r) => r.items.map((s) => ({ emu: r, shot: s })))
    .sort((a, b) => b.shot.modified - a.shot.modified);
  const total = rows.filter((r) => filter === "all" || r.key === filter).reduce((n, r) => n + r.count, 0);

  return (
    <>
      <div className="toolbar">
        <label className="muted small">
          Show{" "}
          <select
            value={filter}
            onChange={(e) => {
              setFilter(e.target.value);
              setShown(PAGE);
            }}
          >
            <option value="all">All emulators</option>
            {rows.map((r) => (
              <option key={r.key} value={r.key}>
                {r.name} ({r.count})
              </option>
            ))}
          </select>
        </label>
        <span className="spacer" />
        <button className="btn" onClick={load}>
          Refresh
        </button>
      </div>
      <p className="muted small">
        Newest first. Trayload only reads these pictures; it never changes or deletes them.
        {total > all.length ? ` Showing the newest ${all.length} of ${total}.` : ""}
      </p>
      {error && <p className="error">{error}</p>}
      <div className="shot-grid">
        {all.slice(0, shown).map(({ emu, shot }) => (
          <Thumb key={key(emu.key, shot)} emu={emu.key} shot={shot} onOpen={() => setView({ emu, shot })} />
        ))}
      </div>
      {shown < all.length && (
        <p>
          <button className="btn" onClick={() => setShown((n) => n + PAGE)}>
            Show more
          </button>
        </p>
      )}
      {view && (
        <Dialog title={view.shot.name} onClose={() => setView(null)} wide>
          <div className="shot-big">
            {big ? <img src={big} alt={view.shot.name} /> : <p className="muted">{bigErr ?? "Loading…"}</p>}
          </div>
          <p className="muted small">
            {view.emu.name} · {dateTime(view.shot.modified)}
          </p>
          <div className="dialog-actions">
            <button
              className="btn"
              onClick={() =>
                void invoke("show_screenshot", { key: view.emu.key, rel: view.shot.rel }).catch((e) => setBigErr(String(e)))
              }
            >
              Show in folder
            </button>
            <button className="btn primary" onClick={() => setView(null)}>
              Close
            </button>
          </div>
        </Dialog>
      )}
    </>
  );
}
