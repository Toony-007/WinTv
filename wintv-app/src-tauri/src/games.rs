//! Descubrimiento y lanzamiento nativo de juegos instalados en Windows.
//!
//! Escanea automáticamente bibliotecas de **Steam**, **Epic Games**, **GOG Galaxy**,
//! **Ubisoft Connect**, **Xbox / PC Game Pass** y ejecutables personalizados mediante
//! lectura directa de manifiestos locales y claves del Registro de Windows (`HKLM` / `HKCU`).

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use winreg::enums::*;
use winreg::RegKey;

use crate::config::CustomApp;

/// Representación unificada de un juego o aplicación PC en la interfaz de WinTV.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PcGame {
    /// Identificador único con prefijo de tienda (ej. `"steam-1091500"`, `"gog-..."`).
    pub id: String,
    /// Título legible del juego o programa.
    pub name: String,
    /// Origen de descubrimiento: `"steam"`, `"epic"`, `"gog"`, `"xbox"`, `"ubisoft"` o `"custom"`.
    pub source: String,
    /// URI de protocolo (`steam://`, `uplay://`) o ruta absoluta a `.exe`.
    pub launch_target: String,
    /// Argumentos opcionales para ejecutables locales.
    pub args: Option<String>,
    /// URL de carátula horizontal de tarjeta si la tienda la provee.
    pub artwork: Option<String>,
    /// URL de arte panorámico para el hero banner superior.
    pub hero_artwork: Option<String>,
    /// Color de acento asociado a la tienda o juego.
    pub accent: String,
}

/// Localiza la carpeta raíz de instalación de Steam consultando `HKCU` y rutas estándar.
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

/// Extrae rutas de bibliotecas secundarias declaradas en `libraryfolders.vdf` de Steam.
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

/// Extrae el valor asociado a una clave dentro de un manifiesto ACF de Steam.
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

/// Escanea todas las bibliotecas de Steam filtrando redistribuibles y capas Proton/Runtime.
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
            // Omitimos Steamworks Common Redistributables (228980) y duplicados entre bibliotecas.
            if appid == "228980" || !seen_ids.insert(appid.clone()) {
                continue;
            }
            let name = parse_acf_field(&acf, "name").unwrap_or_else(|| format!("Steam App {}", appid));
            if name.starts_with("Proton ")
                || name.starts_with("Steam Linux Runtime")
                || name.starts_with("Steamworks Common")
            {
                continue;
            }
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

/// Estructura parcial de los archivos `.item` de Epic Games Launcher.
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

/// Escanea manifiestos `.item` instalados por Epic Games Launcher en `ProgramData`.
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

/// Escanea juegos instalados de GOG Galaxy leyendo `HKLM\SOFTWARE\[WOW6432Node\]GOG.com\Games`.
pub fn scan_gog_games() -> Vec<PcGame> {
    let mut games = Vec::new();
    let mut seen = HashSet::new();
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    for reg_path in [
        r"SOFTWARE\WOW6432Node\GOG.com\Games",
        r"SOFTWARE\GOG.com\Games",
    ] {
        let Ok(gog_key) = hklm.open_subkey(reg_path) else {
            continue;
        };
        for subkey in gog_key.enum_keys().filter_map(Result::ok) {
            if !seen.insert(subkey.clone()) {
                continue;
            }
            let Ok(gk) = gog_key.open_subkey(&subkey) else {
                continue;
            };
            let name = gk
                .get_value::<String, _>("gameName")
                .or_else(|_| gk.get_value::<String, _>("gamename"))
                .ok();
            let exe = gk.get_value::<String, _>("exe").ok();
            let args = gk.get_value::<String, _>("launchParam").ok();
            if let (Some(name), Some(exe_path)) = (name, exe) {
                if Path::new(&exe_path).exists() {
                    games.push(PcGame {
                        id: format!("gog-{}", subkey),
                        name,
                        source: "gog".into(),
                        launch_target: exe_path,
                        args: args.filter(|s| !s.trim().is_empty()),
                        artwork: None,
                        hero_artwork: None,
                        accent: "#7e22ce".into(),
                    });
                }
            }
        }
    }
    games
}

/// Escanea instalaciones de Ubisoft Connect y genera URIs `uplay://launch/<id>/0`.
pub fn scan_ubisoft_games() -> Vec<PcGame> {
    let mut games = Vec::new();
    let mut seen = HashSet::new();
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    for reg_path in [
        r"SOFTWARE\WOW6432Node\Ubisoft\Launcher\Installs",
        r"SOFTWARE\Ubisoft\Launcher\Installs",
    ] {
        let Ok(ubi_key) = hklm.open_subkey(reg_path) else {
            continue;
        };
        for subkey in ubi_key.enum_keys().filter_map(Result::ok) {
            if !seen.insert(subkey.clone()) {
                continue;
            }
            let Ok(uk) = ubi_key.open_subkey(&subkey) else {
                continue;
            };
            let Ok(install_dir) = uk.get_value::<String, _>("InstallDir") else {
                continue;
            };
            let folder_name = Path::new(install_dir.trim_end_matches(['\\', '/']))
                .file_name()
                .and_then(|s| s.to_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("Ubisoft {}", subkey));
            if Path::new(&install_dir).exists() {
                games.push(PcGame {
                    id: format!("ubisoft-{}", subkey),
                    name: folder_name,
                    source: "ubisoft".into(),
                    launch_target: format!("uplay://launch/{}/0", subkey),
                    args: None,
                    artwork: None,
                    hero_artwork: None,
                    accent: "#2563eb".into(),
                });
            }
        }
    }
    games
}

/// Extrae un atributo XML simple sin añadir dependencias externas de parseo XML.
fn extract_xml_attr(snippet: &str, attr: &str) -> Option<String> {
    let needle = format!("{}=\"", attr);
    let idx = snippet.find(&needle)?;
    let rest = &snippet[idx + needle.len()..];
    let end = rest.find('"')?;
    let val = rest[..end].trim();
    if val.is_empty() || val.starts_with("ms-resource:") {
        None
    } else {
        Some(val.to_string())
    }
}

/// Escanea carpetas estándar de Xbox / PC Game Pass buscando manifiestos `MicrosoftGame.config`.
pub fn scan_xbox_games() -> Vec<PcGame> {
    let mut games = Vec::new();
    for root in [r"C:\XboxGames", r"D:\XboxGames"] {
        let root_path = Path::new(root);
        let Ok(entries) = fs::read_dir(root_path) else {
            continue;
        };
        for entry in entries.flatten() {
            let dir = entry.path();
            if !dir.is_dir() {
                continue;
            }
            let folder_name = match dir.file_name().and_then(|s| s.to_str()) {
                Some(n) => n.to_string(),
                None => continue,
            };
            let content_dir = dir.join("Content");
            let cfg_path = content_dir.join("MicrosoftGame.config");
            let xml = fs::read_to_string(&cfg_path).ok();

            let display_name = xml
                .as_deref()
                .and_then(|x| extract_xml_attr(x, "DefaultDisplayName"))
                .unwrap_or_else(|| folder_name.clone());

            let exe_from_xml = xml.as_deref().and_then(|x| {
                let start = x.find("<Executable")?;
                extract_xml_attr(&x[start..], "Name")
            });

            let target_exe = exe_from_xml
                .map(|rel| content_dir.join(rel))
                .filter(|p| p.exists())
                .or_else(|| {
                    fs::read_dir(&content_dir).ok().and_then(|rd| {
                        rd.flatten()
                            .map(|e| e.path())
                            .find(|p| {
                                p.extension()
                                    .and_then(|s| s.to_str())
                                    .map(|s| s.eq_ignore_ascii_case("exe"))
                                    .unwrap_or(false)
                                    && !p
                                        .file_name()
                                        .and_then(|s| s.to_str())
                                        .map(|n| {
                                            let lower = n.to_lowercase();
                                            lower.contains("crash") || lower.contains("helper")
                                        })
                                        .unwrap_or(false)
                            })
                    })
                });

            if let Some(exe) = target_exe {
                let slug: String = folder_name
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric())
                    .collect();
                games.push(PcGame {
                    id: format!("xbox-{}", slug.to_lowercase()),
                    name: display_name,
                    source: "xbox".into(),
                    launch_target: exe.to_string_lossy().to_string(),
                    args: None,
                    artwork: None,
                    hero_artwork: None,
                    accent: "#16a34a".into(),
                });
            }
        }
    }
    games
}

/// Agrega todas las tiendas detectadas más las aplicaciones personalizadas, ordenadas alfabéticamente.
pub fn collect_all_games(custom_apps: &[CustomApp]) -> Vec<PcGame> {
    let mut seen_ids = HashSet::new();
    let mut list = Vec::new();
    let sources = [
        scan_steam_games(),
        scan_epic_games(),
        scan_gog_games(),
        scan_ubisoft_games(),
        scan_xbox_games(),
    ];
    for group in sources {
        for g in group {
            if seen_ids.insert(g.id.clone()) {
                list.push(g);
            }
        }
    }
    for c in custom_apps {
        if seen_ids.insert(c.id.clone()) {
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
    }
    list.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    list
}

/// Divide una cadena de argumentos respetando comillas dobles para rutas o perfiles con espacios.
fn split_command_args(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    for ch in input.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            c if c.is_whitespace() && !in_quotes => {
                if !current.is_empty() {
                    out.push(std::mem::take(&mut current));
                }
            }
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

/// Ejecuta un protocolo URI de tienda (`steam://`, `uplay://`) o un ejecutable `.exe` con su directorio padre.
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
    // Establecemos current_dir en la carpeta del juego porque muchos motores buscan DLLs relativas.
    if let Some(parent) = path.parent() {
        if parent.exists() {
            cmd.current_dir(parent);
        }
    }
    if let Some(extra) = args {
        let split = split_command_args(extra);
        if !split.is_empty() {
            cmd.args(split);
        }
    }
    cmd.spawn()
        .map_err(|e| format!("Failed to launch {}: {}", target, e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_acf_field() {
        let sample = "\"AppState\"\n{\n\t\"appid\"\t\t\"1091500\"\n\t\"name\"\t\t\"Example Game\"\n}";
        assert_eq!(parse_acf_field(sample, "appid"), Some("1091500".into()));
        assert_eq!(parse_acf_field(sample, "name"), Some("Example Game".into()));
        assert_eq!(parse_acf_field(sample, "missing"), None);
    }

    #[test]
    fn test_split_command_args_quotes() {
        let parsed = split_command_args("--profile \"My Profile\" -fullscreen");
        assert_eq!(parsed, vec!["--profile", "My Profile", "-fullscreen"]);
    }

    #[test]
    fn test_extract_vdf_paths_ignores_missing() {
        let vdf = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"Z:\\\\NonExistentSteamLibXYZ\"\n\t}\n}";
        assert!(extract_vdf_paths(vdf).is_empty());
    }
}
