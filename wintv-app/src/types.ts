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

export interface CustomApp {
  id: string;
  name: string;
  path: string;
  args?: string | null;
  category: string;
  accent?: string | null;
}

export interface WinTvConfig {
  remote_port: number;
  fullscreen_on_start: boolean;
  air_mouse_speed: number;
  android_sdk_override?: string | null;
  avd_name: string;
  android_audio_mode: string;
  android_audio_level: number;
  streaming_apps: StreamingApp[];
  custom_apps: CustomApp[];
  favorites: string[];
}

export interface PcGame {
  id: string;
  name: string;
  source: "steam" | "epic" | "custom" | string;
  launch_target: string;
  args?: string | null;
  artwork?: string | null;
  hero_artwork?: string | null;
  accent: string;
}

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

export interface AndroidApp {
  package: string;
  name: string;
  is_store: boolean;
}

export interface RemotePairingInfo {
  ip: string;
  port: number;
  url: string;
  qr_svg: string;
  clients_connected: number;
}

export interface GamepadInfo {
  count: number;
  name?: string | null;
  kind: "none" | "playstation" | "xbox" | "generic" | string;
}

export interface DashboardData {
  version: string;
  config: WinTvConfig;
  games: VecLike<PcGame>;
  android_status: AndroidStatus;
  android_apps: AndroidApp[];
  pairing: RemotePairingInfo;
  gamepad_count: number;
  gamepad_name?: string | null;
  gamepad_kind: "none" | "playstation" | "xbox" | "generic" | string;
  air_mouse: boolean;
}

type VecLike<T> = T[];

export type NavTab = "home" | "games" | "streaming" | "android" | "remote" | "settings";

export interface FocusedPreview {
  title: string;
  subtitle: string;
  badge: string;
  accent: string;
  artwork?: string | null;
  launchKind?: string;
  launchId?: string;
}
