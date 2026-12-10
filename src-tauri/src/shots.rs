//! Screenshots tab: a read-only gallery of the screenshots your installed emulators have taken.
//! Trayload only looks inside folders named like "Screenshots" or "snaps" in each emulator's own
//! folder, and it only ever reads image files there. Nothing is copied, changed or deleted.

use crate::{backup, installer, registry};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    fs,
    path::{Component, Path, PathBuf},
    time::UNIX_EPOCH,
};
use tauri::AppHandle;

const IMG_EXTS: &[&str] = &["png", "jpg", "jpeg", "bmp", "webp"];
const MAX_BYTES: u64 = 25 * 1024 * 1024;
const MAX_DEPTH: usize = 7;
const MAX_VISITED: usize = 30_000;
/// How many pictures per emulator are listed (the newest ones). `count` still shows the real total.
const MAX_LISTED: usize = 300;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Shot {
    /// Path inside the emulator's folder, with "/" separators.
    rel: String,
    name: String,
    modified: u64,
    bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShotEmu {
    key: String,
    name: String,
    count: u64,
    items: Vec<Shot>,
}

fn is_shot_dir(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.starts_with("screenshot") || n == "screens" || n == "snaps"
}

fn is_image(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .map(|e| IMG_EXTS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

fn find_dirs(dir: &Path, depth: usize, budget: &mut usize, out: &mut Vec<PathBuf>) {
    if depth > MAX_DEPTH || *budget == 0 {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        if *budget == 0 {
            return;
        }
        *budget -= 1;
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_symlink() || !ft.is_dir() {
            continue;
        }
        let name = e.file_name().to_string_lossy().to_string();
        if is_shot_dir(&name) {
            out.push(e.path());
        } else {
            find_dirs(&e.path(), depth + 1, budget, out);
        }
    }
}

/// Every screenshot under an emulator's folder, newest first, and the total number found.
fn scan(base: &Path) -> (Vec<Shot>, u64) {
    let mut dirs = vec![];
    let mut budget = MAX_VISITED;
    find_dirs(base, 0, &mut budget, &mut dirs);
    let mut shots = vec![];
    for d in dirs {
        let mut files = vec![];
        backup::walk_files(&d, &mut files, 0);
        for f in files.into_iter().filter(|f| is_image(f)) {
            let Ok(meta) = fs::metadata(&f) else { continue };
            let Ok(rel) = f.strip_prefix(base) else {
                continue;
            };
            let modified = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            shots.push(Shot {
                rel: rel.to_string_lossy().replace('\\', "/"),
                name: f
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default(),
                modified,
                bytes: meta.len(),
            });
        }
    }
    shots.sort_by(|a, b| b.modified.cmp(&a.modified).then(a.rel.cmp(&b.rel)));
    let total = shots.len() as u64;
    shots.truncate(MAX_LISTED);
    (shots, total)
}

/// Installed emulators that Trayload itself put in its own folder: (key, name, folder).
/// Programs you chose yourself (from an addon) are not scanned.
fn installed(app: &AppHandle) -> Result<Vec<(String, String, PathBuf)>, String> {
    let reg = registry::load(app)?;
    let root = installer::emulators_dir(app)?;
    let canon_root = fs::canonicalize(&root).unwrap_or(root.clone());
    let mut map: BTreeMap<String, (String, PathBuf)> = BTreeMap::new();
    for s in &reg.systems {
        let id = installer::slug(&s.emulator);
        let Ok(dir) = installer::emu_dir(app, &id) else {
            continue;
        };
        let Some(info) = installer::read_installed(&dir) else {
            continue;
        };
        let Ok(exe) = fs::canonicalize(dir.join(&info.exe_rel_path)) else {
            continue;
        };
        if !exe.starts_with(&canon_root) {
            continue;
        }
        let Some(base) = exe.parent().map(Path::to_path_buf) else {
            continue;
        };
        let key = base
            .strip_prefix(&canon_root)
            .map(|p| p.to_string_lossy().replace(['\\', '/'], "~"))
            .unwrap_or(id);
        map.entry(key).or_insert((s.emulator.clone(), base));
    }
    Ok(map.into_iter().map(|(k, (n, b))| (k, n, b)).collect())
}

/// Checks that `rel` names an image inside a screenshots folder under `base`, and returns its real path.
fn resolve(base: &Path, rel: &str) -> Result<PathBuf, String> {
    let r = Path::new(rel);
    let comps: Vec<Component> = r.components().collect();
    if rel.is_empty() || !comps.iter().all(|c| matches!(c, Component::Normal(_))) {
        return Err("Invalid picture path.".into());
    }
    if !is_image(r) {
        return Err("That is not a picture file.".into());
    }
    // Every folder above the file name, with at least one of them a screenshots folder.
    let dirs = &comps[..comps.len() - 1];
    if !dirs
        .iter()
        .any(|c| is_shot_dir(&c.as_os_str().to_string_lossy()))
    {
        return Err("That file is not in a screenshots folder.".into());
    }
    let real =
        fs::canonicalize(base.join(r)).map_err(|_| "That picture no longer exists.".to_string())?;
    let real_base = fs::canonicalize(base).map_err(|e| e.to_string())?;
    if !real.starts_with(&real_base) {
        return Err("That file is outside the emulator's folder.".into());
    }
    Ok(real)
}

fn find_base(app: &AppHandle, key: &str) -> Result<PathBuf, String> {
    installed(app)?
        .into_iter()
        .find(|(k, _, _)| k == key)
        .map(|(_, _, b)| b)
        .ok_or_else(|| "That emulator is not installed.".to_string())
}

#[tauri::command]
pub async fn list_screenshots(app: AppHandle) -> Result<Vec<ShotEmu>, String> {
    tokio::task::spawn_blocking(move || {
        let mut out = vec![];
        for (key, name, base) in installed(&app)? {
            let (items, count) = scan(&base);
            if count > 0 {
                out.push(ShotEmu {
                    key,
                    name,
                    count,
                    items,
                });
            }
        }
        out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        Ok(out)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// One screenshot as a data URL, for showing it in the window.
#[tauri::command]
pub async fn get_screenshot(app: AppHandle, key: String, rel: String) -> Result<String, String> {
    tokio::task::spawn_blocking(move || {
        let base = find_base(&app, &key)?;
        let path = resolve(&base, &rel)?;
        let len = fs::metadata(&path).map_err(|e| e.to_string())?.len();
        if len > MAX_BYTES {
            return Err("That picture is too large to show here. Use Show in folder.".to_string());
        }
        let bytes = fs::read(&path).map_err(|e| format!("cannot read the picture: {e}"))?;
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let mime = match ext.as_str() {
            "png" => "image/png",
            "jpg" | "jpeg" => "image/jpeg",
            "bmp" => "image/bmp",
            _ => "image/webp",
        };
        use base64::{engine::general_purpose::STANDARD, Engine};
        Ok(format!("data:{mime};base64,{}", STANDARD.encode(&bytes)))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Opens Explorer with the picture selected.
#[tauri::command]
pub fn show_screenshot(app: AppHandle, key: String, rel: String) -> Result<(), String> {
    let base = find_base(&app, &key)?;
    let path = resolve(&base, &rel)?;
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        std::process::Command::new("explorer")
            .raw_arg(format!("/select,\"{}\"", path.display()))
            .spawn()
            .map_err(|e| format!("could not open Explorer: {e}"))?;
    }
    #[cfg(not(windows))]
    {
        let dir = path.parent().unwrap_or(&base);
        std::process::Command::new("explorer")
            .arg(dir)
            .spawn()
            .map_err(|e| format!("could not open the folder: {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("trayload-shots-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn screenshot_folders_are_recognised() {
        assert!(is_shot_dir("Screenshots"));
        assert!(is_shot_dir("ScreenShots"));
        assert!(is_shot_dir("snaps"));
        assert!(is_shot_dir("screens"));
        assert!(!is_shot_dir("saves"));
        assert!(!is_shot_dir("snapshots"));
        assert!(!is_shot_dir("shaders"));
    }

    #[test]
    fn finds_only_pictures_in_screenshot_folders() {
        let base = tmp("scan");
        fs::create_dir_all(base.join("User/ScreenShots/GAME1")).unwrap();
        fs::create_dir_all(base.join("snaps")).unwrap();
        fs::create_dir_all(base.join("saves")).unwrap();
        fs::write(base.join("User/ScreenShots/GAME1/a.png"), b"x").unwrap();
        fs::write(base.join("User/ScreenShots/notes.txt"), b"x").unwrap();
        fs::write(base.join("snaps/b.JPG"), b"x").unwrap();
        fs::write(base.join("saves/c.png"), b"x").unwrap();
        fs::write(base.join("icon.png"), b"x").unwrap();
        let (shots, total) = scan(&base);
        let mut names: Vec<String> = shots.iter().map(|s| s.rel.clone()).collect();
        names.sort();
        assert_eq!(total, 2);
        assert_eq!(names, vec!["User/ScreenShots/GAME1/a.png", "snaps/b.JPG"]);
    }

    #[test]
    fn paths_that_escape_or_are_not_pictures_are_refused() {
        let base = tmp("resolve");
        fs::create_dir_all(base.join("Screenshots")).unwrap();
        fs::write(base.join("Screenshots/a.png"), b"x").unwrap();
        fs::write(base.join("Screenshots/a.txt"), b"x").unwrap();
        fs::write(base.join("secret.png"), b"x").unwrap();
        assert!(resolve(&base, "Screenshots/a.png").is_ok());
        assert!(resolve(&base, "Screenshots/../secret.png").is_err());
        assert!(resolve(&base, "../x/Screenshots/a.png").is_err());
        assert!(resolve(&base, "Screenshots/a.txt").is_err());
        assert!(resolve(&base, "secret.png").is_err());
        assert!(resolve(&base, "Screenshots/missing.png").is_err());
        assert!(resolve(&base, "").is_err());
    }
}
