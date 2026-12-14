# Changelog — WinTV

Todos los cambios relevantes de cada release quedan documentados aquí.

## [v1.4.0] — Audio Directo al 100%, Control Móvil Segmentado y Ajustes TV

### Novedades y correcciones
* **Volumen alto por defecto en Android TV (15/15 sin reinicios a cero):**
  * Eliminada la antigua rutina de calibración que bajaba el volumen de `STREAM_MUSIC` a 0 antes de volver a subirlo.
  * Con el puente **Audio Digital WASAPI** activo sin estática, Android TV arranca directamente al **100% (15/15)** y el botón `100%` / `Volumen Android 100%` sube solo los pasos faltantes y desmutea las sesiones CoreAudio de `emulator` y `scrcpy`.
* **Botón directo de Configuración de Android TV:**
  * Nuevo acceso **`Ajustes TV`** (`android.settings.SETTINGS`) tanto en la pestaña **Android TV** de WinTV como en la app móvil y web remota.
* **Control móvil `WinTV-Remote.apk` v1.4.0 rediseñado y segmentado:**
  * Nueva barra segmentada superior en la pestaña **Control** con dos sub-vistas dedicadas: **`Android TV`** y **`WinTV PC`**.
  * **Control de volumen independiente:** botones propios para **Audio Android TV** (`-`, `Mute`, `+`, `100%`) separados de **Volumen Windows (PC)** (`-`, `Mute`, `+`), evitando mezclar controles.
  * Mismas mejoras reflejadas en el **Web Remote v1.4** (`http://<ip>:8765`).

## [v1.3.0] — Puente de Audio Digital WASAPI (Cero Estática)

### Novedades y correcciones
* **Eliminación definitiva de la estática en Android TV:**
  * Se identificó que `qemu-system-x86_64.exe` del Android Emulator en Windows 11 solo ofrece `winaudio` y `dsound` heredados, provocando interferencias/estática sobre drivers modernos (SteelSeries Sonar / Intel Smart Sound / DACs USB).
  * **Nuevo motor por defecto `Audio Digital WASAPI (scrcpy)`:** WinTV lanza el emulador con `-audio none` (`QEMU_AUDIO_DRV=none`) y captura la mezcla digital PCM directamente desde `AudioFlinger` de Android mediante `scrcpy` sobre SDL3 WASAPI (`--audio-codec=raw --audio-buffer=120` con respaldo automático a Opus).
  * Limpieza automática del proceso de audio al detener Android TV o cerrar WinTV.
  * Instalador integrado en 1 clic (`Instalar Puente WASAPI (scrcpy)`) y estado en vivo en la pestaña **Android TV**.
  * Migración automática desde el perfil anterior `clean_48k` al nuevo `wasapi_digital`.
* **Privacidad en `WinTV-Remote.apk` v1.3.0:** Eliminada IP predeterminada de ejemplo y actualizada a placeholder genérico de LAN.

## [v1.2.1] — Interfaz Responsiva y Calibración 48 kHz

* Barra superior adaptativa en ventanas pequeñas (`< 1380px`) sin recortes en reloj ni botones.
* Desactivación de entrada de micrófono virtual (`hw.audioInput=no`) en AVD, desactivación de clics táctiles (`sound_effects_enabled=0`), selector de motor de audio (`Limpio 48kHz`, `DirectSound`, `HDA Clásico`) y ajuste de volumen seguro `11/15`.

## [v1.2.0] — DualShock 4 Completo, Modo Ventana `F11` y Control TV Box

* Enrutamiento completo de mando PS4 DualShock 4 dentro de WinTV y hacia Android TV por pipe ADB persistente (`<10 ms`), con `Botón PS` -> Volver a WinTV y `Share` -> Home Google TV.
* Calibración de audio Windows CoreAudio + Android `STREAM_MUSIC`.
* Soporte `F11` Ventana / Pantalla Completa, Minimizar y **Mover a otra pantalla** para WinTV y Android TV.
* Rediseño centrado y ampliado de `WinTV-Remote.apk` (vertical y horizontal) con skins **PlayStation**, **Xbox 360** y **Xbox One**, selector de destino (`Auto` / `Android TV` / `WinTV`) y botones físicos de TV Box (`Home TV`, `Recientes`, `WinTV`).

## [v1.1.0] — Android TV Limpio (Sin Barra Lateral) y Mando PS4

* Supresión nativa Win32 de la barra lateral gris del emulador Android al arrancar.
* Soporte inicial para mando PlayStation 4 y mejoras visuales en el cliente móvil.

## [v1.0.0] — Lanzamiento Inicial

* Lanzador Smart TV nativo para Windows en Tauri v2 + Rust + WebView2.
* Descubrimiento automático de juegos Steam / Epic Games / apps locales.
* Integración inicial de Android TV con Google Play Store y control remoto Android vía WebSocket LAN.
