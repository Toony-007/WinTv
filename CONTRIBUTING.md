# Guía de Contribución — WinTV

¡Las mejoras, reportes de errores y pull requests son bienvenidos!

## Estructura del repositorio

* `wintv-app/` — Aplicación de escritorio Windows (Tauri v2 + Rust + React/TypeScript).
* `wintv-remote/` — Control remoto móvil y Gamepad virtual (Capacitor 7 + React/TypeScript + proyecto Android).
* `releases/` — Binarios compilados por versión (`v1.0.0` .. `v1.3.0`) y última versión estable en la raíz de `releases/`.

## Flujo de desarrollo

1. Haz un fork del repositorio y crea una rama descriptiva (`fix/...`, `feat/...`).
2. Verifica que no incluyes rutas absolutas personales, direcciones IP de tu red local, archivos `.keystore` ni credenciales antes de hacer commit.
3. Prueba tus cambios antes de abrir el PR:
   * Backend Rust: `cargo test` dentro de `wintv-app/src-tauri/`.
   * Frontend WinTV: `npm.cmd run build` dentro de `wintv-app/`.
   * Control remoto móvil: `npm.cmd run build` dentro de `wintv-remote/`.
4. Abre un Pull Request explicando qué problema resuelve y cómo verificarlo.
