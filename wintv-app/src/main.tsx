/**
 * @file Punto de entrada del frontend de escritorio de WinTV (React 19 + Tauri v2).
 * Monta la interfaz Smart TV principal dentro de la ventana WebView2.
 */

import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import "./styles.css";

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>
);
