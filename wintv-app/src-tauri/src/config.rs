use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use winreg::enums::*;
use winreg::RegKey;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamingApp {
    pub id: String,
    pub name: String,
    pub url: String,
    pub category: String,
    pub accent: String,
    pub subtitle: String,
    pub use_tv_ua: bool,
    pub local_exe: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomApp {
    pub id: String,
    pub name: String,
    pub path: String,
    pub args: Option<String>,
    pub category: String,
    pub accent: Option<String>,
}

fn default_audio_mode() -> String {
    "wasapi_digital".to_string()
}

fn default_audio_level() -> u8 {
    15
}

fn default_gpu_mode() -> String {
    "host".to_string()
}

fn default_ram_mb() -> u32 {
    4096
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WinTvConfig {
    pub remote_port: u16,
    pub fullscreen_on_start: bool,
    pub air_mouse_speed: f32,
    pub android_sdk_override: Option<String>,
    pub avd_name: String,
    #[serde(default = "default_audio_mode")]
    pub android_audio_mode: String,
    #[serde(default = "default_audio_level")]
    pub android_audio_level: u8,
    #[serde(default)]
    pub streaming_drm_external: bool,
    #[serde(default = "default_gpu_mode")]
    pub android_gpu_mode: String,
    #[serde(default = "default_ram_mb")]
    pub android_ram_mb: u32,
    pub streaming_apps: Vec<StreamingApp>,
    pub custom_apps: Vec<CustomApp>,
    pub favorites: Vec<String>,
}

impl Default for WinTvConfig {
    fn default() -> Self {
        Self {
            remote_port: 8765,
            fullscreen_on_start: true,
            air_mouse_speed: 14.0,
            android_sdk_override: None,
            avd_name: "WinTV_AndroidTV".to_string(),
            android_audio_mode: default_audio_mode(),
            android_audio_level: default_audio_level(),
            streaming_drm_external: false,
            android_gpu_mode: default_gpu_mode(),
            android_ram_mb: default_ram_mb(),
            streaming_apps: default_streaming_apps(),
            custom_apps: Vec::new(),
            favorites: vec![
                "yt-tv".to_string(),
                "stremio".to_string(),
                "netflix".to_string(),
                "play-store".to_string(),
            ],
        }
    }
}

pub fn default_streaming_apps() -> Vec<StreamingApp> {
    let local_appdata = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let stremio_candidates = [
        format!("{}\\Programs\\LNV\\Stremio-4\\stremio.exe", local_appdata),
        format!("{}\\Stremio\\stremio.exe", local_appdata),
    ];
    let local_stremio = stremio_candidates
        .iter()
        .find(|p| PathBuf::from(p).exists())
        .cloned();

    vec![
        StreamingApp {
            id: "yt-tv".into(),
            name: "YouTube TV".into(),
            url: "https://www.youtube.com/tv".into(),
            category: "Streaming".into(),
            accent: "#ef4444".into(),
            subtitle: "Interfaz Leanback oficial para TV y mando".into(),
            use_tv_ua: true,
            local_exe: None,
        },
        StreamingApp {
            id: "stremio".into(),
            name: "Stremio".into(),
            url: "https://web.stremio.com".into(),
            category: "Streaming".into(),
            accent: "#8b5cf6".into(),
            subtitle: "Centro de streaming y addons".into(),
            use_tv_ua: false,
            local_exe: local_stremio,
        },
        StreamingApp {
            id: "netflix".into(),
            name: "Netflix".into(),
            url: "https://www.netflix.com".into(),
            category: "Streaming".into(),
            accent: "#e50914".into(),
            subtitle: "Series y películas con DRM HD/4K".into(),
            use_tv_ua: false,
            local_exe: None,
        },
        StreamingApp {
            id: "prime-video".into(),
            name: "Prime Video".into(),
            url: "https://www.primevideo.com".into(),
            category: "Streaming".into(),
            accent: "#00a8e1".into(),
            subtitle: "Amazon Prime Video".into(),
            use_tv_ua: false,
            local_exe: None,
        },
        StreamingApp {
            id: "disney-plus".into(),
            name: "Disney+".into(),
            url: "https://www.disneyplus.com".into(),
            category: "Streaming".into(),
            accent: "#1d4ed8".into(),
            subtitle: "Disney, Pixar, Marvel y Star Wars".into(),
            use_tv_ua: false,
            local_exe: None,
        },
        StreamingApp {
            id: "twitch".into(),
            name: "Twitch".into(),
            url: "https://www.twitch.tv".into(),
            category: "Streaming".into(),
            accent: "#9146ff".into(),
            subtitle: "Directos y gaming en vivo".into(),
            use_tv_ua: false,
            local_exe: None,
        },
        StreamingApp {
            id: "spotify".into(),
            name: "Spotify".into(),
            url: "https://open.spotify.com".into(),
            category: "Música".into(),
            accent: "#1db954".into(),
            subtitle: "Música y podcasts en pantalla grande".into(),
            use_tv_ua: false,
            local_exe: None,
        },
        StreamingApp {
            id: "plex".into(),
            name: "Plex TV".into(),
            url: "https://app.plex.tv/desktop".into(),
            category: "Media".into(),
            accent: "#e5a00d".into(),
            subtitle: "Tu servidor multimedia y canales gratis".into(),
            use_tv_ua: false,
            local_exe: None,
        },
    ]
}

pub fn config_path() -> PathBuf {
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("WinTV").join("config.json")
}

pub fn load_config() -> WinTvConfig {
    let path = config_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(mut cfg) = serde_json::from_str::<WinTvConfig>(&raw) {
            if cfg.streaming_apps.is_empty() {
                cfg.streaming_apps = default_streaming_apps();
            }
            let mut dirty = false;
            if cfg.android_audio_mode == "clean_48k" || cfg.android_audio_mode.is_empty() {
                cfg.android_audio_mode = default_audio_mode();
                dirty = true;
            }
            if cfg.android_audio_level < 15 {
                cfg.android_audio_level = default_audio_level();
                dirty = true;
            }
            if dirty {
                let _ = save_config(&cfg);
            }
            return cfg;
        }
    }
    let cfg = WinTvConfig::default();
    let _ = save_config(&cfg);
    cfg
}

pub fn save_config(cfg: &WinTvConfig) -> Result<(), String> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(&path, json).map_err(|e| e.to_string())
}

const RUN_REG_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE_NAME: &str = "WinTV";

pub fn is_autostart_enabled() -> bool {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    if let Ok(key) = hkcu.open_subkey(RUN_REG_PATH) {
        return key.get_value::<String, _>(RUN_VALUE_NAME).is_ok();
    }
    false
}

pub fn set_autostart_enabled(enabled: bool) -> Result<bool, String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let (key, _) = hkcu
        .create_subkey(RUN_REG_PATH)
        .map_err(|e| format!("No se pudo acceder al registro de inicio: {}", e))?;
    if enabled {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let val = format!("\"{}\"", exe.to_string_lossy());
        key.set_value(RUN_VALUE_NAME, &val)
            .map_err(|e| format!("No se pudo activar inicio automático: {}", e))?;
        Ok(true)
    } else {
        let _ = key.delete_value(RUN_VALUE_NAME);
        Ok(false)
    }
}
