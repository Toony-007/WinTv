//! Núcleo de orquestación Tauri de **WinTV**.
//!
//! Coordina la instancia única en Windows, los comandos asíncronos expuestos al frontend
//! React (`invoke(...)`), el ciclo de vida del puente de audio WASAPI / pipe ADB al cerrar
//! y el arranque paralelo del bucle de mandos HID y el servidor remoto LAN.

mod android_tv;
mod config;
mod games;
mod input_win;
mod remote_server;
mod streaming;

use android_tv::{AndroidApp, AndroidStatus};
use config::{CustomApp, WinTvConfig};
use games::PcGame;
use input_win::InputState;
use remote_server::{detect_lan_ips, spawn_remote_server, AppState};
use serde::Serialize;
use std::sync::{atomic::AtomicU32, atomic::Ordering, Arc, Mutex};
use tauri::{AppHandle, Emitter, State};

#[derive(Serialize)]
struct RemotePairingInfo {
    ip: String,
    all_ips: Vec<String>,
    port: u16,
    url: String,
    clients_connected: u32,
}

#[derive(Serialize)]
struct DashboardData {
    version: String,
    config: WinTvConfig,
    games: Vec<PcGame>,
    android_status: AndroidStatus,
    android_apps: Vec<AndroidApp>,
    pairing: RemotePairingInfo,
    gamepad_count: u32,
    gamepad_name: Option<String>,
    gamepad_kind: String,
    air_mouse: bool,
    autostart: bool,
}

struct ManagedState {
    config: Arc<Mutex<WinTvConfig>>,
    input: InputState,
    remote_clients: Arc<AtomicU32>,
    lan_ip: String,
    all_ips: Vec<String>,
}

/// Enruta el lanzamiento de streaming, juegos PC, Android TV o Google Play Store desde UI o móvil.
pub fn launch_item_internal(
    app: &AppHandle,
    config_arc: &Arc<Mutex<WinTvConfig>>,
    kind: &str,
    id: &str,
) -> Result<String, String> {
    let cfg = config_arc.lock().unwrap().clone();
    match kind {
        "streaming" => {
            let item = cfg
                .streaming_apps
                .iter()
                .find(|s| s.id == id)
                .ok_or("Aplicación de streaming no encontrada")?;
            if let Some(ref exe) = item.local_exe {
                if std::path::Path::new(exe).exists() {
                    games::launch_target(exe, None)?;
                    input_win::minimize_wintv(app);
                    return Ok(format!("Abriendo {} (nativo)", item.name));
                }
            }
            if cfg.streaming_drm_external && !item.use_tv_ua {
                let msg = streaming::open_edge_app_fullscreen(&item.url)?;
                input_win::minimize_wintv(app);
                return Ok(format!("{} — {}", item.name, msg));
            }
            streaming::open_tv_webview(app, &item.id, &item.name, &item.url, item.use_tv_ua)?;
            Ok(format!("Abriendo {} en modo TV", item.name))
        }
        "game" => {
            let all = games::collect_all_games(&cfg.custom_apps);
            let game = all
                .iter()
                .find(|g| g.id == id)
                .ok_or("Juego no encontrado")?;
            games::launch_target(&game.launch_target, game.args.as_deref())?;
            input_win::minimize_wintv(app);
            Ok(format!("Iniciando {}", game.name))
        }
        "android" => android_tv::launch_app(
            cfg.android_sdk_override.as_deref(),
            &cfg.avd_name,
            &cfg.android_audio_mode,
            &cfg.android_gpu_mode,
            cfg.android_ram_mb,
            id,
        ),
        "play_store" => android_tv::launch_app(
            cfg.android_sdk_override.as_deref(),
            &cfg.avd_name,
            &cfg.android_audio_mode,
            &cfg.android_gpu_mode,
            cfg.android_ram_mb,
            "com.android.vending",
        ),
        "android_tv" => android_tv::start_emulator(
            cfg.android_sdk_override.as_deref(),
            &cfg.avd_name,
            &cfg.android_audio_mode,
            &cfg.android_gpu_mode,
            cfg.android_ram_mb,
        ),
        "android_stop" => android_tv::stop_emulator(cfg.android_sdk_override.as_deref()),
        "android_home" => android_tv::open_android_home(cfg.android_sdk_override.as_deref()),
        _ => Err(format!("Tipo de lanzamiento desconocido: {}", kind)),
    }
}

fn build_pairing_info(
    lan_ip: &str,
    all_ips: &[String],
    port: u16,
    clients_connected: u32,
) -> RemotePairingInfo {
    RemotePairingInfo {
        ip: lan_ip.to_string(),
        all_ips: all_ips.to_vec(),
        port,
        url: format!("http://{}:{}", lan_ip, port),
        clients_connected,
    }
}

/// Recopila el estado inicial del dashboard (tiendas PC, Android TV, QR LAN y mandos) sin bloquear el hilo UI.
#[tauri::command]
async fn get_dashboard_data(state: State<'_, ManagedState>) -> Result<DashboardData, String> {
    let cfg = state.config.lock().unwrap().clone();
    let lan_ip = state.lan_ip.clone();
    let all_ips = state.all_ips.clone();
    let clients = state.remote_clients.load(Ordering::Relaxed);
    let gp = state.input.info();
    let air_mouse = state.input.air_mouse.load(Ordering::Relaxed);

    tokio::task::spawn_blocking(move || {
        let games_list = games::collect_all_games(&cfg.custom_apps);
        let android_status =
            android_tv::get_status(cfg.android_sdk_override.as_deref(), &cfg.avd_name);
        let android_apps =
            android_tv::list_apps(cfg.android_sdk_override.as_deref()).unwrap_or_default();
        let pairing = build_pairing_info(&lan_ip, &all_ips, cfg.remote_port, clients);
        let autostart = config::is_autostart_enabled();

        DashboardData {
            version: env!("CARGO_PKG_VERSION").to_string(),
            config: cfg,
            games: games_list,
            android_status,
            android_apps,
            pairing,
            gamepad_count: gp.count,
            gamepad_name: gp.name,
            gamepad_kind: gp.kind,
            air_mouse,
            autostart,
        }
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn launch_item(
    app: AppHandle,
    state: State<'_, ManagedState>,
    kind: String,
    id: String,
) -> Result<String, String> {
    if kind == "streaming" {
        return launch_item_internal(&app, &state.config, &kind, &id);
    }

    let cfg_arc = state.config.clone();
    let app_clone = app.clone();
    tokio::task::spawn_blocking(move || launch_item_internal(&app_clone, &cfg_arc, &kind, &id))
        .await
        .map_err(|e| e.to_string())?
}

/// Alterna la presencia de una tarjeta en la lista persistente de Favoritos y devuelve la lista actualizada.
#[tauri::command]
fn toggle_favorite(state: State<ManagedState>, id: String) -> Result<Vec<String>, String> {
    let mut cfg = state.config.lock().unwrap();
    if let Some(pos) = cfg.favorites.iter().position(|f| f == &id) {
        cfg.favorites.remove(pos);
    } else {
        cfg.favorites.push(id);
    }
    config::save_config(&cfg)?;
    Ok(cfg.favorites.clone())
}

#[tauri::command]
fn add_custom_app(
    state: State<ManagedState>,
    name: String,
    path: String,
    args: Option<String>,
) -> Result<Vec<PcGame>, String> {
    let mut cfg = state.config.lock().unwrap();
    let id = format!(
        "custom-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0)
    );
    cfg.custom_apps.push(CustomApp {
        id,
        name,
        path,
        args,
        category: "custom".into(),
        accent: Some("#0ea5e9".into()),
    });
    config::save_config(&cfg)?;
    Ok(games::collect_all_games(&cfg.custom_apps))
}

#[tauri::command]
fn remove_custom_app(state: State<ManagedState>, id: String) -> Result<Vec<PcGame>, String> {
    let mut cfg = state.config.lock().unwrap();
    cfg.custom_apps.retain(|c| c.id != id);
    cfg.favorites.retain(|f| f != &id);
    config::save_config(&cfg)?;
    Ok(games::collect_all_games(&cfg.custom_apps))
}

#[tauri::command]
fn toggle_air_mouse(app: AppHandle, state: State<ManagedState>) -> bool {
    let next = !state.input.air_mouse.load(Ordering::Relaxed);
    state.input.air_mouse.store(next, Ordering::Relaxed);
    let _ = app.emit("air-mouse-status", next);
    next
}

#[tauri::command]
fn toggle_fullscreen(app: AppHandle) -> Result<bool, String> {
    input_win::toggle_window_fullscreen(&app, "main")
}

#[tauri::command]
fn move_wintv_next_monitor(app: AppHandle) -> Result<String, String> {
    input_win::move_wintv_next_monitor(&app)
}

/// Persiste preferencias del sistema (pantalla completa al iniciar, Air-Mouse, Edge DRM y autostart).
#[tauri::command]
fn update_system_settings(
    state: State<ManagedState>,
    fullscreen_on_start: bool,
    air_mouse_speed: f32,
    streaming_drm_external: bool,
    autostart: bool,
) -> Result<String, String> {
    let actual_autostart = config::set_autostart_enabled(autostart)?;
    let mut cfg = state.config.lock().unwrap();
    cfg.fullscreen_on_start = fullscreen_on_start;
    cfg.air_mouse_speed = air_mouse_speed.clamp(6.0, 32.0);
    cfg.streaming_drm_external = streaming_drm_external;
    config::save_config(&cfg)?;
    Ok(format!(
        "Ajustes guardados (Inicio auto: {}).",
        if actual_autostart { "Sí" } else { "No" }
    ))
}

#[tauri::command]
async fn android_get_status(state: State<'_, ManagedState>) -> Result<AndroidStatus, String> {
    let (sdk_ov, avd) = {
        let cfg = state.config.lock().unwrap();
        (cfg.android_sdk_override.clone(), cfg.avd_name.clone())
    };
    tokio::task::spawn_blocking(move || android_tv::get_status(sdk_ov.as_deref(), &avd))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn android_start(state: State<'_, ManagedState>) -> Result<String, String> {
    let cfg = state.config.lock().unwrap().clone();
    tokio::task::spawn_blocking(move || {
        android_tv::start_emulator(
            cfg.android_sdk_override.as_deref(),
            &cfg.avd_name,
            &cfg.android_audio_mode,
            &cfg.android_gpu_mode,
            cfg.android_ram_mb,
        )
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn android_stop(state: State<'_, ManagedState>) -> Result<String, String> {
    let sdk_ov = state.config.lock().unwrap().android_sdk_override.clone();
    tokio::task::spawn_blocking(move || android_tv::stop_emulator(sdk_ov.as_deref()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn android_toggle_fullscreen() -> Result<bool, String> {
    android_tv::toggle_emulator_fullscreen()
}

#[tauri::command]
fn android_minimize() -> Result<String, String> {
    android_tv::minimize_emulator()
}

#[tauri::command]
fn android_move_next_monitor() -> Result<String, String> {
    android_tv::move_emulator_to_next_monitor()
}

#[tauri::command]
async fn android_home(state: State<'_, ManagedState>) -> Result<String, String> {
    let sdk_ov = state.config.lock().unwrap().android_sdk_override.clone();
    tokio::task::spawn_blocking(move || android_tv::open_android_home(sdk_ov.as_deref()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn android_settings(state: State<'_, ManagedState>) -> Result<String, String> {
    let sdk_ov = state.config.lock().unwrap().android_sdk_override.clone();
    tokio::task::spawn_blocking(move || android_tv::open_android_settings(sdk_ov.as_deref()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn android_boost_audio(state: State<'_, ManagedState>) -> Result<String, String> {
    let sdk_ov = state.config.lock().unwrap().android_sdk_override.clone();
    tokio::task::spawn_blocking(move || android_tv::set_android_volume_max(sdk_ov.as_deref()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn set_android_audio_settings(
    state: State<'_, ManagedState>,
    audio_mode: String,
    audio_level: Option<u8>,
) -> Result<String, String> {
    let (sdk_ov, avd_name, mode) = {
        let mut cfg = state.config.lock().unwrap();
        cfg.android_audio_mode = match audio_mode.as_str() {
            "wasapi_digital" | "dsound" | "hda_legacy" | "winaudio" | "clean_48k" => audio_mode,
            _ => "wasapi_digital".to_string(),
        };
        cfg.android_audio_level = audio_level.unwrap_or(15).clamp(1, 15);
        config::save_config(&cfg)?;
        (
            cfg.android_sdk_override.clone(),
            cfg.avd_name.clone(),
            cfg.android_audio_mode.clone(),
        )
    };

    tokio::task::spawn_blocking(move || {
        let st = android_tv::get_status(sdk_ov.as_deref(), &avd_name);
        if st.adb_connected && mode == "wasapi_digital" && !st.audio_bridge_active && st.scrcpy_found {
            return Ok("Motor guardado (Audio Digital WASAPI). Reinicia Android TV para aplicarlo.".into());
        }
        if st.adb_connected {
            return Ok(format!(
                "Motor guardado ({}). Reinicia Android TV si deseas cambiar de driver.",
                mode
            ));
        }
        Ok(format!(
            "Motor guardado ({}). Se aplicará al iniciar Android TV.",
            mode
        ))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Configura backend GPU y memoria RAM asignada al emulador Android TV en futuras ejecuciones.
#[tauri::command]
fn set_android_hw_settings(
    state: State<ManagedState>,
    gpu_mode: String,
    ram_mb: u32,
) -> Result<String, String> {
    let mut cfg = state.config.lock().unwrap();
    cfg.android_gpu_mode = match gpu_mode.as_str() {
        "angle_d3d11" | "swiftshader_indirect" | "host" => gpu_mode,
        _ => "host".to_string(),
    };
    cfg.android_ram_mb = ram_mb.clamp(2048, 8192);
    config::save_config(&cfg)?;
    Ok(format!(
        "Hardware Android TV guardado (GPU: {}, RAM: {} MB). Aplica al reiniciar Android TV.",
        cfg.android_gpu_mode, cfg.android_ram_mb
    ))
}

#[tauri::command]
async fn android_install_scrcpy() -> Result<String, String> {
    tokio::task::spawn_blocking(android_tv::install_scrcpy_portable)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn android_restart_audio_bridge(state: State<'_, ManagedState>) -> Result<String, String> {
    let sdk_ov = state.config.lock().unwrap().android_sdk_override.clone();
    tokio::task::spawn_blocking(move || android_tv::start_scrcpy_audio(sdk_ov.as_deref()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn android_install_apk(
    state: State<'_, ManagedState>,
    apk_path: String,
) -> Result<String, String> {
    let sdk_ov = state.config.lock().unwrap().android_sdk_override.clone();
    tokio::task::spawn_blocking(move || android_tv::install_apk(sdk_ov.as_deref(), &apk_path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn android_portable_setup(state: State<ManagedState>) -> Result<String, String> {
    let cfg = state.config.lock().unwrap();
    android_tv::launch_portable_setup(&cfg.avd_name)
}

#[tauri::command]
fn power_action(app: AppHandle, action: String) {
    match action.as_str() {
        "minimize" => input_win::minimize_wintv(&app),
        "sleep" => {
            let _ = std::process::Command::new("rundll32.exe")
                .args(["powrprof.dll,SetSuspendState", "0,1,0"])
                .spawn();
        }
        "exit" => app.exit(0),
        _ => {}
    }
}

/// Punto de entrada compartido de Tauri: valida flags del instalador, instancia única, estado y limpieza al salir.
///
/// Soporta los flags CLI invocados desde la pantalla final del instalador NSIS:
/// - `--setup-android`: abre WinTV normalmente y lanza en 1.5 s el asistente de Android TV en 1 clic.
/// - `--setup-android-only`: lanza únicamente el asistente de Android TV sin abrir la ventana principal.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--setup-android-only") {
        let cfg = config::load_config();
        let _ = android_tv::launch_portable_setup(&cfg.avd_name);
        return;
    }
    let setup_android_on_start = args.iter().any(|a| a == "--setup-android");

    if !input_win::acquire_single_instance_or_focus_existing() {
        return;
    }

    let cfg = Arc::new(Mutex::new(config::load_config()));
    let avd_name_for_setup = cfg.lock().unwrap().avd_name.clone();
    let input = InputState::new();
    let remote_clients = Arc::new(AtomicU32::new(0));
    let all_ips = detect_lan_ips();
    let lan_ip = all_ips
        .first()
        .cloned()
        .unwrap_or_else(|| "127.0.0.1".to_string());

    let managed = ManagedState {
        config: cfg.clone(),
        input: input.clone(),
        remote_clients: remote_clients.clone(),
        lan_ip: lan_ip.clone(),
        all_ips,
    };

    tauri::Builder::default()
        .manage(managed)
        .setup(move |app| {
            let handle = app.handle().clone();
            let start_fs = cfg.lock().unwrap().fullscreen_on_start;
            if !start_fs {
                let _ = input_win::toggle_window_fullscreen(&handle, "main");
            }
            input_win::start_gamepad_loop(handle.clone(), input.clone(), cfg.clone());
            input_win::start_android_input_bridge(handle.clone(), cfg.clone());
            spawn_remote_server(AppState {
                app: handle.clone(),
                config: cfg.clone(),
                input: input.clone(),
                remote_clients: remote_clients.clone(),
                lan_ip: lan_ip.clone(),
            });
            if setup_android_on_start {
                let avd_name = avd_name_for_setup.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_millis(1500));
                    let _ = android_tv::launch_portable_setup(&avd_name);
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_dashboard_data,
            launch_item,
            toggle_favorite,
            add_custom_app,
            remove_custom_app,
            toggle_air_mouse,
            toggle_fullscreen,
            move_wintv_next_monitor,
            update_system_settings,
            android_get_status,
            android_start,
            android_stop,
            android_toggle_fullscreen,
            android_minimize,
            android_move_next_monitor,
            android_home,
            android_settings,
            android_boost_audio,
            set_android_audio_settings,
            set_android_hw_settings,
            android_install_scrcpy,
            android_restart_audio_bridge,
            android_install_apk,
            android_portable_setup,
            power_action,
        ])
        .build(tauri::generate_context!())
        .expect("error while building WinTV")
        .run(|_app, event| {
            if let tauri::RunEvent::Exit = event {
                android_tv::stop_scrcpy_audio();
                android_tv::stop_adb_pipe();
            }
        });
}
