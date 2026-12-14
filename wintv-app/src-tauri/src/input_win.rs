//! Gestión de entrada nativa en Windows, foco de ventanas y soporte multi-mando.
//!
//! Combina **XInput** (mandos Xbox y compatibles) con **WinMM HID** (`joyGetPosEx`)
//! para leer mandos PlayStation 4/5, Nintendo Switch Pro, 8BitDo, Logitech y Razer,
//! además de implementar la instancia única (`CreateMutexW`), el modo Air-Mouse y
//! las operaciones de pantalla completa/multi-monitor (`F11`).

use serde::Serialize;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, HMODULE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Media::Multimedia::{
    joyGetDevCapsW, joyGetNumDevs, joyGetPosEx, JOYCAPSW, JOYERR_NOERROR, JOYINFOEX,
};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT,
    KEYBD_EVENT_FLAGS, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
    MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP,
    MOUSEEVENTF_WHEEL, MOUSEINPUT, VIRTUAL_KEY, VK_APPS, VK_BACK, VK_BROWSER_BACK,
    VK_BROWSER_FORWARD, VK_BROWSER_HOME, VK_CONTROL, VK_DOWN, VK_ESCAPE, VK_F11, VK_F12,
    VK_F2, VK_F3, VK_F4, VK_HOME, VK_LEFT, VK_LWIN, VK_MEDIA_NEXT_TRACK, VK_MEDIA_PLAY_PAUSE,
    VK_MEDIA_PREV_TRACK, VK_MENU, VK_NEXT, VK_PRIOR, VK_RETURN, VK_RIGHT, VK_SHIFT, VK_SPACE,
    VK_TAB, VK_UP, VK_VOLUME_DOWN, VK_VOLUME_MUTE, VK_VOLUME_UP,
};
use windows::Win32::UI::Input::XboxController::{
    XInputGetState, XINPUT_GAMEPAD_A, XINPUT_GAMEPAD_B, XINPUT_GAMEPAD_BACK,
    XINPUT_GAMEPAD_DPAD_DOWN, XINPUT_GAMEPAD_DPAD_LEFT, XINPUT_GAMEPAD_DPAD_RIGHT,
    XINPUT_GAMEPAD_DPAD_UP, XINPUT_GAMEPAD_LEFT_SHOULDER, XINPUT_GAMEPAD_RIGHT_SHOULDER,
    XINPUT_GAMEPAD_START, XINPUT_GAMEPAD_X, XINPUT_GAMEPAD_Y, XINPUT_STATE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, FindWindowW, GetAncestor, GetCursorPos, GetForegroundWindow, GetMessageW,
    GetWindowTextW, GetWindowThreadProcessId, SetCursorPos, SetForegroundWindow, SetWindowsHookExW,
    ShowWindow, GA_ROOT, HHOOK, KBDLLHOOKSTRUCT, MSG, MSLLHOOKSTRUCT, SW_MINIMIZE, SW_RESTORE,
    WH_KEYBOARD_LL, WH_MOUSE_LL, WM_KEYDOWN, WM_KEYUP, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MOUSEHWHEEL, WM_MOUSEWHEEL, WM_RBUTTONDOWN, WM_RBUTTONUP,
    WM_SYSKEYDOWN, WM_SYSKEYUP, WM_XBUTTONDOWN, WM_XBUTTONUP,
};

use crate::android_tv;
use crate::config::WinTvConfig;

const JOY_RETURNALL: u32 = 0x000000FF;
static SINGLE_INSTANCE_MUTEX: OnceLock<isize> = OnceLock::new();

/// Garantiza que solo exista una instancia de WinTV ejecutándose en el sistema.
///
/// Usa un Mutex nombrado de Windows (`Local\WinTV_SingleInstance_Mutex`). Si ya existe
/// otra instancia abierta (ej. doble clic accidental), busca su ventana `"WinTV"`,
/// la restaura/enfoca y devuelve `false` para cerrar el proceso duplicado antes de
/// que intente volver a enlazar el puerto TCP 8765.
pub fn acquire_single_instance_or_focus_existing() -> bool {
    let mutex_name: Vec<u16> = "Local\\WinTV_SingleInstance_Mutex\0".encode_utf16().collect();
    unsafe {
        if let Ok(handle) = CreateMutexW(None, false, PCWSTR(mutex_name.as_ptr())) {
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let win_title: Vec<u16> = "WinTV\0".encode_utf16().collect();
                if let Ok(hwnd) = FindWindowW(PCWSTR::null(), PCWSTR(win_title.as_ptr())) {
                    if !hwnd.0.is_null() {
                        let _ = ShowWindow(hwnd, SW_RESTORE);
                        let _ = SetForegroundWindow(hwnd);
                    }
                }
                return false;
            }
            let _ = SINGLE_INSTANCE_MUTEX.set(handle.0 as isize);
        }
    }
    true
}

/// Resumen público del mando físico conectado actualmente en Windows.
#[derive(Clone, Serialize)]
pub struct GamepadInfo {
    /// Cantidad total de mandos activos detectados (XInput + HID).
    pub count: u32,
    /// Nombre legible del dispositivo (ej. `"PlayStation 4 (DualShock 4)"`).
    pub name: Option<String>,
    /// Familia normalizada: `"none"`, `"playstation"`, `"xbox"` o `"generic"`.
    pub kind: String,
}

/// Estado atómico compartido de entrada entre el bucle HID, el servidor WebSocket y la UI.
#[derive(Clone)]
pub struct InputState {
    /// Indica si el joystick derecho controla el cursor del sistema (modo Air-Mouse).
    pub air_mouse: Arc<AtomicBool>,
    /// Conteo atómico de mandos detectados.
    pub gamepad_count: Arc<AtomicU32>,
    /// Nombre del último mando prioritario detectado.
    pub gamepad_name: Arc<Mutex<Option<String>>>,
    /// Categoría de botones (`"playstation"`, `"xbox"`, `"generic"` o `"none"`).
    pub gamepad_kind: Arc<Mutex<String>>,
}

impl InputState {
    /// Inicializa el estado compartido de entrada sin mandos ni Air-Mouse activo.
    pub fn new() -> Self {
        Self {
            air_mouse: Arc::new(AtomicBool::new(false)),
            gamepad_count: Arc::new(AtomicU32::new(0)),
            gamepad_name: Arc::new(Mutex::new(None)),
            gamepad_kind: Arc::new(Mutex::new("none".to_string())),
        }
    }

    pub fn info(&self) -> GamepadInfo {
        GamepadInfo {
            count: self.gamepad_count.load(Ordering::Relaxed),
            name: self.gamepad_name.lock().unwrap().clone(),
            kind: self.gamepad_kind.lock().unwrap().clone(),
        }
    }
}

fn make_key_input(vk: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

/// Simula la pulsación completa (bajada + subida) de una tecla virtual de Windows.
pub fn tap_vk(vk: VIRTUAL_KEY, extended: bool) {
    let down_flags = if extended {
        KEYEVENTF_EXTENDEDKEY
    } else {
        KEYBD_EVENT_FLAGS(0)
    };
    let up_flags = if extended {
        KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP
    } else {
        KEYEVENTF_KEYUP
    };
    let inputs = [make_key_input(vk, down_flags), make_key_input(vk, up_flags)];
    unsafe {
        SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

pub fn tap_combo(vks: &[VIRTUAL_KEY]) {
    let mut inputs = Vec::with_capacity(vks.len() * 2);
    for &vk in vks {
        inputs.push(make_key_input(vk, KEYBD_EVENT_FLAGS(0)));
    }
    for &vk in vks.iter().rev() {
        inputs.push(make_key_input(vk, KEYEVENTF_KEYUP));
    }
    unsafe {
        SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

/// Envía una acción simbólica (`"ok"`, `"vol_up"`, `"alt_f4"`, etc.) al sistema operativo activo.
pub fn send_key_action(action: &str) {
    match action {
        "up" => tap_vk(VK_UP, true),
        "down" => tap_vk(VK_DOWN, true),
        "left" => tap_vk(VK_LEFT, true),
        "right" => tap_vk(VK_RIGHT, true),
        "ok" | "enter" => tap_vk(VK_RETURN, false),
        "back" | "escape" => tap_vk(VK_ESCAPE, false),
        "backspace" => tap_vk(VK_BACK, false),
        "tab" => tap_vk(VK_TAB, false),
        "vol_up" => tap_vk(VK_VOLUME_UP, true),
        "vol_down" => tap_vk(VK_VOLUME_DOWN, true),
        "mute" => tap_vk(VK_VOLUME_MUTE, true),
        "play_pause" => tap_vk(VK_MEDIA_PLAY_PAUSE, true),
        "next_track" => tap_vk(VK_MEDIA_NEXT_TRACK, true),
        "prev_track" => tap_vk(VK_MEDIA_PREV_TRACK, true),
        "alt_f4" => tap_combo(&[VK_MENU, VK_F4]),
        "win_d" => tap_combo(&[VK_LWIN, VIRTUAL_KEY(0x44)]),
        _ => {}
    }
}

/// Escribe texto Unicode completo en la ventana activa usando `KEYEVENTF_UNICODE`.
pub fn send_unicode_text(text: &str) {
    let utf16: Vec<u16> = text.encode_utf16().collect();
    let mut inputs = Vec::with_capacity(utf16.len() * 2);
    for code in utf16 {
        inputs.push(INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: code,
                    dwFlags: KEYEVENTF_UNICODE,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        });
        inputs.push(INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: code,
                    dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        });
    }
    if !inputs.is_empty() {
        unsafe {
            SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
        }
    }
}

/// Desplaza el puntero del ratón de forma relativa desde su posición actual en pantalla.
pub fn move_mouse_rel(dx: i32, dy: i32) {
    unsafe {
        let mut pt = POINT::default();
        if GetCursorPos(&mut pt).is_ok() {
            let _ = SetCursorPos(pt.x + dx, pt.y + dy);
        }
    }
}

/// Ejecuta un clic izquierdo o derecho sintético en la posición actual del cursor.
pub fn mouse_click(button: &str) {
    let (down, up) = match button {
        "right" => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP),
        _ => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP),
    };
    let inputs = [
        INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx: 0,
                    dy: 0,
                    mouseData: 0,
                    dwFlags: down,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
        INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT {
                    dx: 0,
                    dy: 0,
                    mouseData: 0,
                    dwFlags: up,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        },
    ];
    unsafe {
        SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

pub fn mouse_scroll(delta: i32) {
    let input = [INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: 0,
                dy: 0,
                mouseData: delta as u32,
                dwFlags: MOUSEEVENTF_WHEEL,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }];
    unsafe {
        SendInput(&input, std::mem::size_of::<INPUT>() as i32);
    }
}

/// Devuelve el título de la ventana raíz en primer plano (subiendo por `GA_ROOT` desde hijos WebView2).
pub fn foreground_window_title() -> String {
    unsafe {
        let hwnd: HWND = GetForegroundWindow();
        if hwnd.0.is_null() {
            return String::new();
        }
        let root = GetAncestor(hwnd, GA_ROOT);
        let target = if root.0.is_null() { hwnd } else { root };
        let mut buf = [0u16; 256];
        let len = GetWindowTextW(target, &mut buf);
        String::from_utf16_lossy(&buf[..len as usize])
    }
}

/// Reliably checks whether WinTV's main window owns the Win32 foreground focus,
/// even when inner WebView2 child HWNDs (`Chrome_WidgetWin_1`) hold keyboard focus.
pub fn is_wintv_focused(app: &AppHandle) -> bool {
    unsafe {
        let fg = GetForegroundWindow();
        if !fg.0.is_null() {
            let root = GetAncestor(fg, GA_ROOT);
            let target = if root.0.is_null() { fg } else { root };
            let mut pid: u32 = 0;
            GetWindowThreadProcessId(target, Some(&mut pid));
            if pid == std::process::id() {
                if let Some(main_win) = app.get_webview_window("main") {
                    if let Ok(main_hwnd) = main_win.hwnd() {
                        return main_hwnd.0 == target.0;
                    }
                }
                return foreground_window_title() == "WinTV";
            }
        }
    }
    false
}

/// Devuelve el label `"tv-..."` si el foco actual pertenece a una ventana WebView de streaming.
pub fn is_tv_child_foreground(app: &AppHandle) -> Option<String> {
    unsafe {
        let fg = GetForegroundWindow();
        if !fg.0.is_null() {
            let root = GetAncestor(fg, GA_ROOT);
            let target = if root.0.is_null() { fg } else { root };
            for (label, win) in app.webview_windows() {
                if label.starts_with("tv-") {
                    if let Ok(h) = win.hwnd() {
                        if h.0 == target.0 {
                            return Some(label);
                        }
                    }
                }
            }
        }
    }
    None
}

/// Cierra reproductores WebView temporales y trae la ventana principal `"main"` al frente.
pub fn bring_wintv_to_front(app: &AppHandle) {
    crate::streaming::close_all_tv_webviews(app);
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
        if let Ok(hwnd) = win.hwnd() {
            unsafe {
                let _ = ShowWindow(HWND(hwnd.0 as _), SW_RESTORE);
                let _ = SetForegroundWindow(HWND(hwnd.0 as _));
            }
        }
    }
}

/// Minimiza la ventana principal `"main"` hacia la barra de tareas de Windows.
pub fn minimize_wintv(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        if let Ok(hwnd) = win.hwnd() {
            unsafe {
                let _ = ShowWindow(HWND(hwnd.0 as _), SW_MINIMIZE);
            }
        }
        let _ = win.minimize();
    }
}

/// Alterna pantalla completa sin bordes y modo ventana movible centrada para `label`.
pub fn toggle_window_fullscreen(app: &AppHandle, label: &str) -> Result<bool, String> {
    let win = app
        .get_webview_window(label)
        .ok_or_else(|| format!("Ventana {} no encontrada", label))?;
    let current = win.is_fullscreen().map_err(|e| e.to_string())?;
    let next = !current;
    if next {
        let _ = win.set_decorations(false);
        win.set_fullscreen(true).map_err(|e| e.to_string())?;
    } else {
        win.set_fullscreen(false).map_err(|e| e.to_string())?;
        let _ = win.set_decorations(true);
        if let Ok(Some(mon)) = win.current_monitor() {
            let pos = mon.position();
            let size = mon.size();
            let w = (size.width as i32).min(1280) as u32;
            let h = (size.height as i32).min(760) as u32;
            let x = pos.x + ((size.width as i32 - w as i32) / 2);
            let y = pos.y + ((size.height as i32 - h as i32) / 2);
            let _ = win.set_size(PhysicalSize::new(w, h));
            let _ = win.set_position(PhysicalPosition::new(x, y));
        }
    }
    let _ = win.set_focus();
    Ok(next)
}

/// Mueve la ventana principal al siguiente monitor conectado conservando su modo de pantalla.
pub fn move_wintv_next_monitor(app: &AppHandle) -> Result<String, String> {
    let win = app
        .get_webview_window("main")
        .ok_or("Ventana principal no encontrada")?;
    let monitors = win.available_monitors().map_err(|e| e.to_string())?;
    if monitors.len() < 2 {
        return Ok("Solo hay 1 pantalla conectada.".into());
    }
    let current = win.current_monitor().map_err(|e| e.to_string())?;
    let cur_idx = current
        .as_ref()
        .and_then(|c| monitors.iter().position(|m| m.name() == c.name()))
        .unwrap_or(0);
    let target = &monitors[(cur_idx + 1) % monitors.len()];

    let was_fs = win.is_fullscreen().unwrap_or(false);
    if was_fs {
        let _ = win.set_fullscreen(false);
    }
    let pos = target.position();
    let size = target.size();
    if was_fs {
        let _ = win.set_position(PhysicalPosition::new(pos.x, pos.y));
        let _ = win.set_fullscreen(true);
    } else {
        let w = (size.width as i32).min(1280) as u32;
        let h = (size.height as i32).min(760) as u32;
        let x = pos.x + ((size.width as i32 - w as i32) / 2);
        let y = pos.y + ((size.height as i32 - h as i32) / 2);
        let _ = win.set_position(PhysicalPosition::new(x, y));
        let _ = win.set_size(PhysicalSize::new(w, h));
    }
    let _ = win.set_focus();
    Ok("WinTV movido a la otra pantalla.".into())
}

fn stick_norm_i16(val: i16, deadzone: i16) -> f32 {
    let v = val as i32;
    let dz = deadzone as i32;
    if v.abs() <= dz {
        0.0
    } else {
        let sign = if v > 0 { 1.0 } else { -1.0 };
        sign * ((v.abs() - dz) as f32 / (32767 - dz) as f32)
    }
}

fn axis_norm_u32(val: u32, deadzone: f32) -> f32 {
    let norm = (val as f32 - 32767.5) / 32767.5;
    if norm.abs() < deadzone {
        0.0
    } else {
        let sign = if norm > 0.0 { 1.0 } else { -1.0 };
        sign * ((norm.abs() - deadzone) / (1.0 - deadzone)).min(1.0)
    }
}

fn pov_to_dir(pov: u32) -> Option<&'static str> {
    if pov >= 36000 {
        return None;
    }
    if pov <= 4500 || pov >= 31500 {
        Some("up")
    } else if pov > 4500 && pov < 13500 {
        Some("right")
    } else if pov >= 13500 && pov <= 22500 {
        Some("down")
    } else {
        Some("left")
    }
}

struct NormalizedPad {
    ok: bool,
    back: bool,
    menu: bool,
    x_btn: bool,
    tab_left: bool,
    tab_right: bool,
    share_btn: bool,
    options_btn: bool,
    home_combo: bool,
    air_toggle_combo: bool,
    lt: bool,
    rt: bool,
    dir: Option<&'static str>,
    ly: f32,
    rx: f32,
    ry: f32,
}

/// Lee mandos HID vía WinMM (`joyGetPosEx`) para cubrir PlayStation, Switch Pro, 8BitDo y genéricos.
///
/// Cuando hay un mando Xbox XInput activo, omite el Vendor ID `0x045E` en WinMM para evitar
/// doble lectura del mismo dispositivo.
fn poll_winmm_pad(skip_microsoft: bool) -> Option<(u32, String, String, NormalizedPad)> {
    let num = unsafe { joyGetNumDevs() };
    let mut total_hid: u32 = 0;
    let mut best: Option<(String, String, NormalizedPad)> = None;

    for id in 0..num.min(16) {
        let mut info = JOYINFOEX {
            dwSize: std::mem::size_of::<JOYINFOEX>() as u32,
            dwFlags: JOY_RETURNALL,
            ..Default::default()
        };
        if unsafe { joyGetPosEx(id, &mut info) } != JOYERR_NOERROR {
            continue;
        }
        let mut caps = JOYCAPSW::default();
        let (mid, pid) = if unsafe {
            joyGetDevCapsW(id as usize, &mut caps, std::mem::size_of::<JOYCAPSW>() as u32)
        } == JOYERR_NOERROR
        {
            (caps.wMid, caps.wPid)
        } else {
            (0, 0)
        };

        if skip_microsoft && mid == 0x045E {
            continue;
        }

        total_hid += 1;
        if best.is_some() {
            continue;
        }

        let b = info.dwButtons;
        let is_sony = mid == 0x054C;
        let is_nintendo = mid == 0x057E;
        let (name, kind) = if is_sony {
            match pid {
                0x05C4 | 0x09CC => ("PlayStation 4 (DualShock 4)".to_string(), "playstation".to_string()),
                0x0CE6 | 0x0DF2 => ("PlayStation 5 (DualSense)".to_string(), "playstation".to_string()),
                _ => ("PlayStation Controller".to_string(), "playstation".to_string()),
            }
        } else if mid == 0x045E {
            ("Xbox Controller (HID)".to_string(), "xbox".to_string())
        } else if is_nintendo {
            ("Nintendo Switch Pro".to_string(), "generic".to_string())
        } else if mid == 0x2DC8 {
            ("8BitDo Controller".to_string(), "xbox".to_string())
        } else if mid == 0x046D {
            ("Logitech Gamepad".to_string(), "generic".to_string())
        } else if mid == 0x1532 {
            ("Razer Controller".to_string(), "xbox".to_string())
        } else {
            ("Mando HID USB/BT".to_string(), "generic".to_string())
        };

        let lx = axis_norm_u32(info.dwXpos, 0.28);
        let ly = -axis_norm_u32(info.dwYpos, 0.28);
        let rx = axis_norm_u32(info.dwZpos, 0.20);
        let ry = -axis_norm_u32(info.dwRpos, 0.20);

        let mut dir = pov_to_dir(info.dwPOV);
        if dir.is_none() {
            if ly > 0.55 {
                dir = Some("up");
            } else if ly < -0.55 {
                dir = Some("down");
            } else if lx < -0.55 {
                dir = Some("left");
            } else if lx > 0.55 {
                dir = Some("right");
            }
        }

        let pad = if is_sony {
            let share = b & (1 << 8) != 0;
            let options = b & (1 << 9) != 0;
            let ps_btn = b & (1 << 12) != 0;
            let touchpad = b & (1 << 13) != 0;
            let l1 = b & (1 << 4) != 0;
            let r1 = b & (1 << 5) != 0;
            NormalizedPad {
                ok: b & (1 << 1) != 0,
                back: b & (1 << 2) != 0,
                menu: b & (1 << 3) != 0,
                x_btn: b & (1 << 0) != 0,
                tab_left: l1,
                tab_right: r1,
                share_btn: share,
                options_btn: options,
                home_combo: ps_btn || (share && options),
                air_toggle_combo: touchpad || (l1 && r1 && share),
                lt: b & (1 << 6) != 0,
                rt: b & (1 << 7) != 0,
                dir,
                ly,
                rx,
                ry,
            }
        } else {
            let l1 = b & (1 << 4) != 0;
            let r1 = b & (1 << 5) != 0;
            let back = b & (1 << 6) != 0;
            let start = b & (1 << 7) != 0;
            NormalizedPad {
                ok: b & (1 << 0) != 0,
                back: b & (1 << 1) != 0,
                menu: b & (1 << 3) != 0,
                x_btn: b & (1 << 2) != 0,
                tab_left: l1,
                tab_right: r1,
                share_btn: back,
                options_btn: start,
                home_combo: back && start,
                air_toggle_combo: l1 && r1 && back,
                lt: b & (1 << 8) != 0,
                rt: b & (1 << 9) != 0,
                dir,
                ly,
                rx,
                ry,
            }
        };

        best = Some((name, kind, pad));
    }

    best.map(|(name, kind, pad)| (total_hid, name, kind, pad))
}

/// Inicia el hilo en segundo plano (60 Hz) que lee `F11` global, XInput y HID.
///
/// Enruta los botones del mando según la ventana activa:
/// - Modo Air-Mouse: mueve el cursor y hace clic/scroll usando `air_mouse_speed`.
/// - WinTV Hub: emite eventos `"remote-nav"` hacia la navegación espacial del WebView.
/// - Android TV: envía `input keyevent` por el pipe ADB persistente en menos de 10 ms.
/// - Streaming WebView: inyecta teclas estándar hacia YouTube TV u otros reproductores.
pub fn start_gamepad_loop(app: AppHandle, state: InputState, config: Arc<Mutex<WinTvConfig>>) {
    std::thread::spawn(move || {
        let mut prev_ok = false;
        let mut prev_back = false;
        let mut prev_menu = false;
        let mut prev_x = false;
        let mut prev_tl = false;
        let mut prev_tr = false;
        let mut prev_share = false;
        let mut prev_options = false;
        let mut prev_lt = false;
        let mut prev_rt = false;
        let mut prev_f11 = false;

        let mut last_dir = Instant::now();
        let mut last_dir_key: Option<&'static str> = None;
        let mut last_home = Instant::now() - Duration::from_secs(5);
        let mut last_air_toggle = Instant::now() - Duration::from_secs(5);
        let mut prev_sig: (u32, String, String) = (99, String::new(), String::new());

        loop {
            // Actualizar caché atómica de ventana Android TV en primer plano para hooks LL no bloqueantes
            if let Some((l, t, r, b)) = android_tv::foreground_emulator_client_rect() {
                ANDROID_RECT_L.store(l, Ordering::Relaxed);
                ANDROID_RECT_T.store(t, Ordering::Relaxed);
                ANDROID_RECT_R.store(r, Ordering::Relaxed);
                ANDROID_RECT_B.store(b, Ordering::Relaxed);
                ANDROID_FG_ACTIVE.store(true, Ordering::Relaxed);
            } else {
                ANDROID_FG_ACTIVE.store(false, Ordering::Relaxed);
            }

            // Global F11 hotkey detection for Android TV, Streaming WebView, or WinTV
            let f11_down = unsafe { (GetAsyncKeyState(VK_F11.0 as i32) as u16 & 0x8000) != 0 };
            if f11_down && !prev_f11 {
                if android_tv::is_emulator_foreground() {
                    let _ = android_tv::toggle_emulator_fullscreen();
                } else if let Some(tv_label) = is_tv_child_foreground(&app) {
                    let _ = toggle_window_fullscreen(&app, &tv_label);
                } else if is_wintv_focused(&app) {
                    let _ = toggle_window_fullscreen(&app, "main");
                }
            }
            prev_f11 = f11_down;

            // 1. Poll XInput (Xbox)
            let mut x_count: u32 = 0;
            let mut x_pad: Option<NormalizedPad> = None;

            for idx in 0..4u32 {
                let mut xstate = XINPUT_STATE::default();
                let res = unsafe { XInputGetState(idx, &mut xstate) };
                if res == 0 {
                    x_count += 1;
                    if x_pad.is_none() {
                        let gp = xstate.Gamepad;
                        let b = gp.wButtons.0;
                        let ly = stick_norm_i16(gp.sThumbLY, 6500);
                        let rx = stick_norm_i16(gp.sThumbRX, 6500);
                        let ry = stick_norm_i16(gp.sThumbRY, 6500);

                        let mut dir = None;
                        if b & XINPUT_GAMEPAD_DPAD_UP.0 != 0 || gp.sThumbLY > 18000 {
                            dir = Some("up");
                        } else if b & XINPUT_GAMEPAD_DPAD_DOWN.0 != 0 || gp.sThumbLY < -18000 {
                            dir = Some("down");
                        } else if b & XINPUT_GAMEPAD_DPAD_LEFT.0 != 0 || gp.sThumbLX < -18000 {
                            dir = Some("left");
                        } else if b & XINPUT_GAMEPAD_DPAD_RIGHT.0 != 0 || gp.sThumbLX > 18000 {
                            dir = Some("right");
                        }

                        let back_m = b & XINPUT_GAMEPAD_BACK.0 != 0;
                        let start_m = b & XINPUT_GAMEPAD_START.0 != 0;
                        let lb_m = b & XINPUT_GAMEPAD_LEFT_SHOULDER.0 != 0;
                        let rb_m = b & XINPUT_GAMEPAD_RIGHT_SHOULDER.0 != 0;

                        x_pad = Some(NormalizedPad {
                            ok: b & XINPUT_GAMEPAD_A.0 != 0,
                            back: b & XINPUT_GAMEPAD_B.0 != 0,
                            menu: b & XINPUT_GAMEPAD_Y.0 != 0,
                            x_btn: b & XINPUT_GAMEPAD_X.0 != 0,
                            tab_left: lb_m,
                            tab_right: rb_m,
                            share_btn: back_m,
                            options_btn: start_m,
                            home_combo: back_m && start_m,
                            air_toggle_combo: lb_m && rb_m && back_m,
                            lt: gp.bLeftTrigger > 120,
                            rt: gp.bRightTrigger > 120,
                            dir,
                            ly,
                            rx,
                            ry,
                        });
                    }
                }
            }

            // 2. Poll WinMM HID (PS4 DualShock 4, DualSense, generic USB/BT gamepads)
            let hid_res = poll_winmm_pad(x_count > 0);
            let (total_count, gp_name, gp_kind, active_pad) = if let Some(xp) = x_pad {
                let hid_extra = hid_res.as_ref().map(|(c, _, _, _)| *c).unwrap_or(0);
                (
                    x_count + hid_extra,
                    Some("Xbox Controller".to_string()),
                    "xbox".to_string(),
                    Some(xp),
                )
            } else if let Some((h_count, h_name, h_kind, h_pad)) = hid_res {
                (h_count, Some(h_name), h_kind, Some(h_pad))
            } else {
                (0, None, "none".to_string(), None)
            };

            let sig = (
                total_count,
                gp_name.clone().unwrap_or_default(),
                gp_kind.clone(),
            );
            if sig != prev_sig {
                prev_sig = sig;
                state.gamepad_count.store(total_count, Ordering::Relaxed);
                *state.gamepad_name.lock().unwrap() = gp_name.clone();
                *state.gamepad_kind.lock().unwrap() = gp_kind.clone();
                let _ = app.emit("gamepad-status", total_count);
                let _ = app.emit(
                    "gamepad-info",
                    GamepadInfo {
                        count: total_count,
                        name: gp_name,
                        kind: gp_kind,
                    },
                );
            }

            if let Some(pad) = active_pad {
                if pad.home_combo && last_home.elapsed() > Duration::from_millis(800) {
                    last_home = Instant::now();
                    bring_wintv_to_front(&app);
                    let _ = app.emit("remote-nav", "home");
                }

                if pad.air_toggle_combo && last_air_toggle.elapsed() > Duration::from_millis(750) {
                    last_air_toggle = Instant::now();
                    let next = !state.air_mouse.load(Ordering::Relaxed);
                    state.air_mouse.store(next, Ordering::Relaxed);
                    let _ = app.emit("air-mouse-status", next);
                }

                let just_ok = pad.ok && !prev_ok;
                let just_back = pad.back && !prev_back;
                let just_menu = pad.menu && !prev_menu;
                let just_x = pad.x_btn && !prev_x;
                let just_tl = pad.tab_left && !prev_tl;
                let just_tr = pad.tab_right && !prev_tr;
                let just_share = pad.share_btn && !prev_share;
                let just_options = pad.options_btn && !prev_options;
                let just_lt = pad.lt && !prev_lt;
                let just_rt = pad.rt && !prev_rt;

                let air_on = state.air_mouse.load(Ordering::Relaxed);

                if air_on {
                    let speed = config
                        .lock()
                        .map(|c| c.air_mouse_speed.clamp(4.0, 36.0))
                        .unwrap_or(14.0);
                    if pad.rx != 0.0 || pad.ry != 0.0 {
                        move_mouse_rel((pad.rx * speed) as i32, (-pad.ry * speed) as i32);
                    }
                    if pad.ly != 0.0 {
                        mouse_scroll((pad.ly * 45.0) as i32);
                    }
                    if just_rt || just_ok {
                        mouse_click("left");
                    }
                    if just_lt || just_x {
                        mouse_click("right");
                    }
                } else if is_wintv_focused(&app) {
                    if just_ok {
                        let _ = app.emit("remote-nav", "ok");
                    }
                    if just_back {
                        let _ = app.emit("remote-nav", "back");
                    }
                    if just_menu {
                        let _ = app.emit("remote-nav", "menu");
                    }
                    if just_x {
                        let _ = app.emit("remote-nav", "favorite");
                    }
                    if just_tl {
                        let _ = app.emit("remote-nav", "tab_left");
                    }
                    if just_tr {
                        let _ = app.emit("remote-nav", "tab_right");
                    }
                    if just_lt {
                        send_key_action("vol_down");
                    }
                    if just_rt {
                        send_key_action("vol_up");
                    }
                    if just_options && !pad.share_btn {
                        let _ = toggle_window_fullscreen(&app, "main");
                    }

                    match pad.dir {
                        Some(d) => {
                            let repeat_ms = if last_dir_key == Some(d) { 160 } else { 0 };
                            if last_dir_key != Some(d)
                                || last_dir.elapsed() >= Duration::from_millis(repeat_ms)
                            {
                                last_dir = Instant::now();
                                last_dir_key = Some(d);
                                let _ = app.emit("remote-nav", d);
                            }
                        }
                        None => last_dir_key = None,
                    }
                } else if android_tv::is_emulator_foreground() {
                    let sdk_ov = config.lock().unwrap().android_sdk_override.clone();
                    if just_ok {
                        android_tv::send_key(sdk_ov.as_deref(), "ok");
                    }
                    if just_back {
                        android_tv::send_key(sdk_ov.as_deref(), "back");
                    }
                    if just_menu {
                        android_tv::send_key(sdk_ov.as_deref(), "search");
                    }
                    if just_x {
                        android_tv::send_key(sdk_ov.as_deref(), "menu");
                    }
                    if just_tl {
                        android_tv::send_key(sdk_ov.as_deref(), "rewind");
                    }
                    if just_tr {
                        android_tv::send_key(sdk_ov.as_deref(), "fast_forward");
                    }
                    if just_lt {
                        send_key_action("vol_down");
                    }
                    if just_rt {
                        send_key_action("vol_up");
                    }
                    if just_options && !pad.share_btn {
                        android_tv::send_key(sdk_ov.as_deref(), "play_pause");
                    }
                    if just_share && !pad.options_btn {
                        android_tv::send_key(sdk_ov.as_deref(), "android_home");
                    }

                    if let Some(d) = pad.dir {
                        if last_dir_key != Some(d)
                            || last_dir.elapsed() >= Duration::from_millis(165)
                        {
                            last_dir = Instant::now();
                            last_dir_key = Some(d);
                            android_tv::send_key(sdk_ov.as_deref(), d);
                        }
                    } else {
                        last_dir_key = None;
                    }
                } else if is_tv_child_foreground(&app).is_some() {
                    if just_ok {
                        send_key_action("ok");
                    }
                    if just_back {
                        send_key_action("back");
                    }
                    if just_options {
                        send_key_action("play_pause");
                    }
                    if let Some(d) = pad.dir {
                        if last_dir_key != Some(d)
                            || last_dir.elapsed() >= Duration::from_millis(175)
                        {
                            last_dir = Instant::now();
                            last_dir_key = Some(d);
                            send_key_action(d);
                        }
                    } else {
                        last_dir_key = None;
                    }
                }

                prev_ok = pad.ok;
                prev_back = pad.back;
                prev_menu = pad.menu;
                prev_x = pad.x_btn;
                prev_tl = pad.tab_left;
                prev_tr = pad.tab_right;
                prev_share = pad.share_btn;
                prev_options = pad.options_btn;
                prev_lt = pad.lt;
                prev_rt = pad.rt;
            }

            std::thread::sleep(Duration::from_millis(16));
        }
    });
}

// ============================================================================
// Puente nativo Win32 de Teclado y Ratón para Android TV (WH_MOUSE_LL / WH_KEYBOARD_LL)
// ============================================================================

enum AndroidInputCmd {
    Key(&'static str),
    MouseTap(i32, i32),
    MouseSwipe(i32, i32, i32, i32, u32),
    BringWinTvFront,
}

static ANDROID_FG_ACTIVE: AtomicBool = AtomicBool::new(false);
static ANDROID_RECT_L: AtomicI32 = AtomicI32::new(0);
static ANDROID_RECT_T: AtomicI32 = AtomicI32::new(0);
static ANDROID_RECT_R: AtomicI32 = AtomicI32::new(0);
static ANDROID_RECT_B: AtomicI32 = AtomicI32::new(0);

static LBTN_SWALLOWED: AtomicBool = AtomicBool::new(false);
static LBTN_DOWN_X: AtomicI32 = AtomicI32::new(0);
static LBTN_DOWN_Y: AtomicI32 = AtomicI32::new(0);
static RBTN_SWALLOWED: AtomicBool = AtomicBool::new(false);
static MBTN_SWALLOWED: AtomicBool = AtomicBool::new(false);
static XBTN_SWALLOWED: AtomicBool = AtomicBool::new(false);
static LAST_WHEEL_MS: AtomicU64 = AtomicU64::new(0);

const FALSE_ATOMIC: AtomicBool = AtomicBool::new(false);
static SWALLOWED_VKS: [AtomicBool; 256] = [FALSE_ATOMIC; 256];

static ANDROID_INPUT_TX: OnceLock<mpsc::SyncSender<AndroidInputCmd>> = OnceLock::new();

fn epoch_ms_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn is_point_inside_android_client(x: i32, y: i32) -> bool {
    let l = ANDROID_RECT_L.load(Ordering::Relaxed);
    let t = ANDROID_RECT_T.load(Ordering::Relaxed);
    let r = ANDROID_RECT_R.load(Ordering::Relaxed);
    let b = ANDROID_RECT_B.load(Ordering::Relaxed);
    x >= l && x < r && y >= t && y < b
}

fn map_screen_to_android(sx: i32, sy: i32) -> (i32, i32) {
    let l = ANDROID_RECT_L.load(Ordering::Relaxed);
    let t = ANDROID_RECT_T.load(Ordering::Relaxed);
    let r = ANDROID_RECT_R.load(Ordering::Relaxed);
    let b = ANDROID_RECT_B.load(Ordering::Relaxed);
    android_tv::map_client_point_to_android(sx - l, sy - t, r - l, b - t)
}

fn dispatch_android_cmd(cmd: AndroidInputCmd) {
    if let Some(tx) = ANDROID_INPUT_TX.get() {
        let _ = tx.try_send(cmd);
    }
}

/// Callback global `WH_MOUSE_LL`: traduce clics, botones laterales, rueda y arrastres sobre Android TV sin bloquear el sistema.
unsafe extern "system" fn low_level_mouse_proc(
    n_code: i32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    if n_code >= 0 {
        let msg = w_param.0 as u32;
        let ms = *(l_param.0 as *const MSLLHOOKSTRUCT);
        let fg = ANDROID_FG_ACTIVE.load(Ordering::Relaxed);
        let inside = fg && is_point_inside_android_client(ms.pt.x, ms.pt.y);

        match msg {
            WM_LBUTTONDOWN if inside => {
                LBTN_SWALLOWED.store(true, Ordering::Relaxed);
                LBTN_DOWN_X.store(ms.pt.x, Ordering::Relaxed);
                LBTN_DOWN_Y.store(ms.pt.y, Ordering::Relaxed);
                return LRESULT(1);
            }
            WM_LBUTTONUP if LBTN_SWALLOWED.swap(false, Ordering::Relaxed) => {
                let dx0 = LBTN_DOWN_X.load(Ordering::Relaxed);
                let dy0 = LBTN_DOWN_Y.load(Ordering::Relaxed);
                let (ax1, ay1) = map_screen_to_android(dx0, dy0);
                let (ax2, ay2) = map_screen_to_android(ms.pt.x, ms.pt.y);
                let dist_sq = (ms.pt.x - dx0).pow(2) + (ms.pt.y - dy0).pow(2);
                if dist_sq <= 14 * 14 {
                    dispatch_android_cmd(AndroidInputCmd::MouseTap(ax2, ay2));
                } else {
                    dispatch_android_cmd(AndroidInputCmd::MouseSwipe(ax1, ay1, ax2, ay2, 220));
                }
                return LRESULT(1);
            }
            WM_RBUTTONDOWN if inside => {
                RBTN_SWALLOWED.store(true, Ordering::Relaxed);
                return LRESULT(1);
            }
            WM_RBUTTONUP if RBTN_SWALLOWED.swap(false, Ordering::Relaxed) => {
                dispatch_android_cmd(AndroidInputCmd::Key("back"));
                return LRESULT(1);
            }
            WM_MBUTTONDOWN if inside => {
                MBTN_SWALLOWED.store(true, Ordering::Relaxed);
                return LRESULT(1);
            }
            WM_MBUTTONUP if MBTN_SWALLOWED.swap(false, Ordering::Relaxed) => {
                dispatch_android_cmd(AndroidInputCmd::Key("android_home"));
                return LRESULT(1);
            }
            WM_XBUTTONDOWN if inside => {
                XBTN_SWALLOWED.store(true, Ordering::Relaxed);
                return LRESULT(1);
            }
            WM_XBUTTONUP if XBTN_SWALLOWED.swap(false, Ordering::Relaxed) => {
                let xbtn = ((ms.mouseData >> 16) & 0xFFFF) as u16;
                if xbtn == 1 {
                    dispatch_android_cmd(AndroidInputCmd::Key("back"));
                } else if xbtn == 2 {
                    dispatch_android_cmd(AndroidInputCmd::Key("fast_forward"));
                }
                return LRESULT(1);
            }
            WM_MOUSEWHEEL | WM_MOUSEHWHEEL if inside => {
                let delta = ((ms.mouseData >> 16) & 0xFFFF) as i16;
                if delta != 0 {
                    let now = epoch_ms_now();
                    let prev = LAST_WHEEL_MS.load(Ordering::Relaxed);
                    if now.saturating_sub(prev) >= 85 {
                        LAST_WHEEL_MS.store(now, Ordering::Relaxed);
                        let shift_down = (GetAsyncKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0;
                        let key = if msg == WM_MOUSEHWHEEL || shift_down {
                            if delta > 0 { "right" } else { "left" }
                        } else if delta > 0 {
                            "up"
                        } else {
                            "down"
                        };
                        dispatch_android_cmd(AndroidInputCmd::Key(key));
                    }
                }
                return LRESULT(1);
            }
            _ => {}
        }
    }
    CallNextHookEx(HHOOK::default(), n_code, w_param, l_param)
}

/// Callback global `WH_KEYBOARD_LL`: agrega atajos rápidos de TV (Esc/Alt+Flechas/Home/Buscar/Play/F12) respetando escritura libre y `Alt+F4`.
unsafe extern "system" fn low_level_keyboard_proc(
    n_code: i32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    if n_code >= 0 {
        let msg = w_param.0 as u32;
        let kb = *(l_param.0 as *const KBDLLHOOKSTRUCT);
        let vk = kb.vkCode as usize;

        if msg == WM_KEYUP || msg == WM_SYSKEYUP {
            if vk < 256 && SWALLOWED_VKS[vk].swap(false, Ordering::Relaxed) {
                return LRESULT(1);
            }
            return CallNextHookEx(HHOOK::default(), n_code, w_param, l_param);
        }

        if ANDROID_FG_ACTIVE.load(Ordering::Relaxed)
            && (msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN)
        {
            let alt_down = (GetAsyncKeyState(VK_MENU.0 as i32) as u16 & 0x8000) != 0;
            let ctrl_down = (GetAsyncKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0;

            let cmd: Option<AndroidInputCmd> = if kb.vkCode == VK_ESCAPE.0 as u32
                || kb.vkCode == VK_BROWSER_BACK.0 as u32
                || (alt_down && kb.vkCode == VK_LEFT.0 as u32)
            {
                Some(AndroidInputCmd::Key("back"))
            } else if kb.vkCode == VK_BROWSER_FORWARD.0 as u32
                || (alt_down && kb.vkCode == VK_RIGHT.0 as u32)
                || kb.vkCode == VK_NEXT.0 as u32
                || (ctrl_down && kb.vkCode == VK_RIGHT.0 as u32)
            {
                Some(AndroidInputCmd::Key("fast_forward"))
            } else if kb.vkCode == VK_PRIOR.0 as u32
                || (ctrl_down && kb.vkCode == VK_LEFT.0 as u32)
            {
                Some(AndroidInputCmd::Key("rewind"))
            } else if kb.vkCode == VK_BROWSER_HOME.0 as u32
                || kb.vkCode == VK_F2.0 as u32
                || (alt_down && kb.vkCode == VK_HOME.0 as u32)
            {
                Some(AndroidInputCmd::Key("android_home"))
            } else if kb.vkCode == VK_F3.0 as u32 || (ctrl_down && kb.vkCode == 0x46) {
                Some(AndroidInputCmd::Key("search"))
            } else if kb.vkCode == VK_APPS.0 as u32
                || (!alt_down && kb.vkCode == VK_F4.0 as u32)
            {
                Some(AndroidInputCmd::Key("menu"))
            } else if kb.vkCode == VK_MEDIA_PLAY_PAUSE.0 as u32
                || (ctrl_down && kb.vkCode == VK_SPACE.0 as u32)
            {
                Some(AndroidInputCmd::Key("play_pause"))
            } else if kb.vkCode == VK_MEDIA_NEXT_TRACK.0 as u32 {
                Some(AndroidInputCmd::Key("next_track"))
            } else if kb.vkCode == VK_MEDIA_PREV_TRACK.0 as u32 {
                Some(AndroidInputCmd::Key("prev_track"))
            } else if kb.vkCode == VK_F12.0 as u32 {
                Some(AndroidInputCmd::BringWinTvFront)
            } else {
                None
            };

            if let Some(c) = cmd {
                if vk < 256 {
                    SWALLOWED_VKS[vk].store(true, Ordering::Relaxed);
                }
                dispatch_android_cmd(c);
                return LRESULT(1);
            }
        }
    }
    CallNextHookEx(HHOOK::default(), n_code, w_param, l_param)
}

/// Inicia el trabajador ADB asíncrono y los hooks Win32 (`WH_MOUSE_LL` / `WH_KEYBOARD_LL`) para controlar Android TV con ratón y teclado.
pub fn start_android_input_bridge(app: AppHandle, config: Arc<Mutex<WinTvConfig>>) {
    let (tx, rx) = mpsc::sync_channel::<AndroidInputCmd>(64);
    let _ = ANDROID_INPUT_TX.set(tx);

    // Hilo trabajador separado: ejecuta comandos ADB sin bloquear jamás el hilo de hooks de Windows
    std::thread::spawn(move || {
        while let Ok(cmd) = rx.recv() {
            let sdk_ov = config.lock().unwrap().android_sdk_override.clone();
            match cmd {
                AndroidInputCmd::Key(k) => android_tv::send_key(sdk_ov.as_deref(), k),
                AndroidInputCmd::MouseTap(x, y) => {
                    android_tv::send_mouse_tap(sdk_ov.as_deref(), x, y)
                }
                AndroidInputCmd::MouseSwipe(x1, y1, x2, y2, dur) => {
                    android_tv::send_mouse_swipe(sdk_ov.as_deref(), x1, y1, x2, y2, dur)
                }
                AndroidInputCmd::BringWinTvFront => {
                    bring_wintv_to_front(&app);
                    let _ = app.emit("remote-nav", "home");
                }
            }
        }
    });

    // Hilo dedicado con cola de mensajes Windows (GetMessageW) exigida por hooks *_LL
    std::thread::spawn(move || unsafe {
        let _mouse_hook = SetWindowsHookExW(
            WH_MOUSE_LL,
            Some(low_level_mouse_proc),
            HMODULE(std::ptr::null_mut()),
            0,
        );
        let _kbd_hook = SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(low_level_keyboard_proc),
            HMODULE(std::ptr::null_mut()),
            0,
        );
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, HWND(std::ptr::null_mut()), 0, 0).as_bool() {}
    });
}
