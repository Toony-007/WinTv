# Política de Seguridad — WinTV

## Alcance y privacidad

* **Sin telemetría ni recopilación de datos:** WinTV se ejecuta al 100% en local en tu PC con Windows y tu red LAN doméstica.
* **Servidor remoto LAN (`0.0.0.0:8765`):** El servidor WebSocket/HTTP integrado solo atiende en tu red local Wi-Fi/Ethernet para emparejar tu teléfono con `WinTV-Remote.apk` o el mando web. Recomendamos permitirlo **únicamente en Redes Privadas** en el Firewall de Windows y nunca exponer el puerto `8765` directamente a Internet.
* **Configuración local:** Las preferencias del usuario se guardan localmente en `%APPDATA%\WinTV\config.json` y el emulador Android TV en `%LOCALAPPDATA%\Android\Sdk` + `%USERPROFILE%\.android\avd`.

## Versiones soportadas

| Versión | Estado de soporte |
| :--- | :--- |
| `1.3.x` | Soportada activamente |
| `<= 1.2.x` | Archivo histórico en `releases/` (actualizar a `1.3.0+`) |

## Reportar una vulnerabilidad

Si detectas un problema de seguridad (ejecución remota no autorizada, fugas en el servidor LAN o problemas con binarios), abre un **Security Advisory** privado en GitHub (`Security -> Advisories -> Report a vulnerability`) en [github.com/Toony-007/WinTv](https://github.com/Toony-007/WinTv). No publiques exploits activos en issues públicos antes de coordinar una corrección.
