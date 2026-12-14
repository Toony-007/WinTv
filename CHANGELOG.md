# Changelog — WinTV

Todos los cambios relevantes de cada release quedan documentados aquí.

## [v2.3.0] — Audio WASAPI 100 % Invisible, Control Completo Teclado/Mouse en Android TV y README Animado

### Puente de Audio WASAPI sin ventanas ni iconos extra
* **Adiós a la ventana flotante `sdk_google_atv...`:** [android_tv.rs](wintv-app/src-tauri/src/android_tv.rs) ahora ejecuta el puente digital `scrcpy` con `--no-window` (junto con `--no-video --no-control`) y aplica `hide_windows_for_pid` como defensa adicional para versiones heredadas, manteniendo el audio WASAPI sin estática totalmente en segundo plano sin ensuciar la barra de tareas.

### Compatibilidad nativa de Teclado y Ratón dentro de Android TV
* **Hooks Win32 no bloqueantes ([input_win.rs](wintv-app/src-tauri/src/input_win.rs)):**
  * Canal asíncrono `mpsc::sync_channel` (`WH_MOUSE_LL` + `WH_KEYBOARD_LL`) que se activa únicamente cuando la ventana de Android TV está en primer plano y respeta barra de título, bordes, botones de ventana y escritura de texto libre.
  * **Ratón:** clic izquierdo exacto traducido al lienzo `1920×1080` (compensando bandas laterales/superiores en cualquier monitor o ventana), arrastre táctil para carruseles, clic derecho / botón lateral 1 = **Atrás**, botón lateral 2 = **Avanzar (`+10s`)**, clic central = **Home Google TV** y rueda vertical/horizontal para desplazarse.
  * **Teclado:** `Esc` / `Alt+←` = Atrás, `Alt+→` / `AvPág` / `Ctrl+→` = Avanzar, `RePág` / `Ctrl+←` = Retroceder `-10s`, `F2` / `Alt+Inicio` = Home Google TV, `F3` / `Ctrl+F` = Buscar, `F4` / `Apps` = Menú, `F11` = Ventana/Fullscreen, `F12` = Volver a WinTV Hub.
* **Guía rápida en UI:** añadida fila resumen de controles de teclado y ratón en la pestaña **Android TV** de [App.tsx](wintv-app/src/App.tsx).

### README rediseñado y sincronización `v2.3.0`
* Nuevos gráficos SVG animados autocontenidos en [docs/assets/](docs/assets/) ([hero-banner.svg](docs/assets/hero-banner.svg), [ecosystem-flow.svg](docs/assets/ecosystem-flow.svg), [divider-wave.svg](docs/assets/divider-wave.svg)) y renovación completa de [README.md](README.md).
* Actualizadas todas las versiones de escritorio (`v2.3.0`), **Web Remote (`v2.3`)**, branding del instalador NSIS y **`WinTV-Remote-2.3.0.apk`** (`versionCode 10`).

## [v2.2.0] — Instalador Completo con Branding WinTV y Desinstalador Cero Residuos

### Nuevo instalador NSIS profesional (`WinTV-2.2.0-Setup.exe`)
* **Asistente visual completo y transparente ([installer.nsi](wintv-app/src-tauri/packaging/windows/installer.nsi)):**
  * **Identidad visual WinTV (alta nitidez DPI):** nuevos bitmaps RGB de doble resolución ([sidebar-install.bmp](wintv-app/src-tauri/packaging/windows/assets/sidebar-install.bmp), [sidebar-uninstall.bmp](wintv-app/src-tauri/packaging/windows/assets/sidebar-uninstall.bmp), [header-install.bmp](wintv-app/src-tauri/packaging/windows/assets/header-install.bmp), [header-uninstall.bmp](wintv-app/src-tauri/packaging/windows/assets/header-uninstall.bmp)) generados sin impacto alguno en el rendimiento de la app.
  * **Pantalla de Términos de Uso, Transparencia y Licencia MIT obligatoria ([TERMS_AND_LICENSE.txt](wintv-app/src-tauri/packaging/windows/TERMS_AND_LICENSE.txt)):** detalla cada componente que se instala y configura, la política 100 % local sin telemetría y los avisos de licencias de terceros antes de continuar.
  * **Modo por usuario o para todo el equipo (`installMode: "both"`):** permite instalar en `Archivos de programa\WinTV` o en el perfil del usuario actual, con migración automática y limpia desde instalaciones previas `%LOCALAPPDATA%\WinTV` evitando entradas duplicadas en Windows.
  * **Selector interactivo de Componentes con descripciones (`Spanish.nsh` / `English.nsh`):**
    1. `WinTV Desktop 2.2.0 (obligatorio)` + accesos directos en Menú Inicio (`WinTV` y `Desinstalar WinTV`) + metadatos completos (`QuietUninstallString`, `App Paths`).
    2. `Microsoft Edge WebView2 Runtime (automático)` ([webview2-wintv.nsh](wintv-app/src-tauri/packaging/windows/webview2-wintv.nsh)) — verifica y solo instala si falta.
    3. `Regla de red Wi-Fi para Control Celular (TCP 8765)` (marcada por defecto).
    4. `Acceso directo en el Escritorio` (marcado por defecto).
    5. `Iniciar WinTV al encender Windows` (opcional).
    6. `Preparar Android TV + Google Play Store al finalizar` (opcional, mediante los flags CLI `--setup-android` / `--setup-android-only` en [lib.rs](wintv-app/src-tauri/src/lib.rs)).

### Desinstalador completo sin carpetas ni archivos residuales
* **Cierre y desbloqueo garantizado:** detiene limpiamente `wintv.exe` y `scrcpy.exe`, libera el directorio de trabajo actual (`SetOutPath "$TEMP"`) y espera la liberación de handles WebView2 antes de borrar.
* **Eliminación definitiva de `$INSTDIR` y página de limpieza ([uninstall-cleanup.nsh](wintv-app/src-tauri/packaging/windows/pages/uninstall-cleanup.nsh), [reinstall.nsh](wintv-app/src-tauri/packaging/windows/pages/reinstall.nsh)):**
  * Elimina ejecutables, `uninstall.exe` y la carpeta de instalación validada (`RMDir /r "$INSTDIR"` + respaldo `/REBOOTOK`), además de corregir el flujo cuando se desinstala desde el asistente de mantenimiento.
  * Elimina accesos directos de Escritorio/Menú Inicio (tanto en ámbito de equipo como de usuario), regla de Firewall `"WinTV Control Remoto LAN"`, entrada `Run`, `App Paths` y claves de desinstalación.
  * Opción marcada por defecto para borrar por completo `%APPDATA%\WinTV` (`config.json`), caché WebView2 (`%LOCALAPPDATA%\com.wintv.launcher\EBWebView`), restos heredados en `%LOCALAPPDATA%\WinTV` y claves de registro; más opción adicional para borrar `%LOCALAPPDATA%\WinTV-Runtime` (`scrcpy` + Java 17 portátil).

### Sincronización de versión
* Sincronizadas las versiones de escritorio (`v2.2.0`), **Web Remote (`v2.2`)** y **`WinTV-Remote-2.2.0.apk`** (`versionCode 9`).

## [v2.1.0] — Documentación Senior, Instalador Autocontenido y Experiencia Amigable

### Novedades de compatibilidad (sin herramientas dev en el PC)
* **Instalador Windows NSIS autocontenido (`WinTV-2.1.0-Setup.exe`):**
  * Incluye **WebView2 Evergreen Bootstrapper** (`embedBootstrapper`), idiomas Español/Inglés automáticos y hooks en [installer-hooks.nsh](wintv-app/src-tauri/packaging/windows/installer-hooks.nsh) para registrar la regla de Firewall en redes privadas (`TCP 8765`).
  * Los componentes portátiles descargados (**Java 17 JRE Temurin** + **`scrcpy`**) ahora viven en `%LOCALAPPDATA%\WinTV-Runtime\` para sobrevivir intactos ante futuras actualizaciones de WinTV.
  * El asistente de instalación de Android TV funciona ahora en **6 pasos automáticos**: valida virtualización VT-x/SVM, descarga **Temurin JRE 17 portátil** si falta Java 17+, instala Android SDK/Google TV, configura el AVD optimizado e instala el sonido digital WASAPI.
* **APK móvil `WinTV-Remote-2.1.0.apk` universal:**
  * Permisos explícitos `VIBRATE` y `ACCESS_WIFI_STATE`, cámara opcional (`android:required="false"`) para tablets sin cámara, pantalla siempre encendida al usar **Mando Pro** (`setKeepScreenOn`) y manejo nativo del botón **Atrás** de Android (`OnBackPressedCallback`).

### Documentación y experiencia para todo público
* **Documentación profesional completa:** docstrings `//!` / `///` verificados con `cargo doc --no-deps` en los 8 módulos Rust, JSDoc en todos los archivos React/TypeScript de escritorio y móvil, y Javadoc completo en `MainActivity.java`.
* **Interfaz cotidiana y clara:** banner guiado en Inicio si falta Android TV/Sonido Digital, diagnósticos rápidos visuales en Ajustes, opciones técnicas agrupadas bajo **`Opciones avanzadas (audio y rendimiento)`** e historial de últimos 3 PCs en la app móvil con guía en 2 pasos.

## [v2.0.0] — Depuración Estructural, Multi-Tienda PC, Instancia Única y Compatibilidad Ampliada

### Arquitectura, estabilidad y depuración
* **Hilo UI 100% asíncrono:** `get_dashboard_data`, `android_get_status` y todos los comandos ADB pasan a `async fn` + `tokio::task::spawn_blocking`, evitando micro-congelamientos en la interfaz cada 5 segundos.
* **Instancia única nativa (Win32 Mutex):** evita abrir un segundo `WinTV.exe` que entre en conflicto con el puerto LAN `8765`; si ya existe uno abierto, lo restaura y lo trae al frente automáticamente.
* **Cero procesos huérfanos:** `ADB_SHELL_PIPE` ahora controla y cierra limpiamente el proceso hijo `adb shell` al detener Android TV o cerrar WinTV.
* **Limpieza de código redundante:** eliminados `qr_svg` / crate `qrcode` en Rust, lógica duplicada en `lib.rs`, `close_streaming` huérfano, wrapper obsoleto `calibrate_android_audio` y race condition de `setTimeout` en toasts.

### Nuevas capas de compatibilidad
* **Escáner multi-tienda de juegos PC:** además de **Steam** (filtrando Proton/runtimes) y **Epic Games**, ahora detecta **GOG Galaxy**, **Ubisoft Connect** y **Xbox / PC Game Pass**, con soporte de argumentos entrecomillados y filtros por tienda en **Juegos PC**.
* **Streaming DRM 1080p/4K opcional (Edge App) + tecla Atrás intacta:** `Escape` ya no cierra por accidente los WebViews de streaming; añadido modo opcional **DRM 1080p/4K en Edge App Fullscreen** para plataformas protegidas (Netflix, Prime Video, Disney+, Max, Spotify).
* **Detección inteligente de IP LAN:** filtra adaptadores virtuales (`vEthernet`, `WSL`, `Docker`, `Hyper-V`, `VMware`, `VirtualBox`, `Tailscale`) para mostrar la IP real del Wi-Fi/Ethernet en el QR.
* **Mandos ampliados y configuración viva:** soporte para **PS4**, **PS5 DualSense**, **Xbox**, **Nintendo Switch Pro**, **8BitDo**, **Logitech** y **Razer**; botones reales de **Favoritos** (`□`/`X`) y **Volumen PC** (`L2`/`R2`), **Inicio automático con Windows**, `fullscreen_on_start`, velocidad **Air-Mouse** configurable y ajustes **GPU (`Host` / `ANGLE D3D11`) + RAM (`2/4/6 GB`)** para Android TV.

### Menús y App Móvil `WinTV-Remote.apk` v2.0.0
* **Barra superior optimizada de 5 pestañas:** eliminada la pestaña redundante `Control Celular`; el QR y estado LAN viven en **Ajustes** accesibles en 1 clic desde la píldora superior `QR Móvil / Celular`.
* **Carrusel de Favoritos en Inicio** sincronizado con disco y mando.
* **Móvil `v2.0.0`:** estado en vivo de Android TV con botones rápidos **`Encender Android TV`** / `Apagar`, ping keep-alive cada 20s, toast de confirmación en pantalla y mapeo corregido en **Mando Pro** (`L2/R2` = Volumen, `□/X` = Favorito).

## [v1.4.1] — Navegación Espacial Coherente en WinTV PC y Foco Remoto Visible

### Novedades y correcciones
* **Navegación coherente por todos los botones e inputs de WinTV PC:**
  * Algoritmo espacial borde-a-borde en [useSpatialNav.ts](wintv-app/src/hooks/useSpatialNav.ts) con prioridad estricta por fila (`left`/`right`) y por fila inmediatamente adyacente (`up`/`down`), sin saltarse filas ni botones envueltos.
  * Memoria de último foco (`lastFocused`) + sincronización con clase `.tv-focused` para que pulsar **OK** active siempre el elemento resaltado sin perder el foco.
  * Halo de foco visible tanto con navegación remota (celular/mando) como por teclado/ratón (`.tv-focused` además de `:focus-visible`), e inclusión de controles de ventana e inputs de texto en la navegación.
* **Enrutamiento garantizado de `WinTV PC` desde el celular:**
  * Cuando la sub-vista activa es **`WinTV PC`**, `remote_server.rs` trae la ventana principal de WinTV al frente si estaba en segundo plano y envía `remote-nav` / `remote-text` directamente a la ventana `"main"`.
* **Vista `WinTV PC` más limpia en móvil y Web Remote v1.4.1:**
  * Eliminado el botón redundante `Ratón` de la vista `WinTV PC` (ya existe la pestaña dedicada `Ratón/Tec`), dejando la fila equilibrada con **`Atrás`**, **`Ajustes`** y **`Play/Pausa`**.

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
