<div align="center">

# 📺 WinTV — Smart TV, Gaming & Android TV Hub para Windows

**Convierte cualquier PC con Windows 10/11 en un centro Smart TV, consola de juegos nativos y Android TV / Google TV con Play Store, ejecutable como un `.exe` normal sin particiones ni reinicios.**

[![Release](https://img.shields.io/badge/Release-v1.4.1-0ea5e9?style=for-the-badge)](releases/v1.4.1/)
[![Platform](https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-0078D6?style=for-the-badge&logo=windows)](releases/v1.4.1/)
[![Stack](https://img.shields.io/badge/Tauri%20v2-Rust%20%2B%20React-f97316?style=for-the-badge)](wintv-app/)
[![Android Remote](https://img.shields.io/badge/WinTV--Remote-APK%20v1.4.1-10b981?style=for-the-badge&logo=android)](releases/v1.4.1/)
[![License](https://img.shields.io/badge/License-MIT-8b5cf6?style=for-the-badge)](LICENSE)

</div>

---

## ✨ Características principales

* 🚀 **Programa nativo de Windows (`WinTV.exe`):** Se abre directamente sobre Windows 10/11 en pantalla completa (`F11` alterna modo ventana movible, minimizar y **mover entre monitores**).
* 🎮 **Juegos PC al 100% de rendimiento:** Detección automática de tu biblioteca de **Steam**, **Epic Games** y aplicaciones/juegos personalizados, con carátulas reales y lanzamiento directo.
* 🤖 **Google TV / Android TV integrado con Play Store:** Ejecuta aplicaciones oficiales de Android TV (`YouTube TV`, `Crunchyroll`, `Stremio`, `Google Play Store`, **`Configuración TV`** o cualquier `.apk` local vía ADB) con aceleración GPU por hardware y sin la barra lateral gris del emulador.
* 🔊 **Audio Digital WASAPI al 100% Sin Estática (`v1.3.0` / `v1.4.0`):** Captura audio PCM digital bit-exacto directamente desde `AudioFlinger` de Android hacia SDL3 WASAPI (`scrcpy`), con volumen alto por defecto (`15/15` directo, sin reinicios a 0) y sesión CoreAudio desmuteada en Windows 11.
* 🎯 **Compatibilidad total con mandos físicos (PS4 DualShock 4, PS5, Xbox):** Controla tanto **WinTV** como **Android TV** con navegación en `< 10 ms` vía pipe ADB persistente, más acceso instantáneo a **Home Google TV** y **Volver a WinTV**.
* 📱 **App Android `WinTV-Remote.apk` v1.4.0 + Web LAN:** Pestaña **Control** segmentada en dos sub-vistas dedicadas (**`Android TV`** y **`WinTV PC`**), botones independientes de **Volumen Android TV** (`-`, `Mute`, `+`, `100%`) y **Volumen Windows PC**, acceso directo a **Ajustes TV**, **Air-Mouse / Touchpad + Teclado**, **Gamepad Pro táctil** (vertical y horizontal con skins **PlayStation**, **Xbox 360** y **Xbox One**) y lanzador directo de apps y juegos del PC.

---

## 📦 Descargas e historial de versiones (`releases/`)

| Versión | Instalador / Ejecutable Windows | App Android | Destacado |
| :--- | :--- | :--- | :--- |
| **`v1.4.1` (Actual)** | [`WinTV-1.4.1-Setup.exe`](releases/v1.4.1/WinTV-1.4.1-Setup.exe) · [`WinTV-1.4.1.exe`](releases/v1.4.1/WinTV-1.4.1.exe) | [`WinTV-Remote-1.4.1.apk`](releases/v1.4.1/WinTV-Remote-1.4.1.apk) | **Navegación espacial coherente, foco remoto siempre visible y vista WinTV PC limpia** |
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

## 📱 Conectar tu celular (`WinTV-Remote-1.4.1.apk`)

1. Conecta tu PC y tu teléfono a la **misma red Wi-Fi / LAN**.
2. Abre **WinTV** y entra en la pestaña **Control Celular**.
3. Instala [`releases/v1.4.1/WinTV-Remote-1.4.1.apk`](releases/v1.4.1/WinTV-Remote-1.4.1.apk) en tu teléfono Android, toca el icono de conexión arriba a la derecha y **escanea el código QR** (o escribe la `IP:8765` mostrada en pantalla).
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
