/**
 * @file Punto de entrada de la app móvil **WinTV Remote** (React 19 + Capacitor 7).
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
