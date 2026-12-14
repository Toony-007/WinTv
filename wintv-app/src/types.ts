/**
 * @file Contratos TypeScript compartidos entre el backend Rust (Tauri) y la UI de WinTV.
 * Mantener estos tipos sincronizados con los structs `#[derive(Serialize)]` de `lib.rs`,
 * `config.rs`, `games.rs` y `android_tv.rs`.
 */

/** Plataforma de streaming web o cliente nativo en la sección Streaming. */
export interface StreamingApp {
  id: string;
  name: string;
  url: string;
  category: string;
  accent: string;
  subtitle: string;
  use_tv_ua: boolean;
  local_exe?: string | null;
}

/** Programa o juego `.exe` añadido manualmente por el usuario. */
export interface CustomApp {
  id: string;
  name: string;
  path: string;
  args?: string | null;
  category: string;
  accent?: string | null;
}

/** Preferencias persistidas del usuario en `%APPDATA%\WinTV\config.json`. */
export interface WinTvConfig {
  remote_port: number;
  fullscreen_on_start: boolean;
  air_mouse_speed: number;
  android_sdk_override?: string | null;
  avd_name: string;
  android_audio_mode: string;
  android_audio_level: number;
  streaming_drm_external: boolean;
  android_gpu_mode: string;
  android_ram_mb: number;
  streaming_apps: StreamingApp[];
  custom_apps: CustomApp[];
  favorites: string[];
}

/** Juego o programa PC descubierto en tiendas o accesos propios. */
export interface PcGame {
  id: string;
  name: string;
  source: "steam" | "epic" | "gog" | "xbox" | "ubisoft" | "custom" | string;
  launch_target: string;
  args?: string | null;
  artwork?: string | null;
  hero_artwork?: string | null;
  accent: string;
}

/** Diagnóstico actual del SDK, AVD, emulador y puente de audio digital WASAPI. */
export interface AndroidStatus {
  sdk_found: boolean;
  sdk_path?: string | null;
  adb_found: boolean;
  emulator_found: boolean;
  avd_name: string;
  avd_exists: boolean;
  running: boolean;
  adb_connected: boolean;
  device_serial?: string | null;
  fullscreen: boolean;
  scrcpy_found: boolean;
  audio_bridge_active: boolean;
}

/** Aplicación instalada dentro del entorno Android TV. */
export interface AndroidApp {
  package: string;
  name: string;
  is_store: boolean;
}

/** Información de red local usada para mostrar el código QR de emparejamiento móvil. */
export interface RemotePairingInfo {
  ip: string;
  all_ips: string[];
  port: number;
  url: string;
  clients_connected: number;
}

/** Resumen de mandos físicos detectados en Windows. */
export interface GamepadInfo {
  count: number;
  name?: string | null;
  kind: "none" | "playstation" | "xbox" | "generic" | string;
}

/** Carga completa inicial devuelta por el comando Tauri `get_dashboard_data`. */
export interface DashboardData {
  version: string;
  config: WinTvConfig;
  games: PcGame[];
  android_status: AndroidStatus;
  android_apps: AndroidApp[];
  pairing: RemotePairingInfo;
  gamepad_count: number;
  gamepad_name?: string | null;
  gamepad_kind: "none" | "playstation" | "xbox" | "generic" | string;
  air_mouse: boolean;
  autostart: boolean;
}

/** Pestañas principales de navegación superior de WinTV. */
export type NavTab = "home" | "games" | "streaming" | "android" | "settings";

/** Metadatos del elemento actualmente enfocado para animar el banner Hero y fondo ambiental. */
export interface FocusedPreview {
  title: string;
  subtitle: string;
  badge: string;
  accent: string;
  artwork?: string | null;
  launchKind?: string;
  launchId?: string;
  favId?: string;
}
