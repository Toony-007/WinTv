use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use winreg::enums::*;
use winreg::RegKey;

use crate::config::CustomApp;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PcGame {
    pub id: String,
    pub name: String,
    pub source: String, // "steam" | "epic" | "custom"
    pub launch_target: String,
    pub args: Option<String>,
    pub artwork: Option<String>,
    pub hero_artwork: Option<String>,
    pub accent: String,
}

fn find_steam_root() -> Option<PathBuf> {
    if let Ok(hkcu) = RegKey::predef(HKEY_CURRENT_USER).open_subkey("Software\\Valve\\Steam") {
        if let Ok(path) = hkcu.get_value::<String, _>("SteamPath") {
            let p = PathBuf::from(path.replace('/', "\\"));
            if p.exists() {
                return Some(p);
            }
        }
    }
    let candidates = [
        r"C:\Program Files (x86)\Steam",
        r"C:\Program Files\Steam",
    ];
    for c in candidates {
        let p = PathBuf::from(c);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

fn extract_vdf_paths(content: &str) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("\"path\"") {
            let parts: Vec<&str> = trimmed.split('"').collect();
            if parts.len() >= 4 {
                let raw = parts[3].replace("\\\\", "\\");
                let p = PathBuf::from(raw);
                if p.exists() {
                    paths.push(p);
                }
            }
        }
    }
    paths
}

fn parse_acf_field(content: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\"", key);
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with(&needle) {
            let parts: Vec<&str> = trimmed.split('"').collect();
            if parts.len() >= 4 {
                return Some(parts[3].to_string());
            }
        }
    }
    None
}

pub fn scan_steam_games() -> Vec<PcGame> {
    let mut games = Vec::new();
    let Some(steam_root) = find_steam_root() else {
        return games;
    };

    let mut lib_roots = vec![steam_root.clone()];
    let vdf_path = steam_root.join("steamapps").join("libraryfolders.vdf");
    if let Ok(vdf) = fs::read_to_string(&vdf_path) {
        for p in extract_vdf_paths(&vdf) {
            if !lib_roots.contains(&p) {
                lib_roots.push(p);
            }
        }
    }

    let mut seen_ids = HashSet::new();
    for lib in lib_roots {
        let steamapps = lib.join("steamapps");
        let Ok(entries) = fs::read_dir(&steamapps) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Some(fname) = path.file_name().and_then(|s| s.to_str()) else {
                continue;
            };
            if !fname.starts_with("appmanifest_") || !fname.ends_with(".acf") {
                continue;
            }
            let Ok(acf) = fs::read_to_string(&path) else {
                continue;
            };
            let Some(appid) = parse_acf_field(&acf, "appid") else {
                continue;
            };
            // Skip Steamworks Common Redistributables
            if appid == "228980" || !seen_ids.insert(appid.clone()) {
                continue;
            }
            let name = parse_acf_field(&acf, "name").unwrap_or_else(|| format!("Steam App {}", appid));
            let local_header = steam_root
                .join("appcache")
                .join("librarycache")
                .join(format!("{}_header.jpg", appid));
            let artwork = if local_header.exists() {
                Some(format!(
                    "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/{}/header.jpg",
                    appid
                ))
            } else {
                Some(format!(
                    "https://cdn.cloudflare.steamstatic.com/steam/apps/{}/header.jpg",
                    appid
                ))
            };

            let hero_artwork = Some(format!(
                "https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/{}/library_hero.jpg",
                appid
            ));

            games.push(PcGame {
                id: format!("steam-{}", appid),
                name,
                source: "steam".into(),
                launch_target: format!("steam://rungameid/{}", appid),
                args: None,
                artwork,
                hero_artwork,
                accent: "#1b2838".into(),
            });
        }
    }
    games
}

#[derive(Deserialize)]
struct EpicManifest {
    #[serde(rename = "DisplayName")]
    display_name: Option<String>,
    #[serde(rename = "CatalogNamespace")]
    namespace: Option<String>,
    #[serde(rename = "CatalogItemId")]
    item_id: Option<String>,
    #[serde(rename = "AppName")]
    app_name: Option<String>,
}

pub fn scan_epic_games() -> Vec<PcGame> {
    let mut games = Vec::new();
    let manifests_dir = Path::new(r"C:\ProgramData\Epic\EpicGamesLauncher\Data\Manifests");
    let Ok(entries) = fs::read_dir(manifests_dir) else {
        return games;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().and_then(|s| s.to_str()) != Some("item") {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&p) else {
            continue;
        };
        let Ok(m) = serde_json::from_str::<EpicManifest>(&raw) else {
            continue;
        };
        if let (Some(name), Some(ns), Some(item), Some(app)) =
            (m.display_name, m.namespace, m.item_id, m.app_name)
        {
            let uri = format!(
                "com.epicgames.launcher://apps/{}%3A{}%3A{}?action=launch&silent=true",
                ns, item, app
            );
            games.push(PcGame {
                id: format!("epic-{}", app),
                name,
                source: "epic".into(),
                launch_target: uri,
                args: None,
                artwork: None,
                hero_artwork: None,
                accent: "#334155".into(),
            });
        }
    }
    games
}

pub fn collect_all_games(custom_apps: &[CustomApp]) -> Vec<PcGame> {
    let mut list = scan_steam_games();
    list.extend(scan_epic_games());
    for c in custom_apps {
        list.push(PcGame {
            id: c.id.clone(),
            name: c.name.clone(),
            source: "custom".into(),
            launch_target: c.path.clone(),
            args: c.args.clone(),
            artwork: None,
            hero_artwork: None,
            accent: c.accent.clone().unwrap_or_else(|| "#0284c7".into()),
        });
    }
    list.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    list
}

pub fn launch_target(target: &str, args: Option<&str>) -> Result<(), String> {
    if target.contains("://") {
        Command::new("cmd")
            .args(["/C", "start", "", target])
            .spawn()
            .map_err(|e| format!("Failed to open URI {}: {}", target, e))?;
        return Ok(());
    }

    let path = Path::new(target);
    let mut cmd = Command::new(path);
    if let Some(parent) = path.parent() {
        if parent.exists() {
            cmd.current_dir(parent);
        }
    }
    if let Some(extra) = args {
        let split: Vec<&str> = extra.split_whitespace().collect();
        if !split.is_empty() {
            cmd.args(split);
        }
    }
    cmd.spawn()
        .map_err(|e| format!("Failed to launch {}: {}", target, e))?;
    Ok(())
}
