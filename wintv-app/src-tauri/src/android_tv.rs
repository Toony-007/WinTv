//! Integración completa del motor **Google TV / Android TV** en Windows.
//!
//! Administra:
//! - Detección e instalación autocontenida del Android SDK, Eclipse Temurin JRE 17 portátil y `scrcpy`.
//! - Eliminación nativa Win32 de barras laterales grises del emulador Qt/QEMU y soporte multi-monitor (`F11`).
//! - Puente de **Audio Digital WASAPI** vía `scrcpy` sobre `-audio none` para eliminar la estática de Windows 11.
//! - Tubería (`pipe`) ADB persistente (`adb shell`) para navegar en `< 10 ms` con mandos y móvil.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::Write;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;
use windows::core::Interface;
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    ClientToScreen, EnumDisplayMonitors, GetMonitorInfoW, MonitorFromWindow, HDC, HMONITOR,
    MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::Media::Audio::{
    eConsole, eRender, IAudioSessionControl, IAudioSessionControl2, IAudioSessionManager2,
    IMMDeviceEnumerator, ISimpleAudioVolume, MMDeviceEnumerator,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GA_ROOT, GetAncestor, GetClientRect, GetForegroundWindow, GetWindowLongW,
    GetWindowRect, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible, SetForegroundWindow,
    SetWindowLongW, SetWindowPos, ShowWindow, GWL_EXSTYLE, GWL_STYLE, HWND_BOTTOM, HWND_TOP,
    SWP_FRAMECHANGED, SWP_HIDEWINDOW, SWP_NOACTIVATE, SWP_NOSIZE, SWP_SHOWWINDOW, SW_HIDE,
    SW_MINIMIZE, SW_RESTORE, WS_BORDER, WS_CAPTION, WS_DLGFRAME, WS_EX_CLIENTEDGE,
    WS_EX_DLGMODALFRAME, WS_EX_WINDOWEDGE, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_SYSMENU,
    WS_THICKFRAME,
};

const CREATE_NO_WINDOW: u32 = 0x08000000;

static ANDROID_FULLSCREEN: AtomicBool = AtomicBool::new(true);
static ADB_SHELL_PIPE: OnceLock<Mutex<Option<(PathBuf, Child, ChildStdin)>>> = OnceLock::new();
static SCRCPY_AUDIO_CHILD: OnceLock<Mutex<Option<Child>>> = OnceLock::new();

fn adb_pipe() -> &'static Mutex<Option<(PathBuf, Child, ChildStdin)>> {
    ADB_SHELL_PIPE.get_or_init(|| Mutex::new(None))
}

pub fn stop_adb_pipe() {
    if let Ok(mut guard) = adb_pipe().lock() {
        if let Some((_, mut child, stdin)) = guard.take() {
            drop(stdin);
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn scrcpy_child() -> &'static Mutex<Option<Child>> {
    SCRCPY_AUDIO_CHILD.get_or_init(|| Mutex::new(None))
}

/// Diagnóstico en vivo del ecosistema Android TV, AVD y puente de audio digital.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AndroidStatus {
    /// `true` si se detectó la carpeta raíz del Android SDK.
    pub sdk_found: bool,
    /// Ruta detectada en disco del Android SDK.
    pub sdk_path: Option<String>,
    /// `true` si existe `platform-tools\adb.exe`.
    pub adb_found: bool,
    /// `true` si existe `emulator\emulator.exe`.
    pub emulator_found: bool,
    /// Nombre del perfil AVD configurado (ej. `"WinTV_AndroidTV"`).
    pub avd_name: String,
    /// `true` si el perfil AVD existe en `%USERPROFILE%\.android\avd`.
    pub avd_exists: bool,
    /// `true` si el emulador está conectado por ADB o tiene ventana visible.
    pub running: bool,
    /// `true` si `adb devices` reporta `emulator-* device`.
    pub adb_connected: bool,
    /// Serial ADB del emulador conectado (ej. `"emulator-5554"`).
    pub device_serial: Option<String>,
    /// Indica si la ventana de Android TV está actualmente en pantalla completa.
    pub fullscreen: bool,
    /// `true` si `scrcpy.exe` está disponible para Audio Digital WASAPI.
    pub scrcpy_found: bool,
    /// `true` si el proceso hijo de audio `scrcpy` sigue activo sin haberse cerrado.
    pub audio_bridge_active: bool,
}

/// Aplicación Android TV instalada descubierta mediante `pm list packages -3`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AndroidApp {
    /// Nombre de paquete Android (ej. `"com.google.android.youtube.tv"`).
    pub package: String,
    /// Nombre amigable mostrado en WinTV y en el control móvil.
    pub name: String,
    /// `true` si corresponde a Google Play Store (`com.android.vending`).
    pub is_store: bool,
}

pub fn find_sdk_root(override_path: Option<&str>) -> Option<PathBuf> {
    if let Some(ov) = override_path {
        let p = PathBuf::from(ov);
        if p.exists() {
            return Some(p);
        }
    }
    for env_key in ["ANDROID_HOME", "ANDROID_SDK_ROOT"] {
        if let Ok(val) = std::env::var(env_key) {
            let p = PathBuf::from(val);
            if p.exists() {
                return Some(p);
            }
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let p = PathBuf::from(local).join("Android").join("Sdk");
        if p.exists() {
            return Some(p);
        }
    }
    None
}

fn adb_exe(sdk: &Path) -> PathBuf {
    sdk.join("platform-tools").join("adb.exe")
}

fn emulator_exe(sdk: &Path) -> PathBuf {
    sdk.join("emulator").join("emulator.exe")
}

/// Devuelve la ruta persistente donde se instala `scrcpy` (`%LOCALAPPDATA%\WinTV-Runtime\scrcpy`).
///
/// Se guarda fuera de `%LOCALAPPDATA%\WinTV` para que el desinstalador/actualizador NSIS
/// de WinTV no borre los binarios portátiles al actualizar de versión.
pub fn scrcpy_install_dir() -> PathBuf {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        return PathBuf::from(local).join("WinTV-Runtime").join("scrcpy");
    }
    PathBuf::from("scrcpy")
}

/// Busca `scrcpy.exe` junto al ejecutable, en `WinTV-Runtime`, en la ruta legacy o en `PATH`.
pub fn find_scrcpy_exe() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let bundled = dir.join("scrcpy").join("scrcpy.exe");
            if bundled.exists() {
                return Some(bundled);
            }
            let sibling = dir.join("scrcpy.exe");
            if sibling.exists() {
                return Some(sibling);
            }
        }
    }
    let runtime_bin = scrcpy_install_dir().join("scrcpy.exe");
    if runtime_bin.exists() {
        return Some(runtime_bin);
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let legacy_bin = PathBuf::from(local)
            .join("WinTV")
            .join("scrcpy")
            .join("scrcpy.exe");
        if legacy_bin.exists() {
            return Some(legacy_bin);
        }
    }
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let candidate = dir.join("scrcpy.exe");
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Comprueba si el proceso de puente de audio `scrcpy` sigue vivo limpiándolo si ya terminó.
pub fn is_audio_bridge_active() -> bool {
    let Ok(mut guard) = scrcpy_child().lock() else {
        return false;
    };
    if let Some(ref mut child) = *guard {
        match child.try_wait() {
            Ok(None) => return true,
            _ => {
                *guard = None;
                return false;
            }
        }
    }
    false
}

/// Termina el proceso hijo de audio `scrcpy` si estaba en ejecución.
pub fn stop_scrcpy_audio() {
    if let Ok(mut guard) = scrcpy_child().lock() {
        if let Some(mut child) = guard.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// Oculta cualquier ventana residual asociada a un PID concreto (respaldo para versiones antiguas de `scrcpy`).
fn hide_windows_for_pid(target_pid: u32) {
    let wins = enumerate_visible_windows();
    unsafe {
        for w in wins {
            if w.pid == target_pid {
                let _ = ShowWindow(w.hwnd, SW_HIDE);
                let _ = SetWindowPos(
                    w.hwnd,
                    HWND_BOTTOM,
                    -32000,
                    -32000,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOACTIVATE | SWP_HIDEWINDOW,
                );
            }
        }
    }
}

/// Inicia la captura digital de audio desde `AudioFlinger` hacia Windows WASAPI mediante `scrcpy`.
///
/// Ejecuta `scrcpy` en modo completamente invisible (`--no-window --no-video --no-control`)
/// para evitar ventanas auxiliares o iconos de SDK en la barra de tareas de Windows.
/// Lanza primero con `--audio-codec=raw` (PCM sin compresión ni latencia de códec) y,
/// si el dispositivo lo rechaza, reintenta automáticamente con Opus por defecto y oculta
/// cualquier ventana residual si se tratase de un binario heredado sin `--no-window`.
pub fn start_scrcpy_audio(override_path: Option<&str>) -> Result<String, String> {
    stop_scrcpy_audio();
    let scrcpy = find_scrcpy_exe().ok_or_else(|| {
        "scrcpy no está instalado. Instálalo en 1 clic desde la pestaña Android TV.".to_string()
    })?;
    let sdk = find_sdk_root(override_path).ok_or("Android SDK no encontrado.")?;
    let adb = adb_exe(&sdk);
    if !adb.exists() {
        return Err("adb.exe no encontrado en Android SDK.".into());
    }

    let spawn_with_args = |extra_args: &[&str]| -> Result<Child, String> {
        let mut cmd = Command::new(&scrcpy);
        if let Some(parent) = scrcpy.parent() {
            cmd.current_dir(parent);
            let srv = parent.join("scrcpy-server");
            if srv.exists() {
                cmd.env("SCRCPY_SERVER_PATH", srv);
            }
        }
        cmd.env("ADB", &adb)
            .args(extra_args)
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        cmd.spawn()
            .map_err(|e| format!("No se pudo iniciar puente WASAPI (scrcpy): {}", e))
    };

    let raw_args = [
        "--no-window",
        "--no-video",
        "--no-control",
        "--audio-source=output",
        "--audio-codec=raw",
        "--audio-buffer=120",
        "--require-audio",
    ];
    let mut child = spawn_with_args(&raw_args)?;
    std::thread::sleep(Duration::from_millis(1200));

    if matches!(child.try_wait(), Ok(Some(_))) {
        let _ = child.wait();
        let opus_args = [
            "--no-window",
            "--no-video",
            "--no-control",
            "--audio-source=output",
            "--audio-buffer=120",
            "--require-audio",
        ];
        child = spawn_with_args(&opus_args)?;
        std::thread::sleep(Duration::from_millis(800));
        if matches!(child.try_wait(), Ok(Some(_))) {
            let _ = child.wait();
            // Respaldo para versiones antiguas de scrcpy sin flag `--no-window`
            let legacy_args = [
                "--no-video",
                "--no-control",
                "--audio-source=output",
                "--audio-buffer=120",
                "--require-audio",
            ];
            child = spawn_with_args(&legacy_args)?;
            std::thread::sleep(Duration::from_millis(800));
            if matches!(child.try_wait(), Ok(Some(_))) {
                let _ = child.wait();
                return Err("El puente de audio scrcpy se cerró inesperadamente. Verifica que Android TV esté encendido.".into());
            }
            hide_windows_for_pid(child.id());
        }
    }

    hide_windows_for_pid(child.id());
    if let Ok(mut guard) = scrcpy_child().lock() {
        *guard = Some(child);
    }
    Ok("Audio Digital WASAPI (scrcpy) activo sin estática.".into())
}

/// Descarga e instala de forma silenciosa la última release x64 portátil de `scrcpy` desde GitHub.
pub fn install_scrcpy_portable() -> Result<String, String> {
    let dest = scrcpy_install_dir();
    let ps_cmd = format!(
        r#"$ErrorActionPreference='Stop'; $dir='{dest}'; New-Item -ItemType Directory -Force -Path $dir | Out-Null; $rel=Invoke-RestMethod -Uri 'https://api.github.com/repos/Genymobile/scrcpy/releases/latest' -Headers @{{'User-Agent'='WinTV'}}; $asset=$rel.assets | Where-Object {{ $_.name -match '^scrcpy-win64-.*\.zip$' }} | Select-Object -First 1; if(-not $asset){{ throw 'No win64 release found' }}; $zip=Join-Path $env:TEMP $asset.name; Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $zip; $tmp=Join-Path $env:TEMP 'wintv_scrcpy_tmp'; if(Test-Path $tmp){{ Remove-Item -Recurse -Force $tmp }}; Expand-Archive -Path $zip -DestinationPath $tmp -Force; $inner=Get-ChildItem -Path $tmp -Directory | Select-Object -First 1; Copy-Item -Path "$($inner.FullName)\*" -Destination $dir -Recurse -Force; Remove-Item -Recurse -Force $tmp, $zip"#,
        dest = dest.to_string_lossy().replace('\'', "''")
    );
    let out = Command::new("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps_cmd])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Error ejecutando instalador de scrcpy: {}", e))?;

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!("Fallo descargando scrcpy: {}", stderr.trim()));
    }
    if find_scrcpy_exe().is_none() {
        return Err("La descarga finalizó pero no se encontró scrcpy.exe.".into());
    }
    Ok("Puente de Audio Digital WASAPI (scrcpy) instalado correctamente.".into())
}

fn avd_exists_on_disk(avd_name: &str) -> bool {
    if let Some(home) = dirs::home_dir() {
        let ini = home.join(".android").join("avd").join(format!("{}.ini", avd_name));
        let dir = home.join(".android").join("avd").join(format!("{}.avd", avd_name));
        return ini.exists() || dir.exists();
    }
    false
}

/// Normaliza `config.ini` del perfil AVD antes de arrancar para evitar barras laterales y habilitar Play Store/GPU.
pub fn ensure_clean_avd_config(avd_name: &str, gpu_mode: &str, ram_mb: u32) {
    let Some(home) = dirs::home_dir() else {
        return;
    };
    let cfg_path = home
        .join(".android")
        .join("avd")
        .join(format!("{}.avd", avd_name))
        .join("config.ini");
    let Ok(raw) = std::fs::read_to_string(&cfg_path) else {
        return;
    };

    let cores = (std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(8)
        / 2)
    .clamp(4, 6)
    .to_string();
    let ram_str = ram_mb.clamp(2048, 8192).to_string();
    let gpu_clean = match gpu_mode {
        "angle_d3d11" | "swiftshader_indirect" | "host" => gpu_mode,
        _ => "host",
    };

    let mut overrides: HashMap<&str, &str> = HashMap::new();
    overrides.insert("showDeviceFrame", "no");
    overrides.insert("skin.dynamic", "no");
    overrides.insert("hw.initialOrientation", "landscape");
    overrides.insert("PlayStore.enabled", "yes");
    overrides.insert("hw.ramSize", &ram_str);
    overrides.insert("hw.cpu.ncore", &cores);
    overrides.insert("hw.gpu.enabled", "yes");
    overrides.insert("hw.gpu.mode", gpu_clean);
    overrides.insert("hw.keyboard", "yes");
    overrides.insert("hw.dPad", "yes");
    overrides.insert("hw.audioOutput", "yes");
    overrides.insert("hw.audioInput", "no");

    let mut out_lines: Vec<String> = Vec::new();
    let mut seen: HashMap<String, bool> = HashMap::new();

    for line in raw.lines() {
        if let Some((k, _)) = line.split_once('=') {
            let key = k.trim();
            if let Some(&val) = overrides.get(key) {
                out_lines.push(format!("{}={}", key, val));
                seen.insert(key.to_string(), true);
                continue;
            }
        }
        out_lines.push(line.to_string());
    }

    for (k, v) in overrides {
        if !seen.contains_key(k) {
            out_lines.push(format!("{}={}", k, v));
        }
    }

    let _ = std::fs::write(&cfg_path, out_lines.join("\n") + "\n");
}

fn run_adb(sdk: &Path, args: &[&str]) -> Result<String, String> {
    let adb = adb_exe(sdk);
    if !adb.exists() {
        return Err("adb.exe not found".into());
    }
    let out = Command::new(adb)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| e.to_string())?;
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    if out.status.success() {
        Ok(stdout)
    } else {
        Err(if stderr.is_empty() { stdout } else { stderr })
    }
}

fn send_adb_shell_fast(sdk: &Path, line: &str) -> bool {
    let mut guard = adb_pipe().lock().unwrap();
    if let Some((ref cached_sdk, ref mut child, ref mut stdin)) = *guard {
        if cached_sdk == sdk
            && matches!(child.try_wait(), Ok(None))
            && writeln!(stdin, "{}", line).is_ok()
            && stdin.flush().is_ok()
        {
            return true;
        }
    }
    if let Some((_, mut old_child, old_stdin)) = guard.take() {
        drop(old_stdin);
        let _ = old_child.kill();
        let _ = old_child.wait();
    }

    let adb = adb_exe(sdk);
    if !adb.exists() {
        return false;
    }
    if let Ok(mut child) = Command::new(adb)
        .arg("shell")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
    {
        if let Some(mut stdin) = child.stdin.take() {
            if writeln!(stdin, "{}", line).is_ok() && stdin.flush().is_ok() {
                *guard = Some((sdk.to_path_buf(), child, stdin));
                return true;
            }
        }
        let _ = child.kill();
        let _ = child.wait();
    }
    false
}

fn active_emulator_serial(sdk: &Path) -> Option<String> {
    let out = run_adb(sdk, &["devices"]).ok()?;
    for line in out.lines().skip(1) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 2 && parts[0].starts_with("emulator-") && parts[1] == "device" {
            return Some(parts[0].to_string());
        }
    }
    None
}

struct WinInfo {
    hwnd: HWND,
    pid: u32,
    title: String,
    width: i32,
}

fn enumerate_visible_windows() -> Vec<WinInfo> {
    struct Collect {
        list: Vec<WinInfo>,
    }
    unsafe extern "system" fn enum_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
        if IsWindowVisible(hwnd).as_bool() {
            let mut buf = [0u16; 256];
            let len = GetWindowTextW(hwnd, &mut buf);
            let title = if len > 0 {
                String::from_utf16_lossy(&buf[..len as usize])
            } else {
                String::new()
            };
            let mut pid: u32 = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            let mut rect = RECT::default();
            let _ = GetWindowRect(hwnd, &mut rect);
            let width = rect.right - rect.left;
            let st = &mut *(lparam.0 as *mut Collect);
            st.list.push(WinInfo {
                hwnd,
                pid,
                title,
                width,
            });
        }
        BOOL(1)
    }

    let mut state = Collect { list: Vec::new() };
    unsafe {
        let _ = EnumWindows(Some(enum_proc), LPARAM(&mut state as *mut _ as isize));
    }
    state.list
}

fn find_main_emulator_window(wins: &[WinInfo]) -> Option<(HWND, u32)> {
    for w in wins {
        if (w.title.contains("Android Emulator") || w.title.contains("WinTV_AndroidTV"))
            && w.width > 300
        {
            return Some((w.hwnd, w.pid));
        }
    }
    None
}

/// Oculta las barras de herramientas laterales Qt del emulador manteniendo intacta solo la pantalla principal.
fn hide_emulator_sidebars(wins: &[WinInfo], emu_pid: u32, main_hwnd: HWND) {
    unsafe {
        for w in wins {
            if w.pid == emu_pid && w.hwnd != main_hwnd {
                let _ = ShowWindow(w.hwnd, SW_HIDE);
                let _ = SetWindowPos(
                    w.hwnd,
                    HWND_BOTTOM,
                    -32000,
                    -32000,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOACTIVATE | SWP_HIDEWINDOW,
                );
            }
        }
    }
}

fn monitor_rect_for_hwnd(hwnd: HWND) -> MONITORINFO {
    let mut mi = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    unsafe {
        let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let _ = GetMonitorInfoW(hmon, &mut mi);
    }
    mi
}

fn all_monitors() -> Vec<(HMONITOR, MONITORINFO)> {
    struct MonList {
        items: Vec<(HMONITOR, MONITORINFO)>,
    }
    unsafe extern "system" fn mon_proc(
        hmon: HMONITOR,
        _hdc: HDC,
        _rc: *mut RECT,
        lparam: LPARAM,
    ) -> BOOL {
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(hmon, &mut mi).as_bool() {
            let list = &mut *(lparam.0 as *mut MonList);
            list.items.push((hmon, mi));
        }
        BOOL(1)
    }

    let mut data = MonList { items: Vec::new() };
    unsafe {
        let _ = EnumDisplayMonitors(
            HDC::default(),
            None,
            Some(mon_proc),
            LPARAM(&mut data as *mut _ as isize),
        );
    }
    data.items
}

/// Applies borderless fullscreen on whichever monitor the emulator window currently resides.
pub fn make_emulator_fullscreen() -> bool {
    let wins = enumerate_visible_windows();
    let Some((main_hwnd, emu_pid)) = find_main_emulator_window(&wins) else {
        return false;
    };

    hide_emulator_sidebars(&wins, emu_pid, main_hwnd);

    unsafe {
        let _ = ShowWindow(main_hwnd, SW_RESTORE);
        let style = GetWindowLongW(main_hwnd, GWL_STYLE);
        let strip_style = (WS_CAPTION.0
            | WS_THICKFRAME.0
            | WS_BORDER.0
            | WS_DLGFRAME.0
            | WS_SYSMENU.0
            | WS_MINIMIZEBOX.0
            | WS_MAXIMIZEBOX.0) as i32;
        SetWindowLongW(main_hwnd, GWL_STYLE, style & !strip_style);

        let ex_style = GetWindowLongW(main_hwnd, GWL_EXSTYLE);
        let strip_ex = (WS_EX_WINDOWEDGE.0 | WS_EX_CLIENTEDGE.0 | WS_EX_DLGMODALFRAME.0) as i32;
        SetWindowLongW(main_hwnd, GWL_EXSTYLE, ex_style & !strip_ex);

        let mi = monitor_rect_for_hwnd(main_hwnd);
        let r = mi.rcMonitor;
        let _ = SetWindowPos(
            main_hwnd,
            HWND_TOP,
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            SWP_FRAMECHANGED | SWP_SHOWWINDOW,
        );
        let _ = SetForegroundWindow(main_hwnd);
    }
    ANDROID_FULLSCREEN.store(true, Ordering::Relaxed);
    true
}

/// Restores draggable, minimizable, resizable Windows frame centered on the current monitor.
pub fn make_emulator_windowed() -> bool {
    let wins = enumerate_visible_windows();
    let Some((main_hwnd, emu_pid)) = find_main_emulator_window(&wins) else {
        return false;
    };

    hide_emulator_sidebars(&wins, emu_pid, main_hwnd);

    unsafe {
        let _ = ShowWindow(main_hwnd, SW_RESTORE);
        let style = GetWindowLongW(main_hwnd, GWL_STYLE);
        let add_style = (WS_CAPTION.0
            | WS_THICKFRAME.0
            | WS_SYSMENU.0
            | WS_MINIMIZEBOX.0
            | WS_MAXIMIZEBOX.0) as i32;
        SetWindowLongW(main_hwnd, GWL_STYLE, style | add_style);

        let mi = monitor_rect_for_hwnd(main_hwnd);
        let work = mi.rcWork;
        let ww = (work.right - work.left).min(1280);
        let wh = (work.bottom - work.top).min(750);
        let x = work.left + ((work.right - work.left) - ww) / 2;
        let y = work.top + ((work.bottom - work.top) - wh) / 2;

        let _ = SetWindowPos(
            main_hwnd,
            HWND_TOP,
            x,
            y,
            ww,
            wh,
            SWP_FRAMECHANGED | SWP_SHOWWINDOW,
        );
        let _ = SetForegroundWindow(main_hwnd);
    }
    ANDROID_FULLSCREEN.store(false, Ordering::Relaxed);
    true
}

pub fn toggle_emulator_fullscreen() -> Result<bool, String> {
    if ANDROID_FULLSCREEN.load(Ordering::Relaxed) {
        if !make_emulator_windowed() {
            return Err("Android TV no está en ejecución.".into());
        }
        Ok(false)
    } else {
        if !make_emulator_fullscreen() {
            return Err("Android TV no está en ejecución.".into());
        }
        Ok(true)
    }
}

pub fn minimize_emulator() -> Result<String, String> {
    let wins = enumerate_visible_windows();
    let Some((main_hwnd, emu_pid)) = find_main_emulator_window(&wins) else {
        return Err("Android TV no está en ejecución.".into());
    };
    hide_emulator_sidebars(&wins, emu_pid, main_hwnd);
    unsafe {
        let _ = ShowWindow(main_hwnd, SW_MINIMIZE);
    }
    Ok("Android TV minimizado.".into())
}

pub fn move_emulator_to_next_monitor() -> Result<String, String> {
    let wins = enumerate_visible_windows();
    let Some((main_hwnd, emu_pid)) = find_main_emulator_window(&wins) else {
        return Err("Android TV no está en ejecución.".into());
    };
    hide_emulator_sidebars(&wins, emu_pid, main_hwnd);

    let monitors = all_monitors();
    if monitors.len() < 2 {
        return Ok("Solo hay 1 pantalla conectada.".into());
    }

    let current = unsafe { MonitorFromWindow(main_hwnd, MONITOR_DEFAULTTONEAREST) };
    let idx = monitors
        .iter()
        .position(|(h, _)| h.0 == current.0)
        .unwrap_or(0);
    let (_, next_mi) = &monitors[(idx + 1) % monitors.len()];

    let is_fs = ANDROID_FULLSCREEN.load(Ordering::Relaxed);
    unsafe {
        let _ = ShowWindow(main_hwnd, SW_RESTORE);
        if is_fs {
            let r = next_mi.rcMonitor;
            let _ = SetWindowPos(
                main_hwnd,
                HWND_TOP,
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_FRAMECHANGED | SWP_SHOWWINDOW,
            );
        } else {
            let work = next_mi.rcWork;
            let ww = (work.right - work.left).min(1280);
            let wh = (work.bottom - work.top).min(750);
            let x = work.left + ((work.right - work.left) - ww) / 2;
            let y = work.top + ((work.bottom - work.top) - wh) / 2;
            let _ = SetWindowPos(
                main_hwnd,
                HWND_TOP,
                x,
                y,
                ww,
                wh,
                SWP_FRAMECHANGED | SWP_SHOWWINDOW,
            );
        }
        let _ = SetForegroundWindow(main_hwnd);
    }
    Ok("Android TV movido a la otra pantalla.".into())
}

pub fn is_emulator_foreground() -> bool {
    let fg = crate::input_win::foreground_window_title();
    fg.contains("Android Emulator") || fg.contains("WinTV_AndroidTV")
}

/// Devuelve el área cliente en coordenadas de pantalla `(left, top, right, bottom)` si el emulador Android TV está en primer plano.
///
/// Excluye barra de título y bordes de la ventana para que el arrastre, minimizar,
/// maximizar y cerrar de Windows funcionen de forma completamente nativa.
pub fn foreground_emulator_client_rect() -> Option<(i32, i32, i32, i32)> {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() {
            return None;
        }
        let root = GetAncestor(fg, GA_ROOT);
        let target = if root.0.is_null() { fg } else { root };
        let mut buf = [0u16; 256];
        let len = GetWindowTextW(target, &mut buf);
        let title = String::from_utf16_lossy(&buf[..len as usize]);
        if !(title.contains("Android Emulator") || title.contains("WinTV_AndroidTV")) {
            return None;
        }
        let mut rc = RECT::default();
        if GetClientRect(target, &mut rc).is_err() {
            return None;
        }
        let mut tl = POINT { x: rc.left, y: rc.top };
        let mut br = POINT { x: rc.right, y: rc.bottom };
        if !ClientToScreen(target, &mut tl).as_bool() || !ClientToScreen(target, &mut br).as_bool() {
            return None;
        }
        if br.x > tl.x + 100 && br.y > tl.y + 100 {
            Some((tl.x, tl.y, br.x, br.y))
        } else {
            None
        }
    }
}

/// Convierte una coordenada local `(px, py)` dentro de un área cliente `client_w × client_h` al lienzo 1920×1080 de Android TV.
///
/// Compensa automáticamente bandas laterales (monitores ultrapanorámicos) y bandas superior/inferior
/// (ventanas redimensionadas sin relación 16:9 exacta), fijando los límites en `[0..1919, 0..1079]`.
pub fn map_client_point_to_android(px: i32, py: i32, client_w: i32, client_h: i32) -> (i32, i32) {
    if client_w <= 0 || client_h <= 0 {
        return (960, 540);
    }
    let target_aspect = 1920.0_f64 / 1080.0_f64;
    let win_w = client_w as f64;
    let win_h = client_h as f64;
    let win_aspect = win_w / win_h;

    let (active_w, active_h, offset_x, offset_y) = if win_aspect > target_aspect {
        let ah = win_h;
        let aw = ah * target_aspect;
        (aw, ah, (win_w - aw) * 0.5, 0.0)
    } else {
        let aw = win_w;
        let ah = aw / target_aspect;
        (aw, ah, 0.0, (win_h - ah) * 0.5)
    };

    let nx = (((px as f64) - offset_x) / active_w).clamp(0.0, 1.0);
    let ny = (((py as f64) - offset_y) / active_h).clamp(0.0, 1.0);
    let ax = (nx * 1919.0).round() as i32;
    let ay = (ny * 1079.0).round() as i32;
    (ax.clamp(0, 1919), ay.clamp(0, 1079))
}

pub fn get_status(override_path: Option<&str>, avd_name: &str) -> AndroidStatus {
    let sdk = find_sdk_root(override_path);
    let (sdk_found, sdk_path, adb_found, emulator_found, serial) = match sdk {
        Some(ref p) => {
            let adb_ok = adb_exe(p).exists();
            let emu_ok = emulator_exe(p).exists();
            let ser = if adb_ok { active_emulator_serial(p) } else { None };
            (
                true,
                Some(p.to_string_lossy().to_string()),
                adb_ok,
                emu_ok,
                ser,
            )
        }
        None => (false, None, false, false, None),
    };
    let wins = enumerate_visible_windows();
    let running = serial.is_some() || find_main_emulator_window(&wins).is_some();
    AndroidStatus {
        sdk_found,
        sdk_path,
        adb_found,
        emulator_found,
        avd_name: avd_name.to_string(),
        avd_exists: avd_exists_on_disk(avd_name),
        running,
        adb_connected: serial.is_some(),
        device_serial: serial,
        fullscreen: ANDROID_FULLSCREEN.load(Ordering::Relaxed),
        scrcpy_found: find_scrcpy_exe().is_some(),
        audio_bridge_active: is_audio_bridge_active(),
    }
}

fn boost_windows_emulator_session_volume(emu_pid: u32) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        if let Ok(enumerator) =
            CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL)
        {
            if let Ok(device) = enumerator.GetDefaultAudioEndpoint(eRender, eConsole) {
                if let Ok(mgr) = device.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) {
                    if let Ok(sessions) = mgr.GetSessionEnumerator() {
                        if let Ok(count) = sessions.GetCount() {
                            for i in 0..count {
                                if let Ok(ctrl) = sessions.GetSession(i) {
                                    let mut match_pid = false;
                                    if let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() {
                                        if let Ok(pid) = ctrl2.GetProcessId() {
                                            if pid == emu_pid {
                                                match_pid = true;
                                            }
                                        }
                                        if !match_pid {
                                            if let Ok(sid) = ctrl2.GetSessionIdentifier() {
                                                let s = sid.to_string().unwrap_or_default().to_lowercase();
                                                if s.contains("qemu-system")
                                                    || s.contains("emulator")
                                                    || s.contains("scrcpy")
                                                {
                                                    match_pid = true;
                                                }
                                            }
                                        }
                                    }
                                    if match_pid {
                                        if let Ok(vol) =
                                            <IAudioSessionControl as Interface>::cast::<ISimpleAudioVolume>(&ctrl)
                                        {
                                            let _ = vol.SetMute(false, std::ptr::null());
                                            let _ = vol.SetMasterVolume(1.0, std::ptr::null());
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        CoUninitialize();
    }
}

/// Parsea el nivel numérico actual de `STREAM_MUSIC` desde `cmd media_session volume --stream 3 --get`.
///
/// Ejemplo de entrada esperada: `"volume is 11 in range [0..15]"` -> `Some(11)`.
fn parse_android_music_volume(output: &str) -> Option<u8> {
    for line in output.lines() {
        if let Some(pos) = line.find("volume is ") {
            let rest = line[pos + "volume is ".len()..].trim_start();
            let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(v) = digits.parse::<u8>() {
                return Some(v);
            }
        }
    }
    None
}

/// Asegura sesiones Windows CoreAudio (`emulator` y `scrcpy`) desmuteadas al 100% y sube `STREAM_MUSIC` a `15/15`.
///
/// Nunca reduce el volumen a cero; únicamente envía los pasos faltantes de `KEYCODE_VOLUME_UP`.
pub fn set_android_volume_max(override_path: Option<&str>) -> Result<String, String> {
    let sdk = find_sdk_root(override_path).ok_or("Android SDK no encontrado.")?;

    // 1. Ensure Windows CoreAudio per-app session for emulator / scrcpy is unmuted at 100%
    let wins = enumerate_visible_windows();
    if let Some((_, emu_pid)) = find_main_emulator_window(&wins) {
        boost_windows_emulator_session_volume(emu_pid);
    } else {
        boost_windows_emulator_session_volume(0);
    }

    if active_emulator_serial(&sdk).is_none() {
        return Ok("Sesión de audio Windows al 100%.".into());
    }

    // 2. Restore clean stereo HAL output (no surround downmix) & disable clicky touch sounds
    let _ = run_adb(&sdk, &["shell", "settings", "put", "global", "encoded_surround_output", "0"]);
    let _ = run_adb(&sdk, &["shell", "settings", "put", "system", "sound_effects_enabled", "0"]);

    // 3. Query current STREAM_MUSIC level and raise directly to 15/15 without ever dropping to 0
    let cur = run_adb(&sdk, &["shell", "cmd", "media_session", "volume", "--stream", "3", "--get"])
        .ok()
        .and_then(|out| parse_android_music_volume(&out));

    if let Some(c) = cur {
        if c >= 15 {
            return Ok("Volumen Android TV al 100% (15/15).".into());
        }
    }

    let steps = cur.map(|c| 15u8.saturating_sub(c)).unwrap_or(15) as usize;
    if steps > 0 {
        let mut up_args: Vec<&str> = vec!["shell", "input", "keyevent"];
        up_args.extend(std::iter::repeat("24").take(steps));
        let _ = run_adb(&sdk, &up_args);
    }

    Ok("Volumen Android TV al 100% (15/15).".into())
}

/// Inicia Android TV (`emulator.exe`) en segundo plano con audio WASAPI (`-audio none` + `scrcpy`) o driver elegido.
pub fn start_emulator(
    override_path: Option<&str>,
    avd_name: &str,
    audio_mode: &str,
    gpu_mode: &str,
    ram_mb: u32,
) -> Result<String, String> {
    let wins = enumerate_visible_windows();
    if let Some((hwnd, emu_pid)) = find_main_emulator_window(&wins) {
        hide_emulator_sidebars(&wins, emu_pid, hwnd);
        if ANDROID_FULLSCREEN.load(Ordering::Relaxed) {
            make_emulator_fullscreen();
        } else {
            unsafe {
                let _ = ShowWindow(hwnd, SW_RESTORE);
                let _ = SetForegroundWindow(hwnd);
            }
        }
        return Ok("Android TV ya estaba activo y se trajo al frente.".into());
    }

    let sdk = find_sdk_root(override_path).ok_or("Android SDK no encontrado en este PC.")?;
    let emu = emulator_exe(&sdk);
    if !emu.exists() {
        return Err("emulator.exe no encontrado en el Android SDK.".into());
    }
    if !avd_exists_on_disk(avd_name) {
        return Err(format!(
            "El perfil '{}' no existe aún. Ejecuta la configuración portátil.",
            avd_name
        ));
    }

    let gpu_clean = match gpu_mode {
        "angle_d3d11" | "swiftshader_indirect" | "host" => gpu_mode,
        _ => "host",
    };

    ensure_clean_avd_config(avd_name, gpu_clean, ram_mb);
    ANDROID_FULLSCREEN.store(true, Ordering::Relaxed);

    let mut cmd = Command::new(emu);
    cmd.args([
        "-avd",
        avd_name,
        "-gpu",
        gpu_clean,
        "-netdelay",
        "none",
        "-netspeed",
        "full",
        "-no-boot-anim",
        "-no-snapshot-save",
    ]);

    let scrcpy_ready = find_scrcpy_exe().is_some();
    let mut use_wasapi_bridge = false;
    let mut fallback_dsound = false;

    match audio_mode {
        "wasapi_digital" => {
            if scrcpy_ready {
                cmd.env("QEMU_AUDIO_DRV", "none").args(["-audio", "none"]);
                use_wasapi_bridge = true;
            } else {
                // Graceful fallback if user hasn't installed scrcpy yet
                cmd.env("QEMU_AUDIO_DRV", "dsound")
                    .env("QEMU_AUDIO_OUT_FIXED_SETTINGS", "1")
                    .env("QEMU_AUDIO_DAC_FIXED_FREQ", "48000")
                    .env("QEMU_AUDIO_DAC_FIXED_BITS", "16")
                    .env("QEMU_AUDIO_DAC_FIXED_CHANNELS", "2")
                    .args(["-audio", "dsound"]);
                fallback_dsound = true;
            }
        }
        "dsound" => {
            cmd.env("QEMU_AUDIO_DRV", "dsound")
                .env("QEMU_AUDIO_OUT_FIXED_SETTINGS", "1")
                .env("QEMU_AUDIO_DAC_FIXED_FREQ", "48000")
                .env("QEMU_AUDIO_DAC_FIXED_BITS", "16")
                .env("QEMU_AUDIO_DAC_FIXED_CHANNELS", "2")
                .args(["-audio", "dsound"]);
        }
        "hda_legacy" => {
            cmd.env("QEMU_AUDIO_DRV", "dsound")
                .env("QEMU_AUDIO_OUT_FIXED_SETTINGS", "1")
                .env("QEMU_AUDIO_DAC_FIXED_FREQ", "48000")
                .env("QEMU_AUDIO_DAC_FIXED_BITS", "16")
                .env("QEMU_AUDIO_DAC_FIXED_CHANNELS", "2")
                .args(["-audio", "dsound", "-feature", "-VirtioSndCard"]);
        }
        _ => {
            cmd.env("QEMU_AUDIO_DRV", "winaudio")
                .env("QEMU_AUDIO_OUT_FIXED_SETTINGS", "1")
                .env("QEMU_AUDIO_DAC_FIXED_FREQ", "48000")
                .env("QEMU_AUDIO_DAC_FIXED_BITS", "16")
                .env("QEMU_AUDIO_DAC_FIXED_CHANNELS", "2");
        }
    }

    cmd.spawn()
        .map_err(|e| format!("No se pudo iniciar el emulador: {}", e))?;

    let sdk_clone = sdk.clone();
    std::thread::spawn(move || {
        let mut calibrated = false;
        for _ in 0..75 {
            std::thread::sleep(Duration::from_millis(1000));
            let wins = enumerate_visible_windows();
            if let Some((hwnd, pid)) = find_main_emulator_window(&wins) {
                hide_emulator_sidebars(&wins, pid, hwnd);
                if ANDROID_FULLSCREEN.load(Ordering::Relaxed) {
                    make_emulator_fullscreen();
                }
            }
            if !calibrated && active_emulator_serial(&sdk_clone).is_some() {
                if let Ok(prop) = run_adb(&sdk_clone, &["shell", "getprop", "sys.boot_completed"]) {
                    if prop.trim() == "1" {
                        calibrated = true;
                        let sdk_str = sdk_clone.to_string_lossy().to_string();
                        if use_wasapi_bridge {
                            std::thread::sleep(Duration::from_millis(500));
                            let _ = start_scrcpy_audio(Some(&sdk_str));
                        }
                        let _ = set_android_volume_max(Some(&sdk_str));
                        if use_wasapi_bridge {
                            std::thread::sleep(Duration::from_millis(2000));
                            if !is_audio_bridge_active() {
                                let _ = start_scrcpy_audio(Some(&sdk_str));
                            }
                            boost_windows_emulator_session_volume(0);
                        }
                    }
                }
            }
        }
    });

    if use_wasapi_bridge {
        Ok("Iniciando Android TV con Audio Digital WASAPI (cero estática)...".into())
    } else if fallback_dsound {
        Ok("Iniciando Android TV en DirectSound (instala scrcpy para Audio Digital WASAPI).".into())
    } else {
        Ok("Iniciando Android TV...".into())
    }
}

/// Detiene el puente WASAPI, cierra el pipe ADB y apaga limpiamente el emulador Android TV.
pub fn stop_emulator(override_path: Option<&str>) -> Result<String, String> {
    stop_scrcpy_audio();
    stop_adb_pipe();
    let sdk = find_sdk_root(override_path).ok_or("Android SDK no encontrado.")?;
    let _ = run_adb(&sdk, &["emu", "kill"]);
    Ok("Android TV detenido.".into())
}

/// Abre el launcher principal de Google TV (`CATEGORY_HOME`) sin cerrar la sesión ni volver a WinTV.
pub fn open_android_home(override_path: Option<&str>) -> Result<String, String> {
    let sdk = find_sdk_root(override_path).ok_or("Android SDK no encontrado.")?;
    let wins = enumerate_visible_windows();
    if let Some((hwnd, pid)) = find_main_emulator_window(&wins) {
        hide_emulator_sidebars(&wins, pid, hwnd);
        unsafe {
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
        }
    }
    if !send_adb_shell_fast(&sdk, "input keyevent 3") {
        let _ = run_adb(&sdk, &["shell", "input", "keyevent", "3"]);
    }
    let _ = run_adb(
        &sdk,
        &[
            "shell",
            "am",
            "start",
            "-a",
            "android.intent.action.MAIN",
            "-c",
            "android.intent.category.HOME",
        ],
    );
    Ok("Inicio de Google TV abierto.".into())
}

/// Abre la pantalla nativa de Ajustes del sistema Android TV (`android.settings.SETTINGS`).
pub fn open_android_settings(override_path: Option<&str>) -> Result<String, String> {
    let sdk = find_sdk_root(override_path).ok_or("Android SDK no encontrado.")?;
    let wins = enumerate_visible_windows();
    if let Some((hwnd, pid)) = find_main_emulator_window(&wins) {
        hide_emulator_sidebars(&wins, pid, hwnd);
        unsafe {
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
        }
    }
    let _ = run_adb(
        &sdk,
        &["shell", "am", "start", "-a", "android.settings.SETTINGS"],
    );
    Ok("Configuración de Android TV abierta.".into())
}

fn friendly_package_name(pkg: &str) -> String {
    match pkg {
        "com.android.vending" => "Google Play Store".into(),
        "com.google.android.youtube.tv" => "YouTube (Android TV)".into(),
        "com.netflix.ninja" => "Netflix (Android TV)".into(),
        "com.stremio.one" => "Stremio (Android TV)".into(),
        "com.spotify.tv.android" => "Spotify (Android TV)".into(),
        "com.crunchyroll.crunchyroid" => "Crunchyroll".into(),
        "com.disney.disneyplus" => "Disney+ (Android TV)".into(),
        "com.hbo.hbonow" | "com.wbd.stream" => "Max (Android TV)".into(),
        "org.videolan.vlc" => "VLC Player".into(),
        _ => {
            let last = pkg.split('.').last().unwrap_or(pkg);
            let mut chars = last.chars();
            match chars.next() {
                None => pkg.to_string(),
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
            }
        }
    }
}

/// Lista Google Play Store y las aplicaciones de terceros instaladas dentro de Android TV.
pub fn list_apps(override_path: Option<&str>) -> Result<Vec<AndroidApp>, String> {
    let sdk = find_sdk_root(override_path).ok_or("Android SDK no encontrado.")?;
    let mut apps = vec![AndroidApp {
        package: "com.android.vending".into(),
        name: "Google Play Store".into(),
        is_store: true,
    }];

    if active_emulator_serial(&sdk).is_none() {
        return Ok(apps);
    }

    if let Ok(out) = run_adb(&sdk, &["shell", "pm", "list", "packages", "-3"]) {
        for line in out.lines() {
            if let Some(pkg) = line.strip_prefix("package:") {
                let pkg = pkg.trim();
                if !pkg.is_empty() && pkg != "com.android.vending" {
                    apps.push(AndroidApp {
                        package: pkg.to_string(),
                        name: friendly_package_name(pkg),
                        is_store: false,
                    });
                }
            }
        }
    }
    Ok(apps)
}

/// Arranca Android TV si estaba detenido y lanza la aplicación indicada por su `package`.
pub fn launch_app(
    override_path: Option<&str>,
    avd_name: &str,
    audio_mode: &str,
    gpu_mode: &str,
    ram_mb: u32,
    package: &str,
) -> Result<String, String> {
    let sdk = find_sdk_root(override_path).ok_or("Android SDK no encontrado.")?;
    if active_emulator_serial(&sdk).is_none() {
        start_emulator(override_path, avd_name, audio_mode, gpu_mode, ram_mb)?;
        let mut ready = false;
        for _ in 0..70 {
            std::thread::sleep(Duration::from_millis(500));
            if active_emulator_serial(&sdk).is_some() {
                ready = true;
                break;
            }
        }
        if !ready {
            return Err("Android TV está arrancando; vuelve a tocar la app en unos segundos.".into());
        }
        let _ = set_android_volume_max(override_path);
    }

    if ANDROID_FULLSCREEN.load(Ordering::Relaxed) {
        make_emulator_fullscreen();
    }

    let leanback = run_adb(
        &sdk,
        &[
            "shell",
            "monkey",
            "-p",
            package,
            "-c",
            "android.intent.category.LEANBACK_LAUNCHER",
            "1",
        ],
    );
    if leanback.is_err() {
        run_adb(
            &sdk,
            &[
                "shell",
                "monkey",
                "-p",
                package,
                "-c",
                "android.intent.category.LAUNCHER",
                "1",
            ],
        )?;
    }
    Ok(format!("Abriendo {} en Android TV", friendly_package_name(package)))
}

/// Instala o actualiza un archivo `.apk` local dentro del emulador usando `adb install -r`.
pub fn install_apk(override_path: Option<&str>, apk_path: &str) -> Result<String, String> {
    let sdk = find_sdk_root(override_path).ok_or("Android SDK no encontrado.")?;
    if active_emulator_serial(&sdk).is_none() {
        return Err("Inicia primero Android TV antes de instalar un APK.".into());
    }
    run_adb(&sdk, &["install", "-r", apk_path])?;
    Ok("APK instalado correctamente en Android TV.".into())
}

/// Traduce acciones de navegación a códigos `KEYCODE_*` de Android y los envía vía pipe ADB rápido.
pub fn send_key(override_path: Option<&str>, action: &str) {
    let Some(sdk) = find_sdk_root(override_path) else {
        return;
    };
    let code: &str = match action {
        "up" => "19",
        "down" => "20",
        "left" => "21",
        "right" => "22",
        "ok" | "enter" => "23",
        "back" | "escape" => "4",
        "android_home" | "home" => "3",
        "recents" | "app_switch" => "187",
        "menu" => "82",
        "search" => "84",
        "assist" => "219",
        "captions" => "175",
        "info" => "165",
        "play_pause" => "85",
        "rewind" => "89",
        "fast_forward" => "90",
        "next_track" => "87",
        "prev_track" => "88",
        "vol_up" => "24",
        "vol_down" => "25",
        "mute" => "164",
        _ => return,
    };
    let cmd = format!("input keyevent {}", code);
    if !send_adb_shell_fast(&sdk, &cmd) {
        let _ = run_adb(&sdk, &["shell", "input", "keyevent", code]);
    }
}

/// Inyecta un clic de ratón en coordenadas 1920×1080 de Android TV (`input mouse tap`) vía pipe ADB rápido.
pub fn send_mouse_tap(override_path: Option<&str>, x: i32, y: i32) {
    let Some(sdk) = find_sdk_root(override_path) else {
        return;
    };
    let cx = x.clamp(0, 1919);
    let cy = y.clamp(0, 1079);
    let cmd = format!("input mouse tap {} {}", cx, cy);
    if !send_adb_shell_fast(&sdk, &cmd) {
        let xs = cx.to_string();
        let ys = cy.to_string();
        let _ = run_adb(&sdk, &["shell", "input", "mouse", "tap", &xs, &ys]);
    }
}

/// Inyecta un arrastre o desplazamiento de ratón entre dos coordenadas 1920×1080 de Android TV (`input mouse swipe`).
pub fn send_mouse_swipe(
    override_path: Option<&str>,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
    duration_ms: u32,
) {
    let Some(sdk) = find_sdk_root(override_path) else {
        return;
    };
    let cx1 = x1.clamp(0, 1919);
    let cy1 = y1.clamp(0, 1079);
    let cx2 = x2.clamp(0, 1919);
    let cy2 = y2.clamp(0, 1079);
    let dur = duration_ms.clamp(60, 1500);
    let cmd = format!("input mouse swipe {} {} {} {} {}", cx1, cy1, cx2, cy2, dur);
    if !send_adb_shell_fast(&sdk, &cmd) {
        let s1 = cx1.to_string();
        let s2 = cy1.to_string();
        let s3 = cx2.to_string();
        let s4 = cy2.to_string();
        let s5 = dur.to_string();
        let _ = run_adb(&sdk, &["shell", "input", "mouse", "swipe", &s1, &s2, &s3, &s4, &s5]);
    }
}

pub fn send_text(override_path: Option<&str>, text: &str) {
    let Some(sdk) = find_sdk_root(override_path) else {
        return;
    };
    let escaped = text.replace(' ', "%s").replace('"', "\\\"");
    let cmd = format!("input text \"{}\"", escaped);
    if !send_adb_shell_fast(&sdk, &cmd) {
        let _ = run_adb(&sdk, &["shell", "input", "text", &escaped]);
    }
}

/// Abre un asistente PowerShell autocontenido en 6 pasos para preparar Android TV en cualquier PC sin herramientas dev.
///
/// Incluye:
/// 1. Comprobación informativa de virtualización VT-x / SVM en Windows.
/// 2. Descarga automática de Eclipse Temurin JRE 17 portátil si el PC no tiene Java 17+.
/// 3. Descarga de Android Command-Line Tools.
/// 4. Aceptación de licencias e instalación de `platform-tools`, `emulator` y Google TV Android 36.
/// 5. Creación y optimización del perfil AVD (`tv_1080p`, sin barra lateral, Play Store y GPU).
/// 6. Instalación de `scrcpy` portátil para el puente de Audio Digital WASAPI.
pub fn launch_portable_setup(avd_name: &str) -> Result<String, String> {
    let script = format!(
        r#"
$ErrorActionPreference = 'Stop'
Write-Host '=== WinTV: Instalador Completo de Android TV + Google Play Store ===' -ForegroundColor Cyan
Write-Host 'Este asistente prepara todo lo necesario de forma automatica en tu PC.' -ForegroundColor Gray

# Paso 1/6: Comprobación informativa de virtualización de CPU en BIOS/Windows
Write-Host '[1/6] Verificando compatibilidad de virtualizacion del procesador...'
try {{
  $cpu = Get-CimInstance -ClassName Win32_Processor -ErrorAction SilentlyContinue | Select-Object -First 1
  if ($cpu -and ($cpu.VirtualizationFirmwareEnabled -eq $false)) {{
    Write-Host 'AVISO: La virtualizacion VT-x/SVM parece desactivada en BIOS. El instalador continuara, pero si Android TV no arranca deberas activar Virtualizacion (VT-x / AMD-V) y Plataforma de hipervisor de Windows.' -ForegroundColor Yellow
  }} else {{
    Write-Host 'Virtualizacion verificada correctamente.' -ForegroundColor Green
  }}
}} catch {{
  Write-Host 'No se pudo consultar WMI de virtualizacion; continuando...' -ForegroundColor DarkGray
}}

# Paso 2/6: Asegurar Java 17+ portátil (sdkmanager/avdmanager requieren JVM) sin obligar al usuario a instalar JDK
Write-Host '[2/6] Verificando Java 17+ portátil para Android Tools...'
$runtimeDir = "$env:LOCALAPPDATA\WinTV-Runtime"
$jreBase = "$runtimeDir\jre"
New-Item -ItemType Directory -Force -Path $jreBase | Out-Null

$hasModernJava = $false
$javaCmd = Get-Command java.exe -ErrorAction SilentlyContinue
if ($javaCmd) {{
  try {{
    $verOut = (& $javaCmd.Source -version 2>&1) -join ' '
    if ($verOut -match '"(17|18|19|20|21|22|23|24)\.') {{
      $hasModernJava = $true
    }}
  }} catch {{}}
}}

$portableJavaExe = Get-ChildItem -Path $jreBase -Filter "java.exe" -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1
if (-not $hasModernJava -and -not $portableJavaExe) {{
  Write-Host 'Descargando Java 17 portatil (Eclipse Temurin JRE)...' -ForegroundColor Cyan
  $jreZip = "$env:TEMP\temurin-jre17.zip"
  Invoke-WebRequest -Uri 'https://api.adoptium.net/v3/binary/latest/17/ga/windows/x64/jre/hotspot/normal/eclipse?project=jdk' -OutFile $jreZip
  Expand-Archive -Path $jreZip -DestinationPath $jreBase -Force
  Remove-Item -Force $jreZip
  $portableJavaExe = Get-ChildItem -Path $jreBase -Filter "java.exe" -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1
}}

if ($portableJavaExe -and -not $hasModernJava) {{
  $javaHomeDir = Split-Path (Split-Path $portableJavaExe.FullName -Parent) -Parent
  $env:JAVA_HOME = $javaHomeDir
  $env:PATH = "$(Split-Path $portableJavaExe.FullName -Parent);$env:PATH"
  Write-Host "Usando Java portatil en $javaHomeDir" -ForegroundColor Green
}}

$sdk = "$env:LOCALAPPDATA\Android\Sdk"
$cmdline = "$sdk\cmdline-tools\latest"
if (-not (Test-Path "$cmdline\bin\sdkmanager.bat")) {{
  Write-Host '[3/6] Descargando Android Command-Line Tools...'
  New-Item -ItemType Directory -Force -Path "$sdk\cmdline-tools" | Out-Null
  $zip = "$env:TEMP\cmdline-tools.zip"
  Invoke-WebRequest -Uri 'https://dl.google.com/android/repository/commandlinetools-win-13114758_latest.zip' -OutFile $zip
  $tmp = "$env:TEMP\cmdline-extract"
  if (Test-Path $tmp) {{ Remove-Item -Recurse -Force $tmp }}
  Expand-Archive -Path $zip -DestinationPath $tmp -Force
  Move-Item "$tmp\cmdline-tools" $cmdline
  Remove-Item -Force $zip
  Remove-Item -Recurse -Force $tmp
}}
[Environment]::SetEnvironmentVariable('ANDROID_HOME', $sdk, 'User')
[Environment]::SetEnvironmentVariable('ANDROID_SDK_ROOT', $sdk, 'User')
$env:ANDROID_HOME = $sdk
$env:ANDROID_SDK_ROOT = $sdk
$sdkmgr = "$cmdline\bin\sdkmanager.bat"
$avdmgr = "$cmdline\bin\avdmanager.bat"

Write-Host '[4/6] Aceptando licencias y descargando Google TV + Emulator + ADB (puede tardar varios minutos)...'
1..30 | ForEach-Object {{ 'y' }} | & $sdkmgr --licenses | Out-Null
& $sdkmgr 'platform-tools' 'emulator' 'system-images;android-36;google-tv;x86_64'

Write-Host '[5/6] Creando y optimizando perfil {avd}...'
'no' | & $avdmgr create avd --force --name '{avd}' --package 'system-images;android-36;google-tv;x86_64' --device 'tv_1080p'
$avdCfg = "$env:USERPROFILE\.android\avd\{avd}.avd\config.ini"
if (Test-Path $avdCfg) {{
  Add-Content -Path $avdCfg -Value "`nshowDeviceFrame=no`nskin.dynamic=no`nhw.initialOrientation=landscape`nPlayStore.enabled=yes`nhw.ramSize=4096`nhw.gpu.enabled=yes`nhw.gpu.mode=host`nhw.keyboard=yes`nhw.dPad=yes`nhw.audioOutput=yes`nhw.audioInput=no"
}}

Write-Host '[6/6] Instalando Puente de Audio Digital WASAPI (scrcpy) en WinTV-Runtime...'
$scrcpyDir = "$runtimeDir\scrcpy"
New-Item -ItemType Directory -Force -Path $scrcpyDir | Out-Null
try {{
  $rel = Invoke-RestMethod -Uri 'https://api.github.com/repos/Genymobile/scrcpy/releases/latest' -Headers @{{'User-Agent'='WinTV'}}
  $asset = $rel.assets | Where-Object {{ $_.name -match '^scrcpy-win64-.*\.zip$' }} | Select-Object -First 1
  if ($asset) {{
    $zipS = "$env:TEMP\$($asset.name)"
    Invoke-WebRequest -Uri $asset.browser_download_url -OutFile $zipS
    $tmpS = "$env:TEMP\scrcpy_extract"
    if (Test-Path $tmpS) {{ Remove-Item -Recurse -Force $tmpS }}
    Expand-Archive -Path $zipS -DestinationPath $tmpS -Force
    $inner = Get-ChildItem -Path $tmpS -Directory | Select-Object -First 1
    Copy-Item -Path "$($inner.FullName)\*" -Destination $scrcpyDir -Recurse -Force
    Remove-Item -Recurse -Force $tmpS, $zipS
  }}
}} catch {{
  Write-Host "Aviso: no se pudo descargar scrcpy automáticamente ($($_.Exception.Message))" -ForegroundColor Yellow
}}
Write-Host 'Listo! Android TV quedo instalado y configurado. Ya puedes volver a WinTV y abrirlo.' -ForegroundColor Green
Read-Host 'Presiona Enter para cerrar'
"#,
        avd = avd_name
    );

    let tmp_ps1 = std::env::temp_dir().join("wintv_android_setup.ps1");
    std::fs::write(&tmp_ps1, script).map_err(|e| e.to_string())?;
    Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
            &tmp_ps1.to_string_lossy(),
        ])
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok("Asistente de instalación de Android TV abierto.".into())
}

#[cfg(test)]
mod tests {
    use super::{map_client_point_to_android, parse_android_music_volume};

    #[test]
    fn test_parse_android_music_volume() {
        assert_eq!(parse_android_music_volume("[STREAM_MUSIC]\n   Mute: false\n   volume is 11 in range [0..15]\n"), Some(11));
        assert_eq!(parse_android_music_volume("volume is 15 in range [0..15]"), Some(15));
        assert_eq!(parse_android_music_volume("volume is 0 in range [0..15]"), Some(0));
        assert_eq!(parse_android_music_volume("no volume output"), None);
    }

    #[test]
    fn test_map_client_point_to_android() {
        assert_eq!(map_client_point_to_android(960, 540, 1920, 1080), (960, 540));
        assert_eq!(map_client_point_to_android(0, 0, 1920, 1080), (0, 0));
        assert_eq!(map_client_point_to_android(1920, 1080, 1920, 1080), (1919, 1079));
        // Ultrawide pillarboxed (2560x1080 -> active 1920px centered, offset_x=320)
        assert_eq!(map_client_point_to_android(100, 540, 2560, 1080), (0, 540));
        assert_eq!(map_client_point_to_android(1280, 540, 2560, 1080), (960, 540));
        // Tall letterboxed (1280x1000 -> active 1280x720 centered, offset_y=140)
        assert_eq!(map_client_point_to_android(640, 20, 1280, 1000), (960, 0));
        assert_eq!(map_client_point_to_android(640, 500, 1280, 1000), (960, 540));
    }
}
