<div align="center">

# 📺 WinTV — Smart TV, Gaming & Android TV Hub para Windows

**Convierte cualquier PC con Windows 10/11 en un centro Smart TV, consola de juegos nativos y Android TV / Google TV con Play Store, ejecutable como un `.exe` normal sin particiones ni reinicios.**

[![Release](https://img.shields.io/badge/Release-v2.2.0-0ea5e9?style=for-the-badge)](releases/v2.2.0/)
[![Platform](https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-0078D6?style=for-the-badge&logo=windows)](releases/v2.2.0/)
[![Stack](https://img.shields.io/badge/Tauri%20v2-Rust%20%2B%20React-f97316?style=for-the-badge)](wintv-app/)
[![Android Remote](https://img.shields.io/badge/WinTV--Remote-APK%20v2.2.0-10b981?style=for-the-badge&logo=android)](releases/v2.2.0/)
[![License](https://img.shields.io/badge/License-MIT-8b5cf6?style=for-the-badge)](LICENSE)

</div>

---

## ✨ Características principales

* 🚀 **Instalador completo con branding WinTV y desinstalador cero residuos (`WinTV-2.2.0-Setup.exe`):** Asistente NSIS Modern UI 2 en español/inglés con términos de uso y licencia MIT obligatoria, modo por usuario o para todo el equipo, selección interactiva de componentes (WebView2 automático, regla de Firewall LAN `TCP 8765`, acceso directo en Escritorio, inicio opcional con Windows y asistente en 1 clic de Android TV + Google Play Store) y desinstalador completo que limpia carpeta del programa, caché WebView2, configuración, accesos directos y reglas sin dejar archivos residuales.
* 🎮 **Juegos PC Multi-Tienda al 100%:** Detección automática de **Steam**, **Epic Games**, **GOG Galaxy**, **Ubisoft Connect**, **Xbox / PC Game Pass** y ejecutables personalizados, con filtros por tienda, carátulas reales y sección de **Favoritos** en Inicio.
* 📺 **Streaming TV + Modo DRM 1080p/4K:** WebView TV dedicado para interfaz Leanback (`Alt+Inicio` para volver sin romper `Atrás`) y modo opcional **Edge App Fullscreen (DRM HD/4K)** para Netflix, Prime Video, Disney+, Max y Spotify.
* 🤖 **Google TV / Android TV integrado para todo público:** Diagnósticos visuales simples, opciones avanzadas (motor de audio/GPU/RAM) agrupadas limpiamente bajo desplegable, **`Ajustes del TV`**, instalación de `.apk` locales y supresión nativa Win32 de barras grises laterales.
* 🔊 **Audio Digital WASAPI al 100% Sin Estática:** Captura audio PCM digital bit-exacto directamente desde `AudioFlinger` hacia SDL3 WASAPI (`scrcpy`), con volumen alto por defecto (`15/15`) y sesión CoreAudio desmuteada en Windows 11.
* 🎯 **Mandos ampliados (PS4, PS5 DualSense, Xbox, Nintendo Switch Pro, 8BitDo, Logitech, Razer):** Navegación completa dentro de WinTV y Android TV en `< 10 ms`, con botón **`□` / `X` = Favorito**, **`L2` / `R2` = Volumen**, **`Botón PS / Back+Start` = Volver a WinTV** y velocidad Air-Mouse configurable.
* 📱 **App Android `WinTV-Remote.apk` v2.2.0 + Web LAN:** Compatible con tablets sin cámara, pantalla encendida al jugar en Mando Pro, botón Atrás nativo, guía de conexión en 2 pasos, historial de últimos 3 PCs, sub-vistas **`Android TV`** / **`WinTV PC`** y catálogo LAN (filtrando IPs virtuales de Docker/WSL/Hyper-V).

---

## 📦 Descargas e historial de versiones (`releases/`)

| Versión | Instalador / Ejecutable Windows | App Android | Destacado |
| :--- | :--- | :--- | :--- |
| **`v2.2.0` (Actual)** | [`WinTV-2.2.0-Setup.exe`](releases/v2.2.0/WinTV-2.2.0-Setup.exe) · [`WinTV-2.2.0.exe`](releases/v2.2.0/WinTV-2.2.0.exe) | [`WinTV-Remote-2.2.0.apk`](releases/v2.2.0/WinTV-Remote-2.2.0.apk) | **Instalador NSIS completo (Términos + Licencia, Componentes, Branding WinTV, AllUsers/User) y Desinstalador cero residuos** |
| `v2.1.0` | [`WinTV-2.1.0-Setup.exe`](releases/v2.1.0/WinTV-2.1.0-Setup.exe) · [`WinTV-2.1.0.exe`](releases/v2.1.0/WinTV-2.1.0.exe) | [`WinTV-Remote-2.1.0.apk`](releases/v2.1.0/WinTV-Remote-2.1.0.apk) | Instalador autocontenido (WebView2 + Firewall + JRE 17 portátil), UX simplificada y código comentado |
| `v2.0.0` | [`WinTV-2.0.0-Setup.exe`](releases/v2.0.0/WinTV-2.0.0-Setup.exe) · [`WinTV-2.0.0.exe`](releases/v2.0.0/WinTV-2.0.0.exe) | [`WinTV-Remote-2.0.0.apk`](releases/v2.0.0/WinTV-Remote-2.0.0.apk) | Arquitectura async, instancia única, GOG/Xbox/Ubisoft, Edge DRM, Favoritos, GPUs/RAM y móvil v2.0 |
| `v1.4.1` | [`WinTV-1.4.1-Setup.exe`](releases/v1.4.1/WinTV-1.4.1-Setup.exe) · [`WinTV-1.4.1.exe`](releases/v1.4.1/WinTV-1.4.1.exe) | [`WinTV-Remote-1.4.1.apk`](releases/v1.4.1/WinTV-Remote-1.4.1.apk) | Navegación espacial coherente, foco remoto siempre visible y vista WinTV PC limpia |
| `v1.4.0` | [`WinTV-1.4.0-Setup.exe`](releases/v1.4.0/WinTV-1.4.0-Setup.exe) · [`WinTV-1.4.0.exe`](releases/v1.4.0/WinTV-1.4.0.exe) | [`WinTV-Remote-1.4.0.apk`](releases/v1.4.0/WinTV-Remote-1.4.0.apk) | Control móvil segmentado (Android TV / WinTV PC), volumen independiente, Ajustes TV y audio directo 100% |
| `v1.3.0` | [`WinTV-1.3.0-Setup.exe`](releases/v1.3.0/WinTV-1.3.0-Setup.exe) · [`WinTV-1.3.0.exe`](releases/v1.3.0/WinTV-1.3.0.exe) | [`WinTV-Remote-1.3.0.apk`](releases/v1.3.0/WinTV-Remote-1.3.0.apk) | Puente de Audio Digital WASAPI (cero estática) |
| `v1.2.1` | [`WinTV-1.2.1-Setup.exe`](releases/v1.2.1/WinTV-1.2.1-Setup.exe) · [`WinTV-1.2.1.exe`](releases/v1.2.1/WinTV-1.2.1.exe) | [`WinTV-Remote-1.2.0.apk`](releases/v1.2.0/WinTV-Remote-1.2.0.apk) | UI responsiva `<1380px` y calibración 48 kHz |
| `v1.2.0` | [`WinTV-1.2.0-Setup.exe`](releases/v1.2.0/WinTV-1.2.0-Setup.exe) · [`WinTV-1.2.0.exe`](releases/v1.2.0/WinTV-1.2.0.exe) | [`WinTV-Remote-1.2.0.apk`](releases/v1.2.0/WinTV-Remote-1.2.0.apk) | Mando PS4 DualShock 4 al 100%, `F11` multi-monitor, UI móvil |
| `v1.1.0` | [`WinTV-1.1.0-Setup.exe`](releases/v1.1.0/WinTV-1.1.0-Setup.exe) · [`WinTV-1.1.0.exe`](releases/v1.1.0/WinTV-1.1.0.exe) | [`WinTV-Remote-1.1.0.apk`](releases/v1.1.0/WinTV-Remote-1.1.0.apk) | Eliminación de barra gris lateral Android TV |
| `v1.0.0` | [`WinTV-Setup.exe`](releases/v1.0.0/WinTV-Setup.exe) · [`WinTV.exe`](releases/v1.0.0/WinTV.exe) | [`WinTV-Remote.apk`](releases/v1.0.0/WinTV-Remote.apk) | Primer lanzamiento estable del ecosistema |

> También encontrarás siempre la última versión copiada directamente en la raíz de [`releases/`](releases/). Consulta el detalle completo de cada entrega en [CHANGELOG.md](CHANGELOG.md).

---

## 🔊 Arquitectura de Audio Digital WASAPI (`v1.3.0`)

¿Por qué algunos PCs con Windows 11 escuchaban estática en el emulador?

```
[Antes] Android AudioFlinger (48 kHz) ─▶ QEMU winaudio / dsound ─▶ Windows 11 Mixer (estática / resampling)
[v1.3.0] Android TV (-audio none) ──▶ scrcpy Audio Capture (PCM / Opus over ADB) ─▶ SDL3 WASAPI limpio
```

En la pestaña **Android TV** puedes:
1. Verificar el estado en vivo de **Audio WASAPI** (`Activo (Sin Estática)`, `Listo` o `No instalado`).
2. Instalar o reparar el puente en **1 clic** (`Instalar Puente WASAPI (scrcpy)`) en `%LOCALAPPDATA%\WinTV\scrcpy\`.
3. Elegir entre **Audio Digital WASAPI**, **DirectSound**, **HDA Clásico** o **WinAudio**, con volumen alto automático al **100% (`15/15`)** y botón directo **Volumen Android 100%**.

---

## 🎮 Controles de Mando (DualShock 4 / Xbox)

WinTV detecta tu mando vía XInput / HID Raw Input en Windows y cambia el comportamiento según la ventana activa:

| Botón | Dentro de **WinTV Hub** | Dentro de **Android TV / Google TV** |
| :--- | :--- | :--- |
| **Cruceta / Stick Izq.** | Navegar tarjetas y menús | Navegar interfaz Google TV |
| **✕ / A** | Abrir app, juego o streaming | OK / Seleccionar |
| **○ / B** | Atrás / Pestaña Inicio | Atrás (Android `KEYCODE_BACK`) |
| **△ / Y** | Abrir Ajustes | Búsqueda por texto / voz |
| **□ / X** | Alternar Favorito | Menú contextual |
| **L1 / R1** | Cambiar pestaña superior | Retroceder `-10s` / Avanzar `+10s` |
| **L2 / R2** | — | Volumen `-` / Volumen `+` |
| **Options / Start** | Ventana / Pantalla Completa (`F11`) | Play / Pausa |
| **Share / Back** | Modo ventana rápido | **Home Google TV** (vuelve al launcher TV) |
| **Botón PS / Guía** | Traer WinTV al frente | **Volver a WinTV Hub** |
| **Touchpad (PS4)** | Activar / desactivar Air-Mouse | — |

---

## 📱 Conectar tu celular (`WinTV-Remote-2.2.0.apk`)

1. Conecta tu PC y tu teléfono a la **misma red Wi-Fi / LAN**.
2. Abre **WinTV**, entra en **Ajustes** (o pulsa **`Conectar Celular`** arriba a la derecha).
3. Instala [`releases/v2.2.0/WinTV-Remote-2.2.0.apk`](releases/v2.2.0/WinTV-Remote-2.2.0.apk) en tu teléfono Android, toca el icono de conexión arriba a la derecha y **escanea el código QR** (o escribe la `IP:8765` mostrada en pantalla).
   * *Alternativa sin instalar APK:* abre `http://<ip-de-tu-pc>:8765` desde el navegador del celular.

> **Firewall de Windows:** la primera vez que ejecutes `WinTV`, Windows te pedirá permiso de red para el puerto TCP `8765`. Marca **Redes privadas** y pulsa **Permitir**.

---

## 🛠️ Arquitectura del proyecto

```
WinTv/
├── wintv-app/              # Escritorio Windows (Tauri v2 + Rust + React/TS)
│   ├── src/                # UI Smart TV responsiva, carrusel, ajustes, QR pairing
│   └── src-tauri/src/
│       ├── main.rs / lib.rs# Comandos Tauri y ciclo de vida (limpieza scrcpy al salir)
│       ├── android_tv.rs   # Gestión AVD, supresión de barras Win32, pipe ADB y puente WASAPI
│       ├── input_win.rs    # DualShock 4 / XInput + enrutamiento por ventana activa + F11
│       ├── games.rs        # Escáner automático de Steam, Epic Games y apps locales
│       ├── streaming.rs    # Ventanas WebView2 dedicadas con User-Agent TV y DRM
│       ├── remote_server.rs# Servidor HTTP + WebSocket (Axum) para Control Celular
│       └── config.rs       # Persistencia en %APPDATA%\WinTV\config.json
├── wintv-remote/           # App móvil Android (Capacitor 7 + React + TS)
│   ├── src/                # Control TV Box, Mouse/Teclado, Gamepad Pro (3 skins)
│   └── android/            # Proyecto Gradle Android (sin claves privadas ni rutas locales)
└── releases/               # Binarios compilados por versión (v1.0.0 .. v1.3.0)
```

---

## 💻 Compilar desde el código fuente

### Requisitos previos (Windows 10/11 x64)
* **Node.js 20+**, **Rust / Cargo**, **WebView2** (incluido en Windows 11).
* Para compilar el APK: **JDK 21** y **Android SDK (Platform 35)**.

### 1. Compilar la app de escritorio (`WinTV.exe` + `Setup.exe`)
```powershell
cd wintv-app
npm.cmd install
npm.cmd run tauri build
```
Pruebas de backend:
```powershell
cd wintv-app\src-tauri
cargo test
```

### 2. Compilar el control remoto Android (`WinTV-Remote.apk`)
```powershell
cd wintv-remote
npm.cmd install
npm.cmd run build
npx.cmd cap sync android
cd android
.\gradlew.bat assembleDebug --no-daemon
```

---

## 📄 Licencia y Seguridad

Distribuido bajo licencia **MIT** — consulta [LICENSE](LICENSE), [SECURITY.md](SECURITY.md) y [CONTRIBUTING.md](CONTRIBUTING.md).
