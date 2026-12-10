//! Saves tab: shows what each installed emulator keeps (saves, save states, settings) and lets you
//! take snapshots of it on this PC and restore them later. Snapshots are plain copies in Trayload's
//! own data folder. Before any restore, Trayload takes a safety copy of what it is about to replace.
//! Restoring only copies files back; it never deletes anything from the emulator's folder.

use crate::backup::{self, Source};
use serde::Serialize;
use std::{
    fs,
    path::{Component, Path, PathBuf},
    time::UNIX_EPOCH,
};
use tauri::{AppHandle, Manager};

/// How many snapshots of each kind are kept per emulator. Older ones are removed automatically.
const KEEP_MANUAL: usize = 10;
const KEEP_SAFETY: usize = 5;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotInfo {
    id: String,
    created: u64,
    files: u64,
    bytes: u64,
    /// "manual" or "safety"
    kind: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveEmu {
    key: String,
    name: String,
    files: u64,
    bytes: u64,
    modified: Option<u64>,
    snapshots: Vec<SnapshotInfo>,
}

fn valid_id(id: &str) -> bool {
    match id.split_once('-') {
        Some((n, kind)) => {
            !n.is_empty()
                && n.len() <= 12
                && n.chars().all(|c| c.is_ascii_digit())
                && matches!(kind, "manual" | "safety")
        }
        None => false,
    }
}

fn snapshots_root(app: &AppHandle, key: &str) -> Result<PathBuf, String> {
    let base = app.path().app_local_data_dir().map_err(|e| e.to_string())?;
    Ok(base.join("snapshots").join(key))
}

fn find_source(app: &AppHandle, key: &str) -> Result<Source, String> {
    backup::sources(app)?
        .into_iter()
        .find(|s| s.key == key)
        .ok_or_else(|| "That emulator is not installed.".to_string())
}

fn copy_over(src: &Path, dst: &Path) -> Result<(), String> {
    if let Some(p) = dst.parent() {
        fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    fs::copy(src, dst)
        .map(|_| ())
        .map_err(|e| format!("could not copy {}: {e}", src.display()))
}

fn file_sizes(files: &[PathBuf]) -> u64 {
    files
        .iter()
        .filter_map(|f| fs::metadata(f).ok())
        .map(|m| m.len())
        .sum()
}

/// Copies everything the emulator keeps into a new snapshot folder. `None` when there is nothing to copy.
fn snapshot_into(
    s: &Source,
    root: &Path,
    kind: &str,
    mut stamp: u64,
) -> Result<Option<String>, String> {
    let files = backup::source_files(s);
    if files.is_empty() {
        return Ok(None);
    }
    let mut id = format!("{stamp:010}-{kind}");
    while root.join(&id).exists() {
        stamp += 1;
        id = format!("{stamp:010}-{kind}");
    }
    let dest = root.join(&id).join("files");
    for (abs, rel) in &files {
        if let Err(e) = copy_over(abs, &dest.join(rel)) {
            let _ = fs::remove_dir_all(root.join(&id));
            return Err(e);
        }
    }
    Ok(Some(id))
}

fn list_snapshots(root: &Path) -> Vec<SnapshotInfo> {
    let mut out = vec![];
    let Ok(rd) = fs::read_dir(root) else {
        return out;
    };
    for e in rd.flatten() {
        let id = e.file_name().to_string_lossy().to_string();
        if !valid_id(&id) {
            continue;
        }
        let Some((n, kind)) = id.split_once('-') else {
            continue;
        };
        let mut files = vec![];
        backup::walk_files(&e.path().join("files"), &mut files, 0);
        out.push(SnapshotInfo {
            created: n.parse().unwrap_or(0),
            kind: kind.to_string(),
            files: files.len() as u64,
            bytes: file_sizes(&files),
            id,
        });
    }
    out.sort_by(|a, b| b.created.cmp(&a.created).then(b.id.cmp(&a.id)));
    out
}

/// Removes the oldest snapshots of one kind beyond `keep`.
fn prune(root: &Path, kind: &str, keep: usize) {
    let old: Vec<SnapshotInfo> = list_snapshots(root)
        .into_iter()
        .filter(|s| s.kind == kind)
        .skip(keep)
        .collect();
    for s in old {
        let _ = fs::remove_dir_all(root.join(&s.id));
    }
}

/// Copies a snapshot's files back over the emulator's folder. Returns how many files were put back.
fn restore_from(snapshot: &Path, base: &Path) -> Result<u64, String> {
    let files_dir = snapshot.join("files");
    let mut files = vec![];
    backup::walk_files(&files_dir, &mut files, 0);
    if files.is_empty() {
        return Err("That snapshot is empty.".into());
    }
    let mut n = 0;
    for f in files {
        let Ok(rel) = f.strip_prefix(&files_dir) else {
            continue;
        };
        if !rel.components().all(|c| matches!(c, Component::Normal(_))) {
            continue;
        }
        copy_over(&f, &base.join(rel))?;
        n += 1;
    }
    Ok(n)
}

#[tauri::command]
pub async fn list_saves(app: AppHandle) -> Result<Vec<SaveEmu>, String> {
    tokio::task::spawn_blocking(move || {
        let mut out = vec![];
        for s in backup::sources(&app)? {
            let files = backup::source_files(&s);
            let abs: Vec<PathBuf> = files.iter().map(|(a, _)| a.clone()).collect();
            let modified = abs
                .iter()
                .filter_map(|f| fs::metadata(f).ok()?.modified().ok())
                .filter_map(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .max();
            let root = snapshots_root(&app, &s.key)?;
            out.push(SaveEmu {
                snapshots: list_snapshots(&root),
                files: abs.len() as u64,
                bytes: file_sizes(&abs),
                modified,
                key: s.key,
                name: s.name,
            });
        }
        out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        Ok(out)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn snapshot_create(app: AppHandle, key: String) -> Result<String, String> {
    tokio::task::spawn_blocking(move || {
        let s = find_source(&app, &key)?;
        let root = snapshots_root(&app, &s.key)?;
        let id = snapshot_into(&s, &root, "manual", backup::now())?
            .ok_or_else(|| "There are no saves to copy yet. Play a game first.".to_string())?;
        prune(&root, "manual", KEEP_MANUAL);
        Ok(id)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn snapshot_restore(app: AppHandle, key: String, id: String) -> Result<u64, String> {
    if !valid_id(&id) {
        return Err("Invalid snapshot.".into());
    }
    tokio::task::spawn_blocking(move || {
        let s = find_source(&app, &key)?;
        let root = snapshots_root(&app, &s.key)?;
        let snap = root.join(&id);
        if !snap.is_dir() {
            return Err("That snapshot no longer exists.".to_string());
        }
        // A safety copy first, so a restore can always be undone.
        snapshot_into(&s, &root, "safety", backup::now())?;
        let n = restore_from(&snap, &s.base)?;
        prune(&root, "safety", KEEP_SAFETY);
        Ok(n)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn snapshot_delete(app: AppHandle, key: String, id: String) -> Result<(), String> {
    if !valid_id(&id) {
        return Err("Invalid snapshot.".into());
    }
    let s = find_source(&app, &key)?;
    let dir = snapshots_root(&app, &s.key)?.join(&id);
    if dir.is_dir() {
        fs::remove_dir_all(&dir).map_err(|e| format!("could not delete the snapshot: {e}"))?;
    }
    Ok(())
}

/// Opens the emulator's own folder ("emulator") or its snapshots folder ("snapshots") in Explorer.
#[tauri::command]
pub fn open_saves_folder(app: AppHandle, key: String, which: String) -> Result<(), String> {
    let s = find_source(&app, &key)?;
    let folder = match which.as_str() {
        "emulator" => s.base.clone(),
        "snapshots" => snapshots_root(&app, &s.key)?,
        _ => return Err("Unknown folder.".into()),
    };
    fs::create_dir_all(&folder)
        .map_err(|e| format!("could not create {}: {e}", folder.display()))?;
    std::process::Command::new("explorer")
        .arg(&folder)
        .spawn()
        .map_err(|e| format!("could not open Explorer: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("trayload-saves-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn source(base: &Path) -> Source {
        Source {
            key: "emu".into(),
            name: "Emu".into(),
            base: base.to_path_buf(),
            rels: vec!["saves".into(), "settings.ini".into()],
        }
    }

    #[test]
    fn ids_are_checked() {
        assert!(valid_id("0001700000-manual"));
        assert!(valid_id("1-safety"));
        assert!(!valid_id("../x-manual"));
        assert!(!valid_id("12-other"));
        assert!(!valid_id("-manual"));
        assert!(!valid_id("1234567890123-manual"));
        assert!(!valid_id("manual"));
    }

    #[test]
    fn nothing_to_copy_makes_no_snapshot() {
        let base = tmp("empty-base");
        let root = tmp("empty-root");
        assert_eq!(
            snapshot_into(&source(&base), &root, "manual", 100).unwrap(),
            None
        );
        assert!(list_snapshots(&root).is_empty());
    }

    #[test]
    fn snapshot_then_restore_puts_files_back_and_keeps_a_safety_copy_possible() {
        let base = tmp("rt-base");
        let root = tmp("rt-root");
        fs::create_dir_all(base.join("saves/slot1")).unwrap();
        fs::write(base.join("saves/slot1/a.sav"), b"one").unwrap();
        fs::write(base.join("settings.ini"), b"x=1").unwrap();
        let s = source(&base);
        let id = snapshot_into(&s, &root, "manual", 100).unwrap().unwrap();
        assert_eq!(id, "0000000100-manual");
        // Change and add files, then restore.
        fs::write(base.join("saves/slot1/a.sav"), b"changed").unwrap();
        fs::write(base.join("saves/slot1/new.sav"), b"new").unwrap();
        let safety = snapshot_into(&s, &root, "safety", 101).unwrap().unwrap();
        let n = restore_from(&root.join(&id), &base).unwrap();
        assert_eq!(n, 2);
        assert_eq!(fs::read(base.join("saves/slot1/a.sav")).unwrap(), b"one");
        // Files that were not in the snapshot are left alone.
        assert_eq!(fs::read(base.join("saves/slot1/new.sav")).unwrap(), b"new");
        // The safety copy holds the state before the restore.
        let kept = fs::read(root.join(&safety).join("files/saves/slot1/a.sav")).unwrap();
        assert_eq!(kept, b"changed");
        let list = list_snapshots(&root);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].kind, "safety");
        assert_eq!(list[1].files, 2);
    }

    #[test]
    fn two_snapshots_in_the_same_second_do_not_collide() {
        let base = tmp("same-base");
        let root = tmp("same-root");
        fs::write(base.join("settings.ini"), b"x").unwrap();
        let s = source(&base);
        let a = snapshot_into(&s, &root, "manual", 50).unwrap().unwrap();
        let b = snapshot_into(&s, &root, "manual", 50).unwrap().unwrap();
        assert_ne!(a, b);
    }

    #[test]
    fn only_the_newest_snapshots_are_kept() {
        let base = tmp("prune-base");
        let root = tmp("prune-root");
        fs::write(base.join("settings.ini"), b"x").unwrap();
        let s = source(&base);
        for t in 1..=5 {
            snapshot_into(&s, &root, "manual", t).unwrap();
        }
        snapshot_into(&s, &root, "safety", 9).unwrap();
        prune(&root, "manual", 3);
        let list = list_snapshots(&root);
        let manual: Vec<u64> = list
            .iter()
            .filter(|x| x.kind == "manual")
            .map(|x| x.created)
            .collect();
        assert_eq!(manual, vec![5, 4, 3]);
        assert_eq!(list.iter().filter(|x| x.kind == "safety").count(), 1);
    }

    #[test]
    fn an_empty_snapshot_cannot_be_restored() {
        let base = tmp("emptysnap-base");
        let snap = tmp("emptysnap-snap");
        assert!(restore_from(&snap, &base).is_err());
    }
}
