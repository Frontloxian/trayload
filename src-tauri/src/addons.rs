//! Data-only addons. An addon is one small `addon.json` file (alone, in a folder, or inside a .zip).
//! Nothing from an addon ever runs: Trayload reads the file, checks every field against fixed rules,
//! and keeps only that file. Two kinds so far:
//!
//! * `theme`: colors for the app, from a fixed list of color names.
//! * `news`: extra news feeds. These are the one thing that can reach a new website, so the hosts are
//!   shown before anything is added, are plain `https` sites, and are only used while the addon is on.
//!
//! Code-running addons are a separate, later feature with permissions of their own.

use regex::Regex;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::Read,
    net::IpAddr,
    path::{Path, PathBuf},
};
use tauri::{AppHandle, Emitter, Manager};

const MAX_MANIFEST: u64 = 256 * 1024;

const BUNDLED: &[&str] = &[
    include_str!("../resources/addons/graphite.json"),
    include_str!("../resources/addons/forest.json"),
    include_str!("../resources/addons/ember.json"),
    include_str!("../resources/addons/high-contrast.json"),
    include_str!("../resources/addons/daylight.json"),
    include_str!("../resources/addons/violet.json"),
    include_str!("../resources/addons/mednafen-pc-engine.json"),
    include_str!("../resources/addons/mednafen-lynx.json"),
    include_str!("../resources/addons/mednafen-wonderswan.json"),
    include_str!("../resources/addons/mednafen-neo-geo-pocket.json"),
    include_str!("../resources/addons/mednafen-virtual-boy.json"),
    include_str!("../resources/addons/stella-atari-2600.json"),
];

/// The systems an emulator addon may bring back: the ones Trayload has no emulator for.
const RETIRED_IDS: &[&str] = &[
    "pce", "a2600", "a5200", "a7800", "lynx", "jaguar", "ngp", "wswan", "vb", "pokemini", "coleco", "intv", "vectrex",
    "msx", "3do", "pcfx",
];

/// The only color names a theme can set.
pub const THEME_VARS: &[&str] = &[
    "--ground",
    "--sidebar",
    "--panel",
    "--border",
    "--text",
    "--muted",
    "--primary",
    "--accent",
    "--active",
    "--glow",
    "--card-top",
    "--card-bottom",
    "--line",
];

fn e<T: ToString>(x: T) -> String {
    x.to_string()
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct FeedEntry {
    id: String,
    name: String,
    url: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct SysDef {
    id: String,
    exts: Vec<String>,
    /// The libretro-thumbnails folder name for box art, for example "Atari - 2600".
    #[serde(rename = "artRepo", default)]
    art_repo: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct EmuDef {
    name: String,
    homepage: String,
    /// How to start a game. Exactly one item must be "{rom}".
    args: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    id: String,
    name: String,
    #[serde(default)]
    version: String,
    #[serde(default)]
    author: String,
    #[serde(default)]
    description: String,
    #[serde(rename = "type")]
    kind: String,
    /// "dark" (the default) or "light"
    #[serde(default)]
    scheme: String,
    #[serde(default)]
    colors: BTreeMap<String, String>,
    #[serde(default)]
    feeds: Vec<FeedEntry>,
    #[serde(default)]
    system: Option<SysDef>,
    #[serde(default)]
    emulator: Option<EmuDef>,
}

fn id_ok(s: &str) -> bool {
    Regex::new(r"^[a-z0-9][a-z0-9-]{1,39}$").unwrap().is_match(s)
}

/// Colors are hex: #rgb, #rrggbb, or #rrggbbaa (the last two digits are transparency).
fn color_ok(v: &str) -> bool {
    Regex::new(r"^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$")
        .unwrap()
        .is_match(v)
}

/// The site a feed address points to, if it is an ordinary public https address.
fn feed_host(url: &str) -> Option<String> {
    let u = reqwest::Url::parse(url).ok()?;
    if u.scheme() != "https" || !u.username().is_empty() || u.password().is_some() || u.port().is_some() {
        return None;
    }
    let host = u.host_str()?.to_lowercase();
    if !host.contains('.') || host.parse::<IpAddr>().is_ok() || host.ends_with(".local") || host.ends_with(".internal")
    {
        return None;
    }
    Some(host)
}

fn parse(text: &str) -> Result<Manifest, String> {
    let value: serde_json::Value = serde_json::from_str(text).map_err(|x| format!("addon.json is not valid: {x}"))?;
    match value.get("type").and_then(|t| t.as_str()) {
        Some("theme") | Some("news") | Some("emulator") => {}
        Some(_) => return Err("This addon needs a newer version of Trayload.".into()),
        None => return Err("addon.json has no \"type\".".into()),
    }
    let m: Manifest = serde_json::from_value(value)
        .map_err(|x| format!("addon.json has something Trayload does not understand: {x}"))?;
    validate(&m)?;
    Ok(m)
}

fn validate(m: &Manifest) -> Result<(), String> {
    if !id_ok(&m.id) {
        return Err("The addon id must be 2 to 40 letters, numbers or dashes (lowercase).".into());
    }
    if m.name.trim().is_empty() || m.name.chars().count() > 60 {
        return Err("The addon name must be 1 to 60 characters.".into());
    }
    if m.version.chars().count() > 20 || m.author.chars().count() > 60 || m.description.chars().count() > 300 {
        return Err("The version, author or description is too long.".into());
    }
    if m.kind != "emulator" && (m.system.is_some() || m.emulator.is_some()) {
        return Err("Only an emulator addon can have a system or an emulator.".into());
    }
    match m.kind.as_str() {
        "emulator" => {
            if !m.colors.is_empty() || !m.scheme.is_empty() || !m.feeds.is_empty() {
                return Err("An emulator addon cannot have colors or feeds.".into());
            }
            let (Some(sys), Some(emu)) = (&m.system, &m.emulator) else {
                return Err("An emulator addon needs a \"system\" and an \"emulator\".".into());
            };
            if !RETIRED_IDS.contains(&sys.id.as_str()) {
                return Err(format!("\"{}\" is not a system that addons can bring back.", sys.id));
            }
            let ext_re = Regex::new(r"^[a-z0-9]{1,8}$").unwrap();
            if sys.exts.is_empty() || sys.exts.len() > 12 || sys.exts.iter().any(|x| !ext_re.is_match(x)) {
                return Err("The file types must be 1 to 12 lowercase extensions like \"pce\" (no dot).".into());
            }
            if !sys.art_repo.is_empty()
                && !Regex::new(r"^[A-Za-z0-9 _.()+&'-]{1,80}$")
                    .unwrap()
                    .is_match(&sys.art_repo)
            {
                return Err("\"artRepo\" has characters that are not allowed.".into());
            }
            if !Regex::new(r"^[A-Za-z0-9][A-Za-z0-9 .+_-]{0,39}$")
                .unwrap()
                .is_match(&emu.name)
            {
                return Err("The emulator name must be 1 to 40 letters, numbers, spaces or . + _ -".into());
            }
            if feed_host(&emu.homepage).is_none() {
                return Err("The emulator's website must be a plain https address of a public website.".into());
            }
            if emu.args.is_empty()
                || emu.args.len() > 12
                || emu.args.iter().filter(|a| a.as_str() == "{rom}").count() != 1
                || emu
                    .args
                    .iter()
                    .any(|a| a.chars().count() > 200 || a.chars().any(|c| c.is_control()))
            {
                return Err(
                    "\"args\" must have up to 12 items, no control characters, and exactly one \"{rom}\".".into(),
                );
            }
        }
        "theme" => {
            if !m.feeds.is_empty() {
                return Err("A theme cannot have feeds.".into());
            }
            if !m.scheme.is_empty() && m.scheme != "dark" && m.scheme != "light" {
                return Err("\"scheme\" must be \"dark\" or \"light\".".into());
            }
            if !m.colors.contains_key("--ground") || !m.colors.contains_key("--text") {
                return Err(
                    "A theme needs at least \"--ground\" (the background) and \"--text\" (the text color).".into(),
                );
            }
            if m.colors.len() > THEME_VARS.len() {
                return Err("A theme has too many colors.".into());
            }
            for (k, v) in &m.colors {
                if !THEME_VARS.contains(&k.as_str()) {
                    return Err(format!("\"{k}\" is not a color a theme can set."));
                }
                if !color_ok(v) {
                    return Err(format!(
                        "\"{v}\" is not a hex color (use #rrggbb, for example #1f66e0)."
                    ));
                }
            }
        }
        "news" => {
            if !m.colors.is_empty() || !m.scheme.is_empty() {
                return Err("A news addon cannot have colors.".into());
            }
            if m.feeds.is_empty() || m.feeds.len() > 8 {
                return Err("A news addon needs between 1 and 8 feeds.".into());
            }
            let mut seen: Vec<&str> = vec![];
            for f in &m.feeds {
                if !id_ok(&f.id) || seen.contains(&f.id.as_str()) {
                    return Err(format!("The feed id \"{}\" is not valid or is used twice.", f.id));
                }
                seen.push(&f.id);
                if f.name.trim().is_empty() || f.name.chars().count() > 60 {
                    return Err("A feed name must be 1 to 60 characters.".into());
                }
                if feed_host(&f.url).is_none() {
                    return Err(format!(
                        "\"{}\" is not allowed: feeds must be plain https addresses of a public website.",
                        f.url
                    ));
                }
            }
        }
        _ => return Err("This addon needs a newer version of Trayload.".into()),
    }
    Ok(())
}

fn hosts_of(m: &Manifest) -> Vec<String> {
    let mut v: Vec<String> = m.feeds.iter().filter_map(|f| feed_host(&f.url)).collect();
    v.sort();
    v.dedup();
    v
}

// ---------- reading the file ----------

fn read_limited<R: Read>(r: R) -> Result<String, String> {
    let mut buf = String::new();
    r.take(MAX_MANIFEST + 1)
        .read_to_string(&mut buf)
        .map_err(|_| "The file is not text.".to_string())?;
    if buf.len() as u64 > MAX_MANIFEST {
        return Err("addon.json is too large.".into());
    }
    Ok(buf)
}

/// Reads addon.json from a folder, a .zip, or a .json file. Nothing else in a folder or zip is read.
fn read_manifest(path: &Path) -> Result<Manifest, String> {
    let text = if path.is_dir() {
        read_limited(
            fs::File::open(path.join("addon.json")).map_err(|_| "That folder has no addon.json.".to_string())?,
        )?
    } else {
        let ext = path
            .extension()
            .map(|x| x.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        match ext.as_str() {
            "json" => read_limited(fs::File::open(path).map_err(e)?)?,
            "zip" => {
                let mut z = zip::ZipArchive::new(fs::File::open(path).map_err(e)?)
                    .map_err(|_| "That is not a zip file.".to_string())?;
                let mut found: Option<usize> = None;
                for i in 0..z.len() {
                    let f = z.by_index(i).map_err(e)?;
                    let name = f.name().replace('\\', "/");
                    if name == "addon.json" || (name.ends_with("/addon.json") && name.matches('/').count() == 1) {
                        found = Some(i);
                        break;
                    }
                }
                let i = found.ok_or_else(|| "The zip has no addon.json.".to_string())?;
                read_limited(z.by_index(i).map_err(e)?)?
            }
            _ => return Err("Choose an addon .zip, .json file, or folder.".into()),
        }
    };
    parse(&text)
}

// ---------- where addons live ----------

fn dir(app: &AppHandle) -> Result<PathBuf, String> {
    let d = app.path().app_data_dir().map_err(e)?.join("addons");
    fs::create_dir_all(&d).map_err(e)?;
    Ok(d)
}

#[derive(Default, Serialize, Deserialize)]
struct State {
    enabled: Vec<String>,
}

fn read_state(app: &AppHandle) -> State {
    dir(app)
        .ok()
        .and_then(|d| fs::read_to_string(d.join("state.json")).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn write_state(app: &AppHandle, s: &State) -> Result<(), String> {
    let d = dir(app)?;
    let tmp = d.join("state.json.tmp");
    fs::write(&tmp, serde_json::to_string(s).map_err(e)?).map_err(e)?;
    fs::rename(&tmp, d.join("state.json")).map_err(e)
}

struct Entry {
    m: Manifest,
    bundled: bool,
}

fn load_all(app: &AppHandle) -> Vec<Entry> {
    let mut out: Vec<Entry> = BUNDLED
        .iter()
        .filter_map(|t| parse(t).ok())
        .map(|m| Entry { m, bundled: true })
        .collect();
    if let Ok(d) = dir(app) {
        if let Ok(rd) = fs::read_dir(d) {
            let mut found: Vec<Manifest> = rd
                .filter_map(Result::ok)
                .filter(|x| x.path().is_dir())
                .filter_map(|x| fs::read_to_string(x.path().join("addon.json")).ok())
                .filter_map(|t| parse(&t).ok())
                .collect();
            found.sort_by(|a, b| a.name.cmp(&b.name));
            for m in found {
                if !out.iter().any(|x| x.m.id == m.id) {
                    out.push(Entry { m, bundled: false });
                }
            }
        }
    }
    out
}

// ---------- what the screens see ----------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedInfo {
    name: String,
    url: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AddonInfo {
    id: String,
    name: String,
    version: String,
    author: String,
    description: String,
    kind: String,
    scheme: String,
    enabled: bool,
    bundled: bool,
    colors: BTreeMap<String, String>,
    feeds: Vec<FeedInfo>,
    hosts: Vec<String>,
    /// For an emulator addon: the system it is for, the program, and its website.
    emulator: Option<EmuInfo>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EmuInfo {
    system: String,
    program: String,
    homepage: String,
    exts: Vec<String>,
}

fn info(en: &Entry, enabled: bool) -> AddonInfo {
    let m = &en.m;
    AddonInfo {
        id: m.id.clone(),
        name: m.name.clone(),
        version: m.version.clone(),
        author: m.author.clone(),
        description: m.description.clone(),
        kind: m.kind.clone(),
        scheme: if m.scheme.is_empty() {
            "dark".into()
        } else {
            m.scheme.clone()
        },
        enabled,
        bundled: en.bundled,
        colors: m.colors.clone(),
        feeds: m
            .feeds
            .iter()
            .map(|f| FeedInfo {
                name: f.name.clone(),
                url: f.url.clone(),
            })
            .collect(),
        hosts: hosts_of(m),
        emulator: match (&m.system, &m.emulator) {
            (Some(s), Some(e)) => Some(EmuInfo {
                system: s.id.clone(),
                program: e.name.clone(),
                homepage: e.homepage.clone(),
                exts: s.exts.clone(),
            }),
            _ => None,
        },
    }
}

#[tauri::command]
pub fn list_addons(app: AppHandle) -> Vec<AddonInfo> {
    let st = read_state(&app);
    load_all(&app)
        .iter()
        .map(|x| info(x, st.enabled.contains(&x.m.id)))
        .collect()
}

/// What an addon contains, so the person can see it before adding it.
#[tauri::command]
pub fn preview_addon(app: AppHandle, path: String) -> Result<AddonInfo, String> {
    let m = read_manifest(Path::new(&path))?;
    let known = load_all(&app).iter().any(|x| x.m.id == m.id);
    let en = Entry { m, bundled: false };
    let mut i = info(&en, false);
    i.enabled = known; // reused to mean "already added"
    Ok(i)
}

#[tauri::command]
pub fn install_addon(app: AppHandle, path: String, enable: bool) -> Result<AddonInfo, String> {
    let m = read_manifest(Path::new(&path))?;
    if BUNDLED.iter().filter_map(|t| parse(t).ok()).any(|b| b.id == m.id) {
        return Err("That id is used by a built-in addon.".into());
    }
    let target = dir(&app)?.join(&m.id);
    fs::create_dir_all(&target).map_err(e)?;
    // Only the checked manifest is kept, never anything else from the folder or zip.
    fs::write(target.join("addon.json"), serde_json::to_string_pretty(&m).map_err(e)?).map_err(e)?;
    if enable {
        set_enabled(&app, &m.id, true)?;
    } else {
        changed(&app);
    }
    let st = read_state(&app);
    Ok(info(
        &Entry {
            m: m.clone(),
            bundled: false,
        },
        st.enabled.contains(&m.id),
    ))
}

fn set_enabled(app: &AppHandle, id: &str, on: bool) -> Result<(), String> {
    let all = load_all(app);
    let Some(target) = all.iter().find(|x| x.m.id == id) else {
        return Err("That addon is not installed.".into());
    };
    let mut st = read_state(app);
    st.enabled.retain(|x| x != id);
    if on {
        // Only one theme at a time.
        if target.m.kind == "theme" {
            st.enabled
                .retain(|x| !all.iter().any(|a| &a.m.id == x && a.m.kind == "theme"));
        }
        // And one emulator addon per system.
        if let Some(sys) = &target.m.system {
            st.enabled.retain(|x| {
                !all.iter()
                    .any(|a| &a.m.id == x && a.m.system.as_ref().map(|y| &y.id) == Some(&sys.id))
            });
        }
        st.enabled.push(id.to_string());
    }
    write_state(app, &st)?;
    changed(app);
    Ok(())
}

#[tauri::command]
pub fn set_addon_enabled(app: AppHandle, id: String, enabled: bool) -> Result<(), String> {
    set_enabled(&app, &id, enabled)
}

#[tauri::command]
pub fn remove_addon(app: AppHandle, id: String) -> Result<(), String> {
    if !id_ok(&id) {
        return Err("Bad addon id.".into());
    }
    if load_all(&app).iter().any(|x| x.m.id == id && x.bundled) {
        return Err("Built-in addons can't be removed. Turn them off instead.".into());
    }
    let d = dir(&app)?.join(&id);
    if d.is_dir() {
        fs::remove_dir_all(&d).map_err(e)?;
    }
    let mut st = read_state(&app);
    st.enabled.retain(|x| x != &id);
    write_state(&app, &st)?;
    changed(&app);
    Ok(())
}

#[derive(Serialize, Default)]
pub struct ActiveTheme {
    scheme: String,
    colors: BTreeMap<String, String>,
}

/// The turned-on theme, if any.
#[tauri::command]
pub fn active_theme(app: AppHandle) -> ActiveTheme {
    let st = read_state(&app);
    load_all(&app)
        .into_iter()
        .find(|x| x.m.kind == "theme" && st.enabled.contains(&x.m.id))
        .map(|x| ActiveTheme {
            scheme: if x.m.scheme == "light" {
                "light".into()
            } else {
                "dark".into()
            },
            colors: x.m.colors,
        })
        .unwrap_or_default()
}

/// Feeds from turned-on news addons: (id, name, url).
pub fn enabled_feeds(app: &AppHandle) -> Vec<(String, String, String)> {
    let st = read_state(app);
    let mut out = vec![];
    for en in load_all(app) {
        if en.m.kind == "news" && st.enabled.contains(&en.m.id) {
            for f in &en.m.feeds {
                out.push((format!("addon-{}-{}", en.m.id, f.id), f.name.clone(), f.url.clone()));
            }
        }
    }
    out
}

/// Adds the systems of turned-on emulator addons to the list in use. Each one takes the place of the
/// "no emulator" entry for that system. The program itself is always one the person chose.
pub fn extend_registry(app: &AppHandle, reg: &mut crate::registry::Registry) {
    use crate::registry::{Source, System};
    let st = read_state(app);
    for en in load_all(app) {
        let (Some(sys), Some(emu)) = (&en.m.system, &en.m.emulator) else {
            continue;
        };
        if !st.enabled.contains(&en.m.id) {
            continue;
        }
        // Never take over the name of an emulator Trayload already installs.
        let slug = crate::installer::slug(&emu.name);
        if reg
            .systems
            .iter()
            .any(|s| crate::installer::slug(&s.emulator) == slug && !matches!(s.source, Source::Own { .. }))
        {
            continue;
        }
        let Some(pos) = reg.retired.iter().position(|r| r.id == sys.id) else {
            continue;
        };
        let retired = reg.retired.remove(pos);
        reg.systems.push(System {
            id: sys.id.clone(),
            name: retired.name,
            emulator: emu.name.clone(),
            source: Source::Own {
                homepage: emu.homepage.clone(),
            },
            exts: sys.exts.clone(),
            exe_pattern: None,
            portable_marker: None,
            launch_args: Some(emu.args.clone()),
            art_repos: if sys.art_repo.is_empty() {
                None
            } else {
                Some(vec![sys.art_repo.clone()])
            },
            setup: None,
            tier: None,
            aliases: vec![],
            backup: vec![],
            warning: Some(
                "This program comes from an addon. Trayload does not download it: choose your own copy.".into(),
            ),
        });
    }
}

/// Tells the News tab which extra sites it may read: only those of turned-on news addons.
pub fn apply_hosts(app: &AppHandle) {
    let hosts: Vec<String> = enabled_feeds(app).iter().filter_map(|(_, _, u)| feed_host(u)).collect();
    crate::news::set_extra_hosts(hosts);
}

fn changed(app: &AppHandle) {
    apply_hosts(app);
    crate::news::forget_cache(app);
    let _ = app.emit("addons-changed", ());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn theme(colors: &str) -> String {
        format!(r#"{{"id":"my-theme","name":"T","type":"theme","colors":{colors}}}"#)
    }

    #[test]
    fn built_in_addons_are_all_valid() {
        for t in BUNDLED {
            let m = parse(t).unwrap();
            if m.kind == "theme" {
                assert!(
                    m.colors.contains_key("--ground") && m.colors.contains_key("--text"),
                    "{}",
                    m.id
                );
            }
        }
        let ids: Vec<String> = BUNDLED.iter().map(|t| parse(t).unwrap().id).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(ids.len(), sorted.len(), "built-in ids must be unique");
    }

    #[test]
    fn addons_can_only_bring_back_systems_trayload_retired() {
        let reg: crate::registry::Registry = serde_json::from_str(include_str!("../resources/emulators.json")).unwrap();
        let mut a: Vec<&str> = reg.retired.iter().map(|r| r.id.as_str()).collect();
        let mut b: Vec<&str> = RETIRED_IDS.to_vec();
        a.sort();
        b.sort();
        assert_eq!(a, b);
    }

    fn emu(extra: &str) -> String {
        format!(
            r#"{{"id":"my-emu","name":"E","type":"emulator","system":{{"id":"pce","exts":["pce"]}},"emulator":{{"name":"Mednafen","homepage":"https://mednafen.github.io/","args":["{{rom}}"]{extra}}}}}"#
        )
    }

    #[test]
    fn an_emulator_addon_needs_one_rom_slot_and_a_public_website() {
        assert!(parse(&emu("")).is_ok());
        assert!(parse(&emu("").replace(r#""args":["{rom}"]"#, r#""args":["-x"]"#)).is_err());
        assert!(parse(&emu("").replace(r#""args":["{rom}"]"#, r#""args":["{rom}","{rom}"]"#)).is_err());
        assert!(parse(&emu("").replace("https://mednafen.github.io/", "http://mednafen.github.io/")).is_err());
        assert!(parse(&emu("").replace(r#""id":"pce""#, r#""id":"windows""#)).is_err());
        assert!(parse(&emu("").replace(r#""exts":["pce"]"#, r#""exts":["P.C"]"#)).is_err());
        assert!(parse(&emu("").replace("Mednafen", "Bad;Name")).is_err());
    }

    #[test]
    fn a_theme_is_hex_colors_from_a_fixed_list() {
        assert!(parse(&theme(r##"{"--ground":"#101010","--text":"#fff"}"##)).is_ok());
        assert!(parse(&theme(
            r##"{"--ground":"#101010","--text":"#eeeeee","--glow":"#6ea8ff29"}"##
        ))
        .is_ok());
        // Needs a background and a text color.
        assert!(parse(&theme(r##"{"--ground":"#101010"}"##)).is_err());
        assert!(parse(&theme("{}")).is_err());
        // Only hex: no names, functions, urls or rgba().
        assert!(parse(&theme(r##"{"--ground":"red","--text":"#fff"}"##)).is_err());
        assert!(parse(&theme(r##"{"--ground":"rgba(1, 2, 3, .5)","--text":"#fff"}"##)).is_err());
        assert!(parse(&theme(
            r##"{"--ground":"url(https://evil.example/x)","--text":"#fff"}"##
        ))
        .is_err());
        assert!(parse(&theme(r##"{"--ground":"#101010; display:none","--text":"#fff"}"##)).is_err());
        assert!(parse(&theme(
            r##"{"background":"#101010","--ground":"#101010","--text":"#fff"}"##
        ))
        .is_err());
    }

    #[test]
    fn scheme_is_dark_or_light() {
        let with = |s: &str| {
            format!(
                r##"{{"id":"my-theme","name":"T","type":"theme","scheme":"{s}","colors":{{"--ground":"#fff","--text":"#000"}}}}"##
            )
        };
        assert!(parse(&with("light")).is_ok());
        assert!(parse(&with("dark")).is_ok());
        assert!(parse(&with("sepia")).is_err());
    }

    #[test]
    fn news_feeds_must_be_plain_public_https() {
        let news = |url: &str| {
            format!(r#"{{"id":"blog","name":"B","type":"news","feeds":[{{"id":"main","name":"F","url":"{url}"}}]}}"#)
        };
        assert!(parse(&news("https://example.com/feed.xml")).is_ok());
        assert!(parse(&news("http://example.com/feed.xml")).is_err());
        assert!(parse(&news("https://127.0.0.1/feed.xml")).is_err());
        assert!(parse(&news("https://localhost/feed.xml")).is_err());
        assert!(parse(&news("https://user:pw@example.com/feed.xml")).is_err());
        assert!(parse(&news("https://example.com:8443/feed.xml")).is_err());
        assert!(parse(&news("https://intranet/feed.xml")).is_err());
    }

    #[test]
    fn bad_ids_and_unknown_things_are_refused() {
        assert!(parse(r##"{"id":"../x","name":"T","type":"theme","colors":{"--ground":"#000"}}"##).is_err());
        assert!(
            parse(r##"{"id":"ok-id","name":"T","type":"theme","colors":{"--ground":"#000"},"script":"x"}"##).is_err()
        );
        let newer = parse(r##"{"id":"ok-id","name":"T","type":"musicpack"}"##).unwrap_err();
        assert!(newer.contains("newer"));
    }
}
