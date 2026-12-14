//! Servidor HTTP + WebSocket LAN para control remoto desde `WinTV-Remote.apk` o cualquier navegador.
//!
//! Expone tres endpoints en el puerto configurado (`0.0.0.0:8765`):
//! - `GET /`: Interfaz web integrada (`WEB_REMOTE_HTML`) utilizable sin instalar APK.
//! - `GET /api/info`: Metadatos de estado del PC, mando y Android TV.
//! - `GET /api/catalog`: Catálogo unificado de streaming, juegos PC y apps Android TV.
//! - `GET /ws`: Canal WebSocket bidireccional de baja latencia para cruceta, teclado, ratón y ventanas.

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::{Html, IntoResponse},
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::{
    atomic::{AtomicU32, Ordering},
    Arc, Mutex,
};
use tauri::{AppHandle, Emitter, Manager};
use tower_http::cors::CorsLayer;

use crate::android_tv::{self, AndroidApp};
use crate::config::{StreamingApp, WinTvConfig};
use crate::games::{self, PcGame};
use crate::input_win::{self, InputState};

/// Estado compartido pasado a cada handler HTTP/WebSocket de Axum.
#[derive(Clone)]
pub struct AppState {
    pub app: AppHandle,
    pub config: Arc<Mutex<WinTvConfig>>,
    pub input: InputState,
    pub remote_clients: Arc<AtomicU32>,
    pub lan_ip: String,
}

/// Respuesta JSON de `GET /api/info` consumida al conectar por la app móvil.
#[derive(Serialize)]
struct InfoResponse {
    name: String,
    version: String,
    host: String,
    ip: String,
    port: u16,
    android_running: bool,
    android_fullscreen: bool,
    active_target: String,
    gamepad_count: u32,
    gamepad_name: Option<String>,
    gamepad_kind: String,
    air_mouse: bool,
    clients_connected: u32,
}

#[derive(Serialize)]
struct CatalogResponse {
    streaming: Vec<StreamingApp>,
    games: Vec<PcGame>,
    android: Vec<AndroidApp>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum RemoteCmd {
    Dpad {
        action: String,
        #[serde(default)]
        target: Option<String>,
    },
    Text {
        value: String,
        #[serde(default)]
        target: Option<String>,
    },
    MouseMove {
        dx: f32,
        dy: f32,
    },
    MouseClick {
        button: String,
    },
    Scroll {
        dy: f32,
    },
    Media {
        action: String,
        #[serde(default)]
        target: Option<String>,
    },
    Launch {
        kind: String,
        id: String,
    },
    Window {
        action: String,
        #[serde(default)]
        target: Option<String>,
    },
    BoostAndroidAudio,
    ToggleAirMouse,
    Power {
        action: String,
    },
    Ping,
}

/// Enumera IPs IPv4 LAN válidas priorizando Wi-Fi/Ethernet físicos sobre adaptadores virtuales.
///
/// Descarta direcciones loopback, link-local (`169.254.*`) e interfaces virtuales típicas
/// de desarrollo (Docker, WSL, vEthernet, Hyper-V, VMware, VirtualBox, Tailscale) para
/// que el QR de conexión funcione directamente desde el teléfono doméstico.
pub fn detect_lan_ips() -> Vec<String> {
    let mut scored: Vec<(i32, String)> = Vec::new();
    if let Ok(ifaces) = local_ip_address::list_afinet_netifas() {
        for (name, ip) in ifaces {
            let std::net::IpAddr::V4(v4) = ip else {
                continue;
            };
            if v4.is_loopback() || v4.is_link_local() || v4.is_unspecified() {
                continue;
            }
            let lower = name.to_lowercase();
            let is_virtual = [
                "vethernet",
                "wsl",
                "docker",
                "hyper-v",
                "virtualbox",
                "vbox",
                "vmware",
                "tailscale",
                "zerotier",
                "wireguard",
                "radmin",
                "hamachi",
                "loopback",
            ]
            .iter()
            .any(|kw| lower.contains(kw));
            if is_virtual {
                continue;
            }
            let mut score = 0;
            if lower.contains("wi-fi") || lower.contains("wifi") || lower.contains("wlan") {
                score += 40;
            } else if lower.contains("ethernet") || lower.contains("realtek") || lower.contains("intel") {
                score += 30;
            }
            let octets = v4.octets();
            if octets[0] == 192 && octets[1] == 168 {
                score += 20;
            } else if octets[0] == 10 {
                score += 10;
            }
            scored.push((score, v4.to_string()));
        }
    }
    scored.sort_by(|a, b| b.0.cmp(&a.0));
    let mut out: Vec<String> = Vec::new();
    for (_, ip) in scored {
        if !out.contains(&ip) {
            out.push(ip);
        }
    }
    if out.is_empty() {
        if let Ok(ip) = local_ip_address::local_ip() {
            out.push(ip.to_string());
        } else {
            out.push("127.0.0.1".to_string());
        }
    }
    out
}

/// Inicia el servidor Axum en segundo plano escuchando sobre todas las interfaces (`0.0.0.0:PORT`).
pub fn spawn_remote_server(state: AppState) {
    let port = {
        let cfg = state.config.lock().unwrap();
        cfg.remote_port
    };

    tauri::async_runtime::spawn(async move {
        let router = Router::new()
            .route("/", get(serve_web_remote))
            .route("/api/info", get(get_info))
            .route("/api/catalog", get(get_catalog))
            .route("/ws", get(ws_handler))
            .layer(CorsLayer::permissive())
            .with_state(state);

        let addr = format!("0.0.0.0:{}", port);
        match tokio::net::TcpListener::bind(&addr).await {
            Ok(listener) => {
                let _ = axum::serve(listener, router).await;
            }
            Err(e) => {
                eprintln!("WinTV remote server failed to bind {}: {}", addr, e);
            }
        }
    });
}

async fn serve_web_remote() -> Html<&'static str> {
    Html(WEB_REMOTE_HTML)
}

async fn get_info(State(st): State<AppState>) -> Json<InfoResponse> {
    let (port, sdk_ov, avd_name) = {
        let cfg = st.config.lock().unwrap();
        (
            cfg.remote_port,
            cfg.android_sdk_override.clone(),
            cfg.avd_name.clone(),
        )
    };
    let android_st = android_tv::get_status(sdk_ov.as_deref(), &avd_name);
    let gp = st.input.info();
    let host = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "Windows-PC".into());
    let active_target = if android_tv::is_emulator_foreground() {
        "android"
    } else if input_win::is_wintv_focused(&st.app) {
        "wintv"
    } else {
        "other"
    };

    Json(InfoResponse {
        name: "WinTV".into(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        host,
        ip: st.lan_ip.clone(),
        port,
        android_running: android_st.running,
        android_fullscreen: android_st.fullscreen,
        active_target: active_target.into(),
        gamepad_count: gp.count,
        gamepad_name: gp.name,
        gamepad_kind: gp.kind,
        air_mouse: st.input.air_mouse.load(Ordering::Relaxed),
        clients_connected: st.remote_clients.load(Ordering::Relaxed),
    })
}

async fn get_catalog(State(st): State<AppState>) -> Json<CatalogResponse> {
    let (streaming, custom, sdk_ov) = {
        let cfg = st.config.lock().unwrap();
        (
            cfg.streaming_apps.clone(),
            cfg.custom_apps.clone(),
            cfg.android_sdk_override.clone(),
        )
    };
    let games_list = games::collect_all_games(&custom);
    let android_list = android_tv::list_apps(sdk_ov.as_deref()).unwrap_or_default();
    Json(CatalogResponse {
        streaming,
        games: games_list,
        android: android_list,
    })
}

async fn ws_handler(ws: WebSocketUpgrade, State(st): State<AppState>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, st))
}

async fn handle_socket(mut socket: WebSocket, st: AppState) {
    let c = st.remote_clients.fetch_add(1, Ordering::Relaxed) + 1;
    let _ = st.app.emit("remote-clients", c);

    while let Some(Ok(msg)) = socket.recv().await {
        if let Message::Text(txt) = msg {
            if let Ok(cmd) = serde_json::from_str::<RemoteCmd>(&txt) {
                let is_ping = matches!(cmd, RemoteCmd::Ping);
                dispatch_cmd(&st, cmd);
                if is_ping {
                    let _ = socket.send(Message::Text("{\"type\":\"pong\"}".into())).await;
                }
            }
        }
    }

    let c = st.remote_clients.fetch_sub(1, Ordering::Relaxed).saturating_sub(1);
    let _ = st.app.emit("remote-clients", c);
}

/// Evalúa si un comando remoto debe dirigirse a Android TV según target explícito o foco actual.
fn route_is_android(_st: &AppState, target: Option<&str>) -> bool {
    match target {
        Some("android") => true,
        Some("wintv") => false,
        _ => android_tv::is_emulator_foreground(),
    }
}

/// Despacha un comando WebSocket hacia Android TV, el WebView principal de WinTV o Windows.
fn dispatch_cmd(st: &AppState, cmd: RemoteCmd) {
    let sdk_ov = {
        let cfg = st.config.lock().unwrap();
        cfg.android_sdk_override.clone()
    };

    match cmd {
        RemoteCmd::Ping => {}
        RemoteCmd::Dpad { action, target } => {
            if action == "home" {
                input_win::bring_wintv_to_front(&st.app);
                let _ = st.app.emit("remote-nav", "home");
                return;
            }
            if action == "android_home" {
                let sdk = sdk_ov.clone();
                std::thread::spawn(move || {
                    let _ = android_tv::open_android_home(sdk.as_deref());
                });
                return;
            }
            if action == "android_settings" {
                let sdk = sdk_ov.clone();
                std::thread::spawn(move || {
                    let _ = android_tv::open_android_settings(sdk.as_deref());
                });
                return;
            }
            if route_is_android(st, target.as_deref()) {
                let sdk = sdk_ov.clone();
                std::thread::spawn(move || {
                    android_tv::send_key(sdk.as_deref(), &action);
                });
            } else if target.as_deref() == Some("wintv") {
                if input_win::is_tv_child_foreground(&st.app).is_some()
                    && !matches!(action.as_str(), "tab_left" | "tab_right")
                {
                    input_win::send_key_action(&action);
                } else {
                    if !input_win::is_wintv_focused(&st.app) {
                        input_win::bring_wintv_to_front(&st.app);
                    }
                    if let Some(w) = st.app.get_webview_window("main") {
                        let _ = w.emit("remote-nav", action);
                    } else {
                        let _ = st.app.emit("remote-nav", action);
                    }
                }
            } else if input_win::is_wintv_focused(&st.app) {
                if let Some(w) = st.app.get_webview_window("main") {
                    let _ = w.emit("remote-nav", action);
                } else {
                    let _ = st.app.emit("remote-nav", action);
                }
            } else {
                input_win::send_key_action(&action);
            }
        }
        RemoteCmd::Text { value, target } => {
            if route_is_android(st, target.as_deref()) {
                let sdk = sdk_ov.clone();
                std::thread::spawn(move || {
                    android_tv::send_text(sdk.as_deref(), &value);
                });
            } else if (target.as_deref() == Some("wintv")
                && input_win::is_tv_child_foreground(&st.app).is_none())
                || input_win::is_wintv_focused(&st.app)
            {
                if let Some(w) = st.app.get_webview_window("main") {
                    let _ = w.emit("remote-text", value);
                } else {
                    let _ = st.app.emit("remote-text", value);
                }
            } else {
                input_win::send_unicode_text(&value);
            }
        }
        RemoteCmd::MouseMove { dx, dy } => {
            input_win::move_mouse_rel(dx.round() as i32, dy.round() as i32);
        }
        RemoteCmd::MouseClick { button } => {
            input_win::mouse_click(&button);
        }
        RemoteCmd::Scroll { dy } => {
            input_win::mouse_scroll((dy * 3.0).round() as i32);
        }
        RemoteCmd::Media { action, target } => {
            // Volume keys support independent Android TV vs Windows (PC) targeting
            if matches!(action.as_str(), "vol_up" | "vol_down" | "mute") {
                if target.as_deref() == Some("android") {
                    let sdk = sdk_ov.clone();
                    std::thread::spawn(move || {
                        android_tv::send_key(sdk.as_deref(), &action);
                    });
                } else {
                    input_win::send_key_action(&action);
                }
            } else if route_is_android(st, target.as_deref())
                || matches!(action.as_str(), "captions" | "rewind" | "fast_forward" | "search" | "recents")
            {
                let sdk = sdk_ov.clone();
                std::thread::spawn(move || {
                    android_tv::send_key(sdk.as_deref(), &action);
                });
            } else {
                input_win::send_key_action(&action);
            }
        }
        RemoteCmd::Window { action, target } => {
            let use_android = match target.as_deref() {
                Some("android") => true,
                Some("wintv") => false,
                _ => android_tv::is_emulator_foreground(),
            };
            match action.as_str() {
                "toggle_f11" => {
                    if use_android {
                        let _ = android_tv::toggle_emulator_fullscreen();
                    } else if let Some(tv_label) = input_win::is_tv_child_foreground(&st.app) {
                        let _ = input_win::toggle_window_fullscreen(&st.app, &tv_label);
                    } else {
                        let _ = input_win::toggle_window_fullscreen(&st.app, "main");
                    }
                }
                "minimize" => {
                    if use_android {
                        let _ = android_tv::minimize_emulator();
                    } else {
                        input_win::minimize_wintv(&st.app);
                    }
                }
                "next_monitor" => {
                    if use_android {
                        let _ = android_tv::move_emulator_to_next_monitor();
                    } else {
                        let _ = input_win::move_wintv_next_monitor(&st.app);
                    }
                }
                _ => {}
            }
        }
        RemoteCmd::BoostAndroidAudio => {
            let sdk = sdk_ov.clone();
            std::thread::spawn(move || {
                let _ = android_tv::set_android_volume_max(sdk.as_deref());
            });
        }
        RemoteCmd::ToggleAirMouse => {
            let next = !st.input.air_mouse.load(Ordering::Relaxed);
            st.input.air_mouse.store(next, Ordering::Relaxed);
            let _ = st.app.emit("air-mouse-status", next);
        }
        RemoteCmd::Launch { kind, id } => {
            let app = st.app.clone();
            let cfg_arc = st.config.clone();
            std::thread::spawn(move || {
                let _ = crate::launch_item_internal(&app, &cfg_arc, &kind, &id);
            });
        }
        RemoteCmd::Power { action } => match action.as_str() {
            "minimize" => input_win::minimize_wintv(&st.app),
            "focus" => input_win::bring_wintv_to_front(&st.app),
            "sleep" => {
                let _ = std::process::Command::new("rundll32.exe")
                    .args(["powrprof.dll,SetSuspendState", "0,1,0"])
                    .spawn();
            }
            "exit" => {
                st.app.exit(0);
            }
            _ => {}
        },
    }
}

const WEB_REMOTE_HTML: &str = r#"<!doctype html>
<html lang="es">
<head>
<meta charset="utf-8"/>
<meta name="viewport" content="width=device-width,initial-scale=1,maximum-scale=1,user-scalable=no"/>
<title>WinTV Remote</title>
<style>
  *{box-sizing:border-box;-webkit-tap-highlight-color:transparent}
  body{margin:0;font-family:system-ui,-apple-system,sans-serif;background:#080b12;color:#f8fafc;display:flex;flex-direction:column;height:100dvh;overflow:hidden}
  header{padding:12px 16px;background:#0f172a;border-bottom:1px solid #1e293b;display:flex;align-items:center;justify-content:space-between}
  .badge{font-size:12px;padding:4px 10px;border-radius:999px;background:#064e3b;color:#34d399}
  .badge.off{background:#450a0a;color:#fca5a5}
  main{flex:1;overflow:auto;padding:12px;display:flex;flex-direction:column;gap:10px}
  .tabs{display:grid;grid-template-columns:repeat(3,1fr);background:#0f172a;border-top:1px solid #1e293b}
  .tab{padding:12px;text-align:center;font-size:13px;color:#94a3b8;border:none;background:none}
  .tab.active{color:#38bdf8;font-weight:700;border-top:2px solid #38bdf8}
  .dpad{width:236px;height:236px;margin:4px auto;display:grid;grid-template-columns:repeat(3,1fr);grid-template-rows:repeat(3,1fr);gap:8px}
  .btn{background:#1e293b;color:#f8fafc;border:1px solid #334155;border-radius:14px;font-size:14px;font-weight:600;display:flex;align-items:center;justify-content:center;cursor:pointer;padding:12px 8px}
  .btn:active{background:#0284c7;transform:scale(.96)}
  .btn.emerald{background:#047857;border-color:#34d399}
  .btn.primary{background:#0284c7;border-color:#38bdf8}
  .ok{background:#0284c7;border-color:#38bdf8;border-radius:999px;font-size:17px}
  .seg{display:grid;grid-template-columns:1fr 1fr;gap:6px;background:#0f172a;padding:4px;border-radius:14px;border:1px solid #1e293b}
  .seg button{padding:9px;border:none;border-radius:10px;background:transparent;color:#94a3b8;font-weight:700;font-size:13px;cursor:pointer}
  .seg button.active-a{background:#059669;color:#fff}
  .seg button.active-w{background:#0284c7;color:#fff}
  .row{display:grid;grid-template-columns:repeat(3,1fr);gap:8px}
  .row4{display:grid;grid-template-columns:repeat(4,1fr);gap:8px}
  .lbl{font-size:11px;color:#94a3b8;text-transform:uppercase;letter-spacing:.05em;margin-bottom:4px;display:block}
  .pad{flex:1;min-height:220px;background:#0f172a;border:1px solid #334155;border-radius:18px;display:flex;align-items:center;justify-content:center;color:#64748b;touch-action:none}
  .textbar{display:flex;gap:8px}
  input{flex:1;padding:12px;border-radius:12px;border:1px solid #334155;background:#0f172a;color:#fff;font-size:15px}
  .list{display:flex;flex-direction:column;gap:8px}
  .item{padding:12px 14px;background:#0f172a;border:1px solid #1e293b;border-radius:12px;display:flex;justify-content:space-between;align-items:center}
  .hidden{display:none}
</style>
</head>
<body>
<header>
  <div><strong>WinTV</strong> <span style="color:#64748b;font-size:12px">Web Remote v2.2</span></div>
  <span id="status" class="badge off">Conectando...</span>
</header>
<main>
  <section id="view-dpad" style="display:flex;flex-direction:column;gap:10px;flex:1;justify-content:space-evenly">
    <div class="seg">
      <button id="seg-android" class="active-a" onclick="setCtrl('android')">Android TV</button>
      <button id="seg-wintv" onclick="setCtrl('wintv')">WinTV PC</button>
    </div>
    <div id="ctrl-android" style="display:flex;flex-direction:column;gap:10px;flex:1;justify-content:space-evenly">
      <div class="row">
        <button class="btn emerald" onclick="dpad('android_home','android')">🏠 Home TV</button>
        <button class="btn" onclick="dpad('recents','android')">⊞ Recientes</button>
        <button class="btn" onclick="dpad('android_settings','android')">⚙ Ajustes TV</button>
      </div>
      <div class="dpad">
        <div></div><button class="btn" onclick="dpad('up','android')">▲</button><div></div>
        <button class="btn" onclick="dpad('left','android')">◀</button><button class="btn ok" style="background:#059669;border-color:#34d399" onclick="dpad('ok','android')">OK</button><button class="btn" onclick="dpad('right','android')">▶</button>
        <div></div><button class="btn" onclick="dpad('down','android')">▼</button><div></div>
      </div>
      <div class="row4">
        <button class="btn" onclick="dpad('back','android')">↩ Atrás</button>
        <button class="btn" onclick="dpad('search','android')">🔍 Buscar</button>
        <button class="btn" onclick="dpad('menu','android')">☰ Menú</button>
        <button class="btn" onclick="media('captions','android')">CC</button>
      </div>
      <div>
        <span class="lbl">Audio Android TV</span>
        <div class="row4">
          <button class="btn" onclick="media('vol_down','android')">🔉 -</button>
          <button class="btn" onclick="media('mute','android')">🔇 Mute</button>
          <button class="btn" onclick="media('vol_up','android')">🔊 +</button>
          <button class="btn emerald" onclick="send({type:'boost_android_audio'})">100%</button>
        </div>
      </div>
      <div>
        <span class="lbl">Volumen Windows (PC)</span>
        <div class="row">
          <button class="btn" onclick="media('vol_down','wintv')">PC 🔉 -</button>
          <button class="btn" onclick="media('mute','wintv')">PC 🔇</button>
          <button class="btn" onclick="media('vol_up','wintv')">PC 🔊 +</button>
        </div>
      </div>
      <div class="row">
        <button class="btn" onclick="send({type:'window',action:'toggle_f11',target:'android'})">F11 TV</button>
        <button class="btn" onclick="send({type:'window',action:'next_monitor',target:'android'})">🖥 Pantalla</button>
        <button class="btn" onclick="launch('play_store','com.android.vending')">Play Store</button>
      </div>
    </div>
    <div id="ctrl-wintv" style="display:none;flex-direction:column;gap:10px;flex:1;justify-content:space-evenly">
      <div class="row">
        <button class="btn primary" onclick="dpad('home','wintv')">📺 WinTV</button>
        <button class="btn" onclick="dpad('tab_left','wintv')">◀ Pestaña</button>
        <button class="btn" onclick="dpad('tab_right','wintv')">Pestaña ▶</button>
      </div>
      <div class="dpad">
        <div></div><button class="btn" onclick="dpad('up','wintv')">▲</button><div></div>
        <button class="btn" onclick="dpad('left','wintv')">◀</button><button class="btn ok" onclick="dpad('ok','wintv')">OK</button><button class="btn" onclick="dpad('right','wintv')">▶</button>
        <div></div><button class="btn" onclick="dpad('down','wintv')">▼</button><div></div>
      </div>
      <div class="row">
        <button class="btn" onclick="dpad('back','wintv')">↩ Atrás</button>
        <button class="btn" onclick="dpad('menu','wintv')">⚙ Ajustes</button>
        <button class="btn" onclick="media('play_pause','wintv')">⏯ Play</button>
      </div>
      <div>
        <span class="lbl">Volumen Windows (PC)</span>
        <div class="row">
          <button class="btn" onclick="media('vol_down','wintv')">🔉 -</button>
          <button class="btn" onclick="media('mute','wintv')">🔇 Mute</button>
          <button class="btn" onclick="media('vol_up','wintv')">🔊 +</button>
        </div>
      </div>
      <div class="row">
        <button class="btn" onclick="send({type:'window',action:'toggle_f11',target:'wintv'})">F11 Ventana</button>
        <button class="btn" onclick="send({type:'window',action:'next_monitor',target:'wintv'})">🖥 Pantalla</button>
        <button class="btn" onclick="launch('android_tv','start')">Android TV</button>
      </div>
    </div>
  </section>
  <section id="view-pad" class="hidden" style="display:flex;flex-direction:column;gap:12px;height:100%">
    <div class="textbar">
      <input id="txt" placeholder="Escribir texto en PC / TV..."/>
      <button class="btn" style="padding:0 16px" onclick="sendText()">Enviar</button>
    </div>
    <div id="touchpad" class="pad">Desliza para mover ratón · Toca para clic</div>
    <div class="row">
      <button class="btn" onclick="clickBtn('left')">Clic Izq</button>
      <button class="btn" onclick="send({type:'toggle_air_mouse'})">Air-Mouse</button>
      <button class="btn" onclick="clickBtn('right')">Clic Der</button>
    </div>
  </section>
  <section id="view-apps" class="hidden">
    <div id="catalog" class="list">Cargando catálogo...</div>
  </section>
</main>
<nav class="tabs">
  <button class="tab active" onclick="showTab('dpad',this)">Control TV</button>
  <button class="tab" onclick="showTab('pad',this)">Touchpad</button>
  <button class="tab" onclick="showTab('apps',this)">Apps / Juegos</button>
</nav>
<script>
let ws;
function connect(){
  const proto=location.protocol==='https:'?'wss':'ws';
  ws=new WebSocket(`${proto}://${location.host}/ws`);
  const st=document.getElementById('status');
  ws.onopen=()=>{st.textContent='Conectado';st.className='badge'};
  ws.onclose=()=>{st.textContent='Reconectando...';st.className='badge off';setTimeout(connect,1500)};
}
function send(o){if(ws&&ws.readyState===1)ws.send(JSON.stringify(o));if(navigator.vibrate)navigator.vibrate(12)}
function dpad(a,t){send(t?{type:'dpad',action:a,target:t}:{type:'dpad',action:a})}
function media(a,t){send(t?{type:'media',action:a,target:t}:{type:'media',action:a})}
function setCtrl(m){
  document.getElementById('ctrl-android').style.display=(m==='android')?'flex':'none';
  document.getElementById('ctrl-wintv').style.display=(m==='wintv')?'flex':'none';
  document.getElementById('seg-android').className=(m==='android')?'active-a':'';
  document.getElementById('seg-wintv').className=(m==='wintv')?'active-w':'';
}
function clickBtn(b){send({type:'mouse_click',button:b})}
function launch(k,i){send({type:'launch',kind:k,id:i})}
function sendText(){const el=document.getElementById('txt');if(el.value){send({type:'text',value:el.value});el.value=''}}
function showTab(id,el){
  ['dpad','pad','apps'].forEach(v=>{document.getElementById('view-'+v).style.display=(v===id)?'flex':'none'});
  document.querySelectorAll('.tab').forEach(t=>t.classList.remove('active'));
  el.classList.add('active');
  if(id==='apps') loadCatalog();
}
document.getElementById('view-pad').style.display='none';
document.getElementById('view-apps').style.display='none';
async function loadCatalog(){
  const r=await fetch('/api/catalog'); const d=await r.json();
  const c=document.getElementById('catalog'); c.innerHTML='';
  const add=(title,kind,id,tag)=>{
    const div=document.createElement('div'); div.className='item';
    div.innerHTML=`<span>${title} <small style="color:#64748b">${tag}</small></span><button class="btn" style="padding:6px 12px;font-size:13px" onclick="launch('${kind}','${id}')">Abrir</button>`;
    c.appendChild(div);
  };
  d.streaming.forEach(s=>add(s.name,'streaming',s.id,'Streaming'));
  d.games.forEach(g=>add(g.name,'game',g.id,g.source.toUpperCase()));
  d.android.forEach(a=>add(a.name,'android',a.package,'Android'));
}
const pad=document.getElementById('touchpad');
let lx=null,ly=null,moved=false;
pad.addEventListener('touchstart',e=>{const t=e.touches[0];lx=t.clientX;ly=t.clientY;moved=false;});
pad.addEventListener('touchmove',e=>{
  e.preventDefault();const t=e.touches[0];
  if(lx!==null){const dx=(t.clientX-lx)*1.8,dy=(t.clientY-ly)*1.8;if(Math.abs(dx)>1||Math.abs(dy)>1){moved=true;send({type:'mouse_move',dx,dy});}}
  lx=t.clientX;ly=t.clientY;
},{passive:false});
pad.addEventListener('touchend',()=>{if(!moved)clickBtn('left');lx=null;ly=null;});
connect();
</script>
</body>
</html>"#;
