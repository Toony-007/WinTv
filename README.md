<div align="center">

<a href="releases/v2.3.0/">
  <img src="docs/assets/hero-banner.svg" alt="WinTV — Smart TV, Gaming & Android TV Hub para Windows" width="100%" />
</a>

<br /><br />

[![Release](https://img.shields.io/badge/Release-v2.3.0-0ea5e9?style=for-the-badge&logo=windows&logoColor=white)](releases/v2.3.0/)
[![Android Remote](https://img.shields.io/badge/WinTV--Remote-APK%20v2.3.0-10b981?style=for-the-badge&logo=android&logoColor=white)](releases/v2.3.0/)
[![Stack](https://img.shields.io/badge/Rust%20%2B%20Tauri%20v2-React%2019-f97316?style=for-the-badge&logo=rust&logoColor=white)](wintv-app/)
[![Audio](https://img.shields.io/badge/WASAPI%20Audio-Invisible%20%26%20Sin%20Estática-8b5cf6?style=for-the-badge)](releases/v2.3.0/)
[![License](https://img.shields.io/badge/License-MIT-6366f1?style=for-the-badge)](LICENSE)

<br />

[📦 Descargar v2.3.0](#-descarga-rápida-v230) · [✨ Funciones](#-qué-hace-wintv) · [🖱️ Teclado y Mouse](#️-teclado-y-mouse-en-android-tv-v230) · [🎮 Mandos](#-controles-de-mando-ps4--ps5--xbox--switch-pro) · [📱 App Móvil](#-conectar-tu-celular-wintv-remote-230apk) · [💻 Compilar](#-compilar-desde-el-código-fuente)

</div>

<br />

<img src="docs/assets/divider-wave.svg" width="100%" alt="" />

## 📦 Descarga rápida (`v2.3.0`)

> **Convierte cualquier PC con Windows 10/11 en un centro Smart TV, lanzador de juegos de PC y Android TV / Google TV oficial con Play Store** — ejecutable como cualquier programa `.exe` normal, sin particiones, sin dual-boot y sin conocimientos técnicos avanzados.

| Plataforma | Descarga directa | Qué incluye |
| :--- | :--- | :--- |
| 🪟 **Instalador Windows** | **[`WinTV-2.3.0-Setup.exe`](releases/v2.3.0/WinTV-2.3.0-Setup.exe)** | Asistente completo con Términos y Licencia MIT, WebView2 automático, Firewall Wi-Fi (`TCP 8765`), inicio opcional con Windows y desinstalador **cero residuos**. |
| 📦 **Ejecutable Portable** | **[`WinTV-2.3.0.exe`](releases/v2.3.0/WinTV-2.3.0.exe)** | Binario nativo x64 directo en Rust + Tauri v2. |
| 📱 **Control Remoto Android** | **[`WinTV-Remote-2.3.0.apk`](releases/v2.3.0/WinTV-Remote-2.3.0.apk)** | App Android con D-Pad TV, Touchpad + Teclado, Mando Pro (PS4 / Xbox 360 / Xbox One) y vinculación por QR en 2 pasos. |

<details>
<summary><b>📜 Ver historial completo de releases (v2.3.0 → v1.0.0)</b></summary>

<br />

| Versión | Windows | Android APK | Novedades principales |
| :--- | :--- | :--- | :--- |
| **`v2.3.0` (Actual)** | [`WinTV-2.3.0-Setup.exe`](releases/v2.3.0/WinTV-2.3.0-Setup.exe) · [`WinTV-2.3.0.exe`](releases/v2.3.0/WinTV-2.3.0.exe) | [`WinTV-Remote-2.3.0.apk`](releases/v2.3.0/WinTV-Remote-2.3.0.apk) | **Puente WASAPI 100 % invisible (`--no-window`, sin ventana `sdk_google_atv`), control completo de Teclado y Mouse en Android TV y README animado** |
| `v2.2.0` | [`WinTV-2.2.0-Setup.exe`](releases/v2.2.0/WinTV-2.2.0-Setup.exe) · [`WinTV-2.2.0.exe`](releases/v2.2.0/WinTV-2.2.0.exe) | [`WinTV-Remote-2.2.0.apk`](releases/v2.2.0/WinTV-Remote-2.2.0.apk) | Instalador NSIS completo con branding WinTV, Términos + Licencia, Componentes y Desinstalador cero residuos |
| `v2.1.0` | [`WinTV-2.1.0-Setup.exe`](releases/v2.1.0/WinTV-2.1.0-Setup.exe) · [`WinTV-2.1.0.exe`](releases/v2.1.0/WinTV-2.1.0.exe) | [`WinTV-Remote-2.1.0.apk`](releases/v2.1.0/WinTV-Remote-2.1.0.apk) | JRE 17 Temurin portátil automático, `WinTV-Runtime` persistente y documentación senior completa |
| `v2.0.0` | [`WinTV-2.0.0-Setup.exe`](releases/v2.0.0/WinTV-2.0.0-Setup.exe) · [`WinTV-2.0.0.exe`](releases/v2.0.0/WinTV-2.0.0.exe) | [`WinTV-Remote-2.0.0.apk`](releases/v2.0.0/WinTV-Remote-2.0.0.apk) | Backend async, instancia única, Steam/Epic/GOG/Ubisoft/Xbox, Edge DRM, Favoritos y móvil v2.0 |
| `v1.4.1` | [`WinTV-1.4.1-Setup.exe`](releases/v1.4.1/WinTV-1.4.1-Setup.exe) · [`WinTV-1.4.1.exe`](releases/v1.4.1/WinTV-1.4.1.exe) | [`WinTV-Remote-1.4.1.apk`](releases/v1.4.1/WinTV-Remote-1.4.1.apk) | Navegación espacial borde-a-borde coherente y foco remoto visible |
| `v1.4.0` | [`WinTV-1.4.0-Setup.exe`](releases/v1.4.0/WinTV-1.4.0-Setup.exe) · [`WinTV-1.4.0.exe`](releases/v1.4.0/WinTV-1.4.0.exe) | [`WinTV-Remote-1.4.0.apk`](releases/v1.4.0/WinTV-Remote-1.4.0.apk) | Control móvil segmentado (`Android TV` / `WinTV PC`), volumen independiente y Ajustes TV |
| `v1.3.0` | [`WinTV-1.3.0-Setup.exe`](releases/v1.3.0/WinTV-1.3.0-Setup.exe) · [`WinTV-1.3.0.exe`](releases/v1.3.0/WinTV-1.3.0.exe) | [`WinTV-Remote-1.3.0.apk`](releases/v1.3.0/WinTV-Remote-1.3.0.apk) | Puente de Audio Digital WASAPI sin estática en Windows 11 |
| `v1.2.1` | [`WinTV-1.2.1-Setup.exe`](releases/v1.2.1/WinTV-1.2.1-Setup.exe) · [`WinTV-1.2.1.exe`](releases/v1.2.1/WinTV-1.2.1.exe) | [`WinTV-Remote-1.2.0.apk`](releases/v1.2.0/WinTV-Remote-1.2.0.apk) | Barra superior responsiva `<1380px` y limpieza de audio 48 kHz |
| `v1.2.0` | [`WinTV-1.2.0-Setup.exe`](releases/v1.2.0/WinTV-1.2.0-Setup.exe) · [`WinTV-1.2.0.exe`](releases/v1.2.0/WinTV-1.2.0.exe) | [`WinTV-Remote-1.2.0.apk`](releases/v1.2.0/WinTV-Remote-1.2.0.apk) | DualShock 4 nativo completo, `F11` multi-monitor y home Android TV |
| `v1.1.0` | [`WinTV-1.1.0-Setup.exe`](releases/v1.1.0/WinTV-1.1.0-Setup.exe) · [`WinTV-1.1.0.exe`](releases/v1.1.0/WinTV-1.1.0.exe) | [`WinTV-Remote-1.1.0.apk`](releases/v1.1.0/WinTV-Remote-1.1.0.apk) | Eliminación Win32 de barra gris lateral del emulador |
| `v1.0.0` | [`WinTV-Setup.exe`](releases/v1.0.0/WinTV-Setup.exe) · [`WinTV.exe`](releases/v1.0.0/WinTV.exe) | [`WinTV-Remote.apk`](releases/v1.0.0/WinTV-Remote.apk) | Primera versión estable del ecosistema |

> Consulta el detalle técnico de cada entrega en [CHANGELOG.md](CHANGELOG.md).

</details>

<br />

<img src="docs/assets/divider-wave.svg" width="100%" alt="" />

## ✨ ¿Qué hace WinTV?

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>🤖 Google TV + Audio Invisible Sin Estática</h3>
      <ul>
        <li>Ejecuta <b>Google TV (Android 36)</b> con <b>Google Play Store</b> e instalación de <code>.apk</code> en 1 clic sin herramientas de desarrollador previas (descarga automática de Java 17 portátil, Android SDK y <code>scrcpy</code>).</li>
        <li><b>Nuevo en v2.3.0:</b> puente de audio <b>WASAPI</b> 100 % invisible con <code>scrcpy --no-window</code> — desaparece por completo la ventana flotante <code>sdk_google_atv...</code> en segundo plano y la barra de tareas queda limpia.</li>
        <li>Supresión nativa Win32 de barras grises laterales y modo ventana/fullscreen con <kbd>F11</kbd> entre monitores.</li>
      </ul>
    </td>
    <td width="50%" valign="top">
      <h3>🖱️ Teclado y Mouse nativos en Android TV</h3>
      <ul>
        <li><b>Nuevo en v2.3.0:</b> soporte nativo de mouse y atajos de teclado mediante hooks Win32 no bloqueantes y pipe ADB de baja latencia (<code>&lt; 10 ms</code>).</li>
        <li><b>Clic izquierdo</b> exacto con compensación automática 16:9 (incluso en monitores ultrapanorámicos o ventanas redimensionadas) y arrastre táctil para listas.</li>
        <li><b>Atrás, Avanzar, Rueda, Home TV y Buscar</b> con el ratón o el teclado sin interferir jamás con la escritura libre en YouTube o Play Store.</li>
      </ul>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <h3>🎮 Tus Juegos PC Multi-Tienda + Streaming 4K</h3>
      <ul>
        <li>Detecta automáticamente juegos de <b>Steam</b>, <b>Epic Games</b>, <b>GOG Galaxy</b>, <b>Ubisoft Connect</b>, <b>Xbox / PC Game Pass</b> y ejecutables personalizados.</li>
        <li>Integración directa de <b>YouTube TV</b> (Leanback), <b>Stremio</b>, <b>Netflix</b>, <b>Prime Video</b>, <b>Disney+</b>, <b>Twitch</b>, <b>Spotify</b> y <b>Plex</b>, con modo opcional <b>Edge App DRM 1080p/4K</b>.</li>
        <li>Fila de <b>Favoritos</b> sincronizada con disco y navegable con mando.</li>
      </ul>
    </td>
    <td width="50%" valign="top">
      <h3>🪄 Instalador Completo y Cero Residuos</h3>
      <ul>
        <li>Asistente NSIS con identidad visual WinTV, pantalla de Términos y Licencia MIT obligatoria, modo por usuario o para todo el equipo y selección interactiva de componentes.</li>
        <li><b>Desinstalador limpio definitivo:</b> detiene procesos activos, libera WebView2, borra carpeta de instalación, accesos directos, regla Firewall <code>TCP 8765</code>, claves de registro y permite limpiar configuración y runtime.</li>
      </ul>
    </td>
  </tr>
</table>

<br />

<div align="center">
  <img src="docs/assets/ecosystem-flow.svg" alt="Arquitectura y Flujo del Ecosistema WinTV" width="100%" />
</div>

<br />

<img src="docs/assets/divider-wave.svg" width="100%" alt="" />

## 🖱️ Teclado y Mouse en Android TV (`v2.3.0`)

Cuando la ventana de **Android TV / Google TV** está activa, WinTV traduce directamente tu mouse y atajos de teclado manteniendo intactos el arrastre de ventana, los botones `− / □ / ×` y la escritura normal en cualquier buscador:

<table>
  <tr>
    <td width="50%" valign="top">
      <h4>🖱️ Ratón</h4>
      <table>
        <thead>
          <tr><th>Acción de Ratón</th><th>Función en Android TV</th></tr>
        </thead>
        <tbody>
          <tr><td><b>Clic izquierdo</b></td><td>Seleccionar / Abrir elemento exacto</td></tr>
          <tr><td><b>Mantener y arrastrar</b></td><td>Desplazar carruseles o páginas</td></tr>
          <tr><td><b>Clic derecho</b></td><td><b>Atrás / Regresar</b></td></tr>
          <tr><td><b>Botón lateral 1 / 2</b></td><td><b>Regresar</b> / <b>Avanzar (+10s)</b></td></tr>
          <tr><td><b>Clic rueda (central)</b></td><td><b>Home Google TV</b></td></tr>
          <tr><td><b>Rueda arriba / abajo</b></td><td>Mover foco ↑ / ↓ (<kbd>Shift</kbd>+Rueda = ← / →)</td></tr>
        </tbody>
      </table>
    </td>
    <td width="50%" valign="top">
      <h4>⌨️ Teclado</h4>
      <table>
        <thead>
          <tr><th>Tecla / Atajo</th><th>Función en Android TV</th></tr>
        </thead>
        <tbody>
          <tr><td><kbd>↑</kbd> <kbd>↓</kbd> <kbd>←</kbd> <kbd>→</kbd> · <kbd>Enter</kbd></td><td>Navegar interfaz y confirmar</td></tr>
          <tr><td><kbd>Esc</kbd> · <kbd>Alt</kbd>+<kbd>←</kbd> · <kbd>Atrás nav.</kbd></td><td><b>Atrás / Regresar</b></td></tr>
          <tr><td><kbd>Alt</kbd>+<kbd>→</kbd> · <kbd>Ctrl</kbd>+<kbd>→</kbd> · <kbd>AvPág</kbd></td><td><b>Avanzar</b> / <b>Adelantar vídeo</b></td></tr>
          <tr><td><kbd>Ctrl</kbd>+<kbd>←</kbd> · <kbd>RePág</kbd></td><td><b>Retroceder vídeo (-10s)</b></td></tr>
          <tr><td><kbd>F2</kbd> · <kbd>Alt</kbd>+<kbd>Inicio</kbd></td><td><b>Home Google TV</b></td></tr>
          <tr><td><kbd>F3</kbd> · <kbd>Ctrl</kbd>+<kbd>F</kbd> · <kbd>Ctrl</kbd>+<kbd>Espacio</kbd></td><td>Buscar · Play/Pausa multimedia</td></tr>
          <tr><td><kbd>F11</kbd> · <kbd>F12</kbd></td><td>Ventana/Fullscreen · <b>Volver a WinTV Hub</b></td></tr>
        </tbody>
      </table>
    </td>
  </tr>
</table>

---

## 🎮 Controles de Mando (PS4 / PS5 / Xbox / Switch Pro)

WinTV detecta tu mando vía **XInput** y **WinMM HID** en Windows adaptándose automáticamente según la ventana activa:

| Botón | Dentro de **WinTV Hub** | Dentro de **Android TV / Google TV** |
| :--- | :--- | :--- |
| **Cruceta / Stick Izq.** | Navegar tarjetas y menús | Navegar interfaz Google TV |
| **✕ / A** | Abrir app, juego o streaming | OK / Seleccionar |
| **○ / B** | Atrás / Pestaña Inicio | Atrás (`KEYCODE_BACK`) |
| **△ / Y** | Abrir Ajustes | Búsqueda en Google TV |
| **□ / X** | Alternar Favorito | Menú contextual |
| **L1 / R1** | Cambiar pestaña superior | Retroceder `-10s` / Avanzar `+10s` |
| **L2 / R2** | Volumen `-` / `+` de Windows | Volumen `-` / `+` de Windows |
| **Options / Start** | Ventana / Pantalla Completa (<kbd>F11</kbd>) | Play / Pausa |
| **Share / Back** | — | **Home Google TV** (pantalla principal del TV) |
| **Botón PS / Share+Options** | Traer WinTV al frente | **Volver a WinTV Hub** |
| **Touchpad (PS4) / L1+R1+Back** | Activar / desactivar **Air-Mouse** | Activar / desactivar **Air-Mouse** |

---

## 📱 Conectar tu celular (`WinTV-Remote-2.3.0.apk`)

1. Conecta tu PC y tu teléfono a la **misma red Wi-Fi / LAN**.
2. Abre **WinTV**, entra en **Ajustes** (o pulsa **`Conectar Celular`** arriba a la derecha).
3. Instala [`releases/v2.3.0/WinTV-Remote-2.3.0.apk`](releases/v2.3.0/WinTV-Remote-2.3.0.apk) en tu Android, toca el indicador de conexión arriba a la derecha y **escanea el código QR** (o escribe la `IP:8765` mostrada).
   * *Alternativa sin APK:* abre `http://<ip-de-tu-pc>:8765` desde cualquier navegador móvil (**Web Remote v2.3**).

---

<details>
<summary><b>🛠️ Arquitectura del proyecto y estructura de carpetas</b></summary>

```text
WinTv/
├── docs/assets/                # SVGs animados autocontenidos del README
├── wintv-app/                  # Escritorio Windows (Tauri v2 + Rust + React 19 / TS)
│   ├── src/                    # Interfaz Smart TV responsiva, carrusel, ajustes, QR
│   └── src-tauri/
│       ├── packaging/windows/  # Plantilla NSIS custom, términos, idiomas y bitmaps BMP
│       └── src/
│           ├── main.rs / lib.rs# Orquestación Tauri, flags CLI del instalador y ciclo de vida
│           ├── android_tv.rs   # AVD, supresión Qt, audio WASAPI --no-window, ADB y mouse 16:9
│           ├── input_win.rs    # DualShock/XInput + hooks WH_MOUSE_LL/WH_KEYBOARD_LL + F11/F12
│           ├── games.rs        # Escáner de Steam, Epic, GOG, Ubisoft, Xbox y apps custom
│           ├── streaming.rs    # WebView2 con User-Agent TV y Edge Fullscreen DRM
│           ├── remote_server.rs# Servidor Axum HTTP + WebSocket (LAN TCP 8765)
│           └── config.rs       # Persistencia en %APPDATA%\WinTV\config.json
├── wintv-remote/               # App móvil Android (Capacitor 7 + React + TS + Java)
└── releases/                   # Instaladores, ejecutables portables y APKs por versión
```

</details>

<details>
<summary><b>💻 Compilar desde el código fuente</b></summary>

#### Requisitos previos (Windows 10/11 x64)
* **Node.js 20+**, **Rust / Cargo**, **WebView2** (incluido en Windows 11).
* Para compilar el APK: **JDK 21** y **Android SDK (Platform 35)**.

#### 1. Escritorio Windows (`WinTV.exe` + `Setup.exe`)
```powershell
cd wintv-app
npm.cmd install
npm.cmd run tauri build
```
Pruebas unitarias y documentación Rust:
```powershell
cd wintv-app\src-tauri
cargo test
cargo doc --no-deps
```

#### 2. Control remoto Android (`WinTV-Remote.apk`)
```powershell
cd wintv-remote
npm.cmd install
npm.cmd run build
npx.cmd cap sync android
cd android
.\gradlew.bat assembleDebug --no-daemon
```

</details>

---

<div align="center">

<img src="docs/assets/divider-wave.svg" width="100%" alt="" />

<br />

Distribuido bajo licencia **MIT** — consulta [LICENSE](LICENSE), [SECURITY.md](SECURITY.md) y [CONTRIBUTING.md](CONTRIBUTING.md).

**WinTV `v2.3.0`** · Hecho para disfrutar tu PC como un verdadero Smart TV

</div>
