//! Gestión de ventanas de streaming TV (WebView2 integrado y modo DRM en Edge/Chrome).
//!
//! Permite abrir YouTube Leanback con User-Agent de Smart TV dentro de una ventana
//! sin bordes de WinTV, o delegar plataformas con DRM estricto (Netflix, Prime Video,
//! Disney+, Max) a Microsoft Edge `--app=<url> --start-fullscreen` para soportar Widevine 1080p/4K.

use std::path::Path;
use std::process::Command;
use tauri::{window::Color, AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

/// User-Agent de Smart TV Tizen para desbloquear la interfaz Leanback controlada por cruceta.
const SMART_TV_UA: &str =
    "Mozilla/5.0 (SMART-TV; LINUX; Tizen 7.0) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/128.0.0.0 TV Safari/537.36";

/// Abre una URL en modo aplicación de pantalla completa usando Microsoft Edge o Chrome.
///
/// Útil cuando el usuario activa el modo DRM HD/4K, ya que Edge Evergreen incluye
/// módulos CDM Widevine que no siempre están presentes en WebView2 embebido.
pub fn open_edge_app_fullscreen(url: &str) -> Result<String, String> {
    let edge_candidates = [
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
    ];
    for bin in edge_candidates {
        if Path::new(bin).exists() {
            Command::new(bin)
                .args([format!("--app={}", url), "--start-fullscreen".into()])
                .spawn()
                .map_err(|e| format!("No se pudo abrir Edge DRM: {}", e))?;
            return Ok("Abierto en Microsoft Edge App Fullscreen (DRM HD/4K).".into());
        }
    }

    let chrome_candidates = [
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
    ];
    for bin in chrome_candidates {
        if Path::new(bin).exists() {
            Command::new(bin)
                .args([format!("--app={}", url), "--start-fullscreen".into()])
                .spawn()
                .map_err(|e| format!("No se pudo abrir Chrome App: {}", e))?;
            return Ok("Abierto en Chrome App Fullscreen (DRM).".into());
        }
    }

    Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn()
        .map_err(|e| format!("No se pudo abrir URL {}: {}", url, e))?;
    Ok("Abierto en navegador del sistema.".into())
}

/// Abre o enfoca una ventana hija `tv-<id>` con el servicio de streaming seleccionado.
///
/// Deja intacta la tecla `Escape` para que funcione como "Atrás" dentro de reproductores
/// web (como YouTube TV) y reserva `BrowserHome` o `Alt+Inicio` para cerrar y volver a WinTV.
pub fn open_tv_webview(
    app: &AppHandle,
    id: &str,
    title: &str,
    url: &str,
    use_tv_ua: bool,
) -> Result<(), String> {
    let label = format!(
        "tv-{}",
        id.chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
            .collect::<String>()
    );

    if let Some(existing) = app.get_webview_window(&label) {
        let _ = existing.show();
        let _ = existing.set_fullscreen(true);
        let _ = existing.set_focus();
        return Ok(());
    }

    let parsed: url::Url = url.parse().map_err(|e| format!("URL inválida: {}", e))?;

    let mut builder = WebviewWindowBuilder::new(app, &label, WebviewUrl::External(parsed))
        .title(title)
        .visible(false)
        .decorations(false)
        .resizable(true)
        .fullscreen(true)
        .background_color(Color(8, 11, 18, 255))
        .initialization_script(
            r#"
            (function() {
              window.addEventListener('keydown', function(e) {
                if (e.key === 'BrowserHome' || (e.altKey && e.key === 'Home')) {
                  try { window.close(); } catch (_) {}
                }
              }, true);

              window.addEventListener('DOMContentLoaded', function() {
                try {
                  var tip = document.createElement('div');
                  tip.textContent = 'Alt+Inicio · Botón PS · Back+Start para volver a WinTV';
                  tip.style.cssText = 'position:fixed;top:16px;right:20px;z-index:2147483647;padding:8px 14px;border-radius:999px;background:rgba(8,11,18,0.84);color:#e2e8f0;border:1px solid rgba(56,189,248,0.45);font:600 13px/1.2 system-ui,sans-serif;pointer-events:none;transition:opacity 500ms ease;';
                  document.documentElement.appendChild(tip);
                  setTimeout(function() { tip.style.opacity = '0'; }, 3800);
                  setTimeout(function() { tip.remove(); }, 4500);
                } catch (_) {}
              });
            })();
            "#,
        );

    if use_tv_ua {
        builder = builder.user_agent(SMART_TV_UA);
    }

    let win = builder.build().map_err(|e| {
        let _ = open_edge_app_fullscreen(url);
        format!("Abriendo en navegador fullscreen: {}", e)
    })?;

    let _ = win.show();
    let _ = win.set_fullscreen(true);
    let _ = win.set_focus();
    Ok(())
}

/// Cierra todas las ventanas hijas de streaming (`tv-*`) al regresar al launcher principal.
pub fn close_all_tv_webviews(app: &AppHandle) {
    for (label, win) in app.webview_windows() {
        if label.starts_with("tv-") {
            let _ = win.close();
        }
    }
}
