//! Punto de entrada binario de la aplicación de escritorio **WinTV**.
//!
//! En compilaciones `release` se oculta la consola de Windows mediante el atributo
//! `windows_subsystem = "windows"` y toda la lógica de inicialización se delega
//! a `wintv_lib::run()` para compartir crate entre ejecutable y pruebas unitarias.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

/// Inicializa y ejecuta el bucle principal de WinTV (instancia única, WebView y servidor LAN).
fn main() {
    wintv_lib::run()
}
