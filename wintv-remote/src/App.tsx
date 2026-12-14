/**
 * @file Aplicación móvil **WinTV Remote** (control TV, Air-Mouse/teclado, Gamepad Pro y catálogo LAN).
 *
 * Se comunica en tiempo real con el servidor Axum de WinTV mediante WebSockets (`ws://<ip>:8765/ws`)
 * y consulta estado/catálogo HTTP (`/api/info`, `/api/catalog`). Incluye segmentación limpia entre
 * **Android TV** y **WinTV PC**, historial de PCs recientes, guía visual en 2 pasos, keep-screen-on
 * en modo Mando y manejo nativo del botón Atrás de Android.
 */

import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  Tv,
  MousePointer2,
  Gamepad2,
  LayoutGrid,
  QrCode,
  Home,
  Undo2,
  Menu,
  Volume2,
  Volume1,
  VolumeX,
  Play,
  Send,
  Sparkles,
  Wifi,
  Settings,
  X,
  Search,
  Rewind,
  FastForward,
  Maximize2,
  Monitor,
  Minus,
  Captions,
  Layers,
} from "lucide-react";
import { Html5Qrcode } from "html5-qrcode";
import { ControllerSkin, GamepadView } from "./components/GamepadView";

type Tab = "tv" | "pad" | "gamepad" | "apps";
type ControlView = "android" | "wintv";
type CatalogFilter = "all" | "streaming" | "games" | "android";
type TargetMode = "auto" | "android" | "wintv";

interface CatalogResponse {
  streaming: Array<{ id: string; name: string; category: string; accent: string }>;
  games: Array<{ id: string; name: string; source: string; accent: string }>;
  android: Array<{ package: string; name: string; is_store: boolean }>;
}

interface ServerInfo {
  host: string;
  version: string;
  android_running: boolean;
}

declare global {
  interface Window {
    WinTVNative?: {
      setOrientation: (mode: "landscape" | "portrait" | "auto") => void;
      setKeepScreenOn?: (enabled: boolean) => void;
    };
    WinTVOnBack?: () => "handled" | "exit";
  }
}

const STORAGE_KEY = "wintv_server_url";
const RECENT_PCS_KEY = "wintv_recent_pcs";

/** Carga hasta 3 URLs de PCs guardadas recientemente para reconectar con un toque. */
function loadRecentPcs(): string[] {
  try {
    const raw = localStorage.getItem(RECENT_PCS_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? parsed.filter((x) => typeof x === "string").slice(0, 3) : [];
  } catch {
    return [];
  }
}

/** Normaliza dirección IP o URL ingresada añadiendo esquema `http://` y puerto `:8765` si faltan. */
function normalizeBaseUrl(raw: string): string {
  let clean = raw.trim();
  if (!clean) return "";
  if (!/^https?:\/\//i.test(clean)) {
    clean = `http://${clean}`;
  }
  if (!/:\d+$/.test(clean.replace(/^https?:\/\//i, ""))) {
    clean = `${clean}:8765`;
  }
  return clean.replace(/\/+$/, "");
}

export default function App() {
  const [tab, setTab] = useState<Tab>("tv");
  const [controlView, setControlView] = useState<ControlView>("android");
  const [target, setTarget] = useState<TargetMode>("auto");
  const [serverInput, setServerInput] = useState<string>(
    () => localStorage.getItem(STORAGE_KEY) || ""
  );
  const [baseUrl, setBaseUrl] = useState<string>(() => localStorage.getItem(STORAGE_KEY) || "");
  const [connected, setConnected] = useState(false);
  const [showConnectModal, setShowConnectModal] = useState<boolean>(
    () => !localStorage.getItem(STORAGE_KEY)
  );
  const [scanning, setScanning] = useState(false);
  const [textInput, setTextInput] = useState("");
  const [catalog, setCatalog] = useState<CatalogResponse | null>(null);
  const [filter, setFilter] = useState<CatalogFilter>("all");
  const [searchQuery, setSearchQuery] = useState("");
  const [hwGamepadName, setHwGamepadName] = useState<string | null>(null);
  const [skin, setSkin] = useState<ControllerSkin>("ps");
  const [landscape, setLandscape] = useState(false);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);
  const [serverInfo, setServerInfo] = useState<ServerInfo | null>(null);
  const [actionToast, setActionToast] = useState<string | null>(null);
  const [recentPcs, setRecentPcs] = useState<string[]>(loadRecentPcs);

  const wsRef = useRef<WebSocket | null>(null);
  const toastTimerRef = useRef<number | null>(null);
  const lastBackExitRef = useRef<number>(0);
  const lastTouch = useRef<{ x: number; y: number; moved: boolean } | null>(null);
  const lastScrollY = useRef<number | null>(null);
  const lastMoveSent = useRef<number>(0);

  /** Dispara vibración corta háptica si el dispositivo la soporta. */
  const vibe = useCallback((ms = 12) => {
    if (navigator.vibrate) navigator.vibrate(ms);
  }, []);

  /** Muestra un aviso breve flotante sobre la navegación inferior sin apilar timers. */
  const notifyAction = useCallback((msg: string) => {
    setActionToast(msg);
    if (toastTimerRef.current !== null) {
      window.clearTimeout(toastTimerRef.current);
    }
    toastTimerRef.current = window.setTimeout(() => {
      setActionToast(null);
      toastTimerRef.current = null;
    }, 2200);
  }, []);

  /** Consulta `/api/info` para conocer el nombre del PC y si Android TV está encendido. */
  const fetchServerInfo = useCallback(async () => {
    if (!baseUrl) return;
    try {
      const res = await fetch(`${baseUrl}/api/info`);
      const info = (await res.json()) as ServerInfo;
      setServerInfo(info);
    } catch {
      // Ignoramos errores transitorios cuando el PC aún está iniciando.
    }
  }, [baseUrl]);

  /** Envía un comando JSON al servidor WebSocket adjuntando target explícito o modo actual. */
  const sendCmd = useCallback(
    (payload: Record<string, unknown>, explicitTarget?: "android" | "wintv") => {
      const ws = wsRef.current;
      if (ws && ws.readyState === WebSocket.OPEN) {
        const finalTarget = explicitTarget ?? (target === "auto" ? undefined : target);
        const enriched = finalTarget ? { ...payload, target: finalTarget } : payload;
        ws.send(JSON.stringify(enriched));
      }
    },
    [target]
  );

  /** Guarda la URL del PC en historial reciente y abre la conexión activa. */
  const connectTo = useCallback((rawUrl: string) => {
    const normalized = normalizeBaseUrl(rawUrl);
    if (!normalized) return;
    localStorage.setItem(STORAGE_KEY, normalized);
    setRecentPcs((prev) => {
      const next = [normalized, ...prev.filter((u) => u !== normalized)].slice(0, 3);
      localStorage.setItem(RECENT_PCS_KEY, JSON.stringify(next));
      return next;
    });
    setServerInput(normalized.replace(/^https?:\/\//, ""));
    setBaseUrl(normalized);
    setShowConnectModal(false);
  }, []);

  useEffect(() => {
    if (!baseUrl) return;
    let closedByUs = false;
    let retryTimer: number | undefined;

    const openWs = () => {
      const wsUrl = baseUrl.replace(/^http/i, "ws") + "/ws";
      try {
        const ws = new WebSocket(wsUrl);
        wsRef.current = ws;
        ws.onopen = () => {
          setConnected(true);
          setStatusMsg(null);
          fetchServerInfo();
        };
        ws.onclose = () => {
          setConnected(false);
          if (!closedByUs) {
            retryTimer = window.setTimeout(openWs, 2000);
          }
        };
        ws.onerror = () => {
          setConnected(false);
        };
      } catch {
        setConnected(false);
      }
    };

    openWs();
    const heartbeat = window.setInterval(() => {
      const ws = wsRef.current;
      if (ws && ws.readyState === WebSocket.OPEN) {
        ws.send(JSON.stringify({ type: "ping" }));
      }
    }, 20000);
    const infoPoll = window.setInterval(() => {
      fetchServerInfo();
    }, 15000);

    return () => {
      closedByUs = true;
      if (retryTimer) clearTimeout(retryTimer);
      window.clearInterval(heartbeat);
      window.clearInterval(infoPoll);
      wsRef.current?.close();
    };
  }, [baseUrl, fetchServerInfo]);

  const loadCatalog = useCallback(async () => {
    if (!baseUrl) return;
    try {
      const res = await fetch(`${baseUrl}/api/catalog`);
      const json = (await res.json()) as CatalogResponse;
      setCatalog(json);
    } catch {
      setStatusMsg("No se pudo obtener el catálogo del PC.");
    }
  }, [baseUrl]);

  useEffect(() => {
    if (tab === "apps" && connected) {
      loadCatalog();
    }
  }, [tab, connected, loadCatalog]);

  // Mantener la pantalla encendida en modo Mando Pro para no interrumpir partidas.
  useEffect(() => {
    window.WinTVNative?.setKeepScreenOn?.(tab === "gamepad");
    return () => {
      window.WinTVNative?.setKeepScreenOn?.(false);
    };
  }, [tab]);

  // Manejo intuitivo del botón/gesto Atrás de Android: cierra modal -> vuelve a Control -> doble toque para salir.
  useEffect(() => {
    window.WinTVOnBack = () => {
      if (showConnectModal) {
        setScanning(false);
        setShowConnectModal(false);
        return "handled";
      }
      if (tab !== "tv") {
        if (landscape) {
          setLandscape(false);
          window.WinTVNative?.setOrientation("portrait");
        }
        setTab("tv");
        return "handled";
      }
      const now = Date.now();
      if (now - lastBackExitRef.current < 1800) {
        return "exit";
      }
      lastBackExitRef.current = now;
      notifyAction("Pulsa Atrás otra vez para salir");
      return "handled";
    };
    return () => {
      delete window.WinTVOnBack;
    };
  }, [showConnectModal, tab, landscape, notifyAction]);

  const handleSelectTab = (next: Tab) => {
    if (next !== "gamepad" && landscape) {
      setLandscape(false);
      window.WinTVNative?.setOrientation("portrait");
    }
    setTab(next);
  };

  const toggleLandscape = () => {
    const next = !landscape;
    setLandscape(next);
    window.WinTVNative?.setOrientation(next ? "landscape" : "portrait");
  };

  const cycleTarget = () => {
    vibe();
    setTarget((prev) => (prev === "auto" ? "android" : prev === "android" ? "wintv" : "auto"));
  };

  useEffect(() => {
    let prevBtns: boolean[] = [];
    let lastDir = 0;

    const timer = window.setInterval(() => {
      const gps = navigator.getGamepads ? navigator.getGamepads() : [];
      const gp = gps.find((g) => g && g.connected);
      if (!gp) {
        setHwGamepadName(null);
        return;
      }
      setHwGamepadName(gp.id);
      const btns = gp.buttons.map((b) => b.pressed);
      const just = (i: number) => btns[i] && !prevBtns[i];

      if (just(0)) sendCmd({ type: "dpad", action: "ok" });
      if (just(1)) sendCmd({ type: "dpad", action: "back" });
      if (just(3)) sendCmd({ type: "dpad", action: "menu" });
      if (just(8) && btns[9]) sendCmd({ type: "dpad", action: "home" });
      if (just(8) && !btns[9]) sendCmd({ type: "dpad", action: "android_home" });
      if (just(4)) sendCmd({ type: "dpad", action: "tab_left" });
      if (just(5)) sendCmd({ type: "dpad", action: "tab_right" });

      const now = performance.now();
      if (now - lastDir > 165) {
        const axX = gp.axes[0] ?? 0;
        const axY = gp.axes[1] ?? 0;
        if (btns[12] || axY < -0.55) {
          sendCmd({ type: "dpad", action: "up" });
          lastDir = now;
        } else if (btns[13] || axY > 0.55) {
          sendCmd({ type: "dpad", action: "down" });
          lastDir = now;
        } else if (btns[14] || axX < -0.55) {
          sendCmd({ type: "dpad", action: "left" });
          lastDir = now;
        } else if (btns[15] || axX > 0.55) {
          sendCmd({ type: "dpad", action: "right" });
          lastDir = now;
        }
      }

      prevBtns = btns;
    }, 32);

    return () => clearInterval(timer);
  }, [sendCmd]);

  useEffect(() => {
    if (!scanning) return;
    const qr = new Html5Qrcode("qr-reader");
    qr.start(
      { facingMode: "environment" },
      { fps: 10, qrbox: { width: 220, height: 220 } },
      (decodedText) => {
        vibe(25);
        setScanning(false);
        qr.stop().catch(() => {});
        connectTo(decodedText);
      },
      () => {}
    ).catch((err) => {
      setStatusMsg(`Cámara no disponible: ${String(err)}`);
      setScanning(false);
    });

    return () => {
      qr.stop().catch(() => {});
    };
  }, [scanning, connectTo, vibe]);

  const dpad = (action: string, explicitTarget?: "android" | "wintv") => {
    vibe();
    sendCmd({ type: "dpad", action }, explicitTarget);
  };

  const media = (action: string, explicitTarget?: "android" | "wintv") => {
    vibe();
    sendCmd({ type: "media", action }, explicitTarget);
  };

  const winAction = (action: string, explicitTarget?: "android" | "wintv") => {
    vibe();
    sendCmd({ type: "window", action }, explicitTarget);
  };

  const launch = (kind: string, id: string) => {
    vibe(18);
    sendCmd({ type: "launch", kind, id });
  };

  const sendText = () => {
    if (!textInput.trim()) return;
    vibe();
    sendCmd({ type: "text", value: textInput });
    setTextInput("");
  };

  const filteredItems = useMemo(() => {
    if (!catalog) return [];
    const q = searchQuery.trim().toLowerCase();
    const out: Array<{ title: string; sub: string; kind: string; id: string; accent: string; actionLabel: string }> = [];

    if (filter === "all" || filter === "streaming") {
      catalog.streaming.forEach((s) =>
        out.push({
          title: s.name,
          sub: s.category,
          kind: "streaming",
          id: s.id,
          accent: s.accent || "#0284c7",
          actionLabel: "Abrir",
        })
      );
    }
    if (filter === "all" || filter === "games") {
      catalog.games.forEach((g) =>
        out.push({
          title: g.name,
          sub: g.source.toUpperCase(),
          kind: "game",
          id: g.id,
          accent: g.accent || "#7c3aed",
          actionLabel: "Jugar",
        })
      );
    }
    if (filter === "all" || filter === "android") {
      catalog.android.forEach((a) =>
        out.push({
          title: a.name,
          sub: a.package,
          kind: a.is_store ? "play_store" : "android",
          id: a.package,
          accent: a.is_store ? "#16a34a" : "#0ea5e9",
          actionLabel: "Abrir",
        })
      );
    }

    if (!q) return out;
    return out.filter(
      (item) => item.title.toLowerCase().includes(q) || item.sub.toLowerCase().includes(q)
    );
  }, [catalog, filter, searchQuery]);

  return (
    <div className="app-shell">
      {actionToast && <div className="remote-toast">{actionToast}</div>}

      {!landscape && (
        <header className="topbar">
          <div className="brand">
            <Tv size={19} color="#38bdf8" />
            <span>WinTV</span>
            <span className="brand-ver">v2.2</span>
          </div>
          <div className="topbar-right">
            {tab !== "tv" && tab !== "apps" && (
              <button className="target-pill" onClick={cycleTarget} title="Cambiar destino de control">
                {target === "auto" ? "Auto" : target === "android" ? "Android TV" : "WinTV"}
              </button>
            )}
            <button
              className={`status-chip ${connected ? "ok" : "off"}`}
              onClick={() => setShowConnectModal(true)}
            >
              <span className="status-dot" />
              <span>{connected ? "Conectado" : "Sin vínculo"}</span>
            </button>
            <button
              className="icon-btn"
              aria-label="Configurar conexión"
              onClick={() => setShowConnectModal(true)}
            >
              <Settings size={15} />
            </button>
          </div>
        </header>
      )}

      <main className={`main-area ${landscape ? "no-pad" : ""}`}>
        {!connected && !landscape && (
          <button
            className="android-state-bar"
            style={{ width: "100%", textAlign: "left", borderColor: "rgba(248, 113, 113, 0.4)" }}
            onClick={() => setShowConnectModal(true)}
          >
            <span style={{ color: "#fca5a5" }}>
              {baseUrl
                ? "Sin conexión con el PC. Toca aquí para escanear QR o cambiar PC."
                : "Toca aquí para conectar con WinTV en tu PC (QR o IP Wi-Fi)."}
            </span>
            <span className="status-chip off">Conectar</span>
          </button>
        )}

        {tab === "tv" && (
          <div className="tv-remote-layout">
            {/* Segmented View Switcher: Android TV vs WinTV PC */}
            <div className="control-segment">
              <button
                className={`segment-btn ${controlView === "android" ? "active-android" : ""}`}
                onClick={() => {
                  vibe(10);
                  setControlView("android");
                }}
              >
                <Sparkles size={15} /> Android TV
              </button>
              <button
                className={`segment-btn ${controlView === "wintv" ? "active-wintv" : ""}`}
                onClick={() => {
                  vibe(10);
                  setControlView("wintv");
                }}
              >
                <Monitor size={15} /> WinTV PC
              </button>
            </div>

            {controlView === "android" ? (
              <>
                <div className="android-state-bar">
                  <div>
                    <span
                      className={`android-state-dot ${
                        serverInfo?.android_running ? "on" : "off"
                      }`}
                    />
                    <strong>
                      {serverInfo?.android_running ? "Android TV activo" : "Android TV en espera"}
                    </strong>
                  </div>
                  {serverInfo?.android_running ? (
                    <button
                      className="btn compact"
                      onClick={() => {
                        launch("android_stop", "stop");
                        notifyAction("Deteniendo Android TV...");
                        window.setTimeout(fetchServerInfo, 2000);
                      }}
                    >
                      Apagar
                    </button>
                  ) : (
                    <button
                      className="btn compact emerald"
                      onClick={() => {
                        launch("android_tv", "start");
                        notifyAction("Encendiendo Android TV...");
                        window.setTimeout(fetchServerInfo, 3000);
                      }}
                    >
                      ▶ Encender Android TV
                    </button>
                  )}
                </div>

                <div className="grid-3">
                  <button
                    className="btn emerald"
                    onClick={() => {
                      dpad("android_home", "android");
                      notifyAction("Home Google TV");
                    }}
                  >
                    <Home size={15} /> Home TV
                  </button>
                  <button className="btn" onClick={() => dpad("recents", "android")}>
                    <Layers size={15} /> Recientes
                  </button>
                  <button
                    className="btn teal"
                    onClick={() => {
                      dpad("android_settings", "android");
                      notifyAction("Abriendo Ajustes TV");
                    }}
                  >
                    <Settings size={15} /> Ajustes TV
                  </button>
                </div>

                <div className="tv-wheel-wrap">
                  <div className="tv-wheel theme-android">
                    <div />
                    <button className="wheel-dir" onClick={() => dpad("up", "android")}>
                      ▲
                    </button>
                    <div />
                    <button className="wheel-dir" onClick={() => dpad("left", "android")}>
                      ◀
                    </button>
                    <button className="wheel-ok" onClick={() => dpad("ok", "android")}>
                      OK
                    </button>
                    <button className="wheel-dir" onClick={() => dpad("right", "android")}>
                      ▶
                    </button>
                    <div />
                    <button className="wheel-dir" onClick={() => dpad("down", "android")}>
                      ▼
                    </button>
                    <div />
                  </div>
                </div>

                <div className="grid-4">
                  <button className="btn" onClick={() => dpad("back", "android")}>
                    <Undo2 size={15} /> Atrás
                  </button>
                  <button className="btn" onClick={() => dpad("search", "android")}>
                    <Search size={15} /> Buscar
                  </button>
                  <button className="btn" onClick={() => dpad("menu", "android")}>
                    <Menu size={15} /> Menú
                  </button>
                  <button className="btn" onClick={() => media("captions", "android")}>
                    <Captions size={15} /> CC
                  </button>
                </div>

                <div className="grid-3">
                  <button className="btn" onClick={() => media("rewind", "android")}>
                    <Rewind size={15} /> -10s
                  </button>
                  <button className="btn" onClick={() => media("play_pause", "android")}>
                    <Play size={15} /> Play/Pausa
                  </button>
                  <button className="btn" onClick={() => media("fast_forward", "android")}>
                    <FastForward size={15} /> +10s
                  </button>
                </div>

                <div className="audio-panel">
                  <div className="audio-group">
                    <span className="audio-label">Audio Android TV</span>
                    <div className="grid-4">
                      <button className="btn compact" onClick={() => media("vol_down", "android")}>
                        <Volume1 size={14} /> -
                      </button>
                      <button className="btn compact" onClick={() => media("mute", "android")}>
                        <VolumeX size={14} /> Mute
                      </button>
                      <button className="btn compact" onClick={() => media("vol_up", "android")}>
                        <Volume2 size={14} /> +
                      </button>
                      <button
                        className="btn compact emerald"
                        onClick={() => {
                          vibe(18);
                          sendCmd({ type: "boost_android_audio" });
                          notifyAction("Volumen Android TV al 100%");
                        }}
                      >
                        100%
                      </button>
                    </div>
                  </div>
                  <div className="audio-group">
                    <span className="audio-label">Volumen Windows (PC)</span>
                    <div className="grid-3">
                      <button className="btn compact" onClick={() => media("vol_down", "wintv")}>
                        <Volume1 size={14} /> PC -
                      </button>
                      <button className="btn compact" onClick={() => media("mute", "wintv")}>
                        <VolumeX size={14} /> PC Mute
                      </button>
                      <button className="btn compact" onClick={() => media("vol_up", "wintv")}>
                        <Volume2 size={14} /> PC +
                      </button>
                    </div>
                  </div>
                </div>

                <div className="grid-4">
                  <button
                    className="btn compact"
                    onClick={() => launch("play_store", "com.android.vending")}
                  >
                    Play Store
                  </button>
                  <button className="btn compact" onClick={() => winAction("toggle_f11", "android")}>
                    <Maximize2 size={13} /> F11
                  </button>
                  <button className="btn compact" onClick={() => winAction("next_monitor", "android")}>
                    <Monitor size={13} /> Pantalla
                  </button>
                  <button className="btn compact" onClick={() => winAction("minimize", "android")}>
                    <Minus size={13} /> Min
                  </button>
                </div>
              </>
            ) : (
              <>
                <div className="grid-3">
                  <button className="btn primary" onClick={() => dpad("home", "wintv")}>
                    <Tv size={15} /> Inicio WinTV
                  </button>
                  <button className="btn" onClick={() => dpad("tab_left", "wintv")}>
                    ◀ Pestaña
                  </button>
                  <button className="btn" onClick={() => dpad("tab_right", "wintv")}>
                    Pestaña ▶
                  </button>
                </div>

                <div className="tv-wheel-wrap">
                  <div className="tv-wheel theme-wintv">
                    <div />
                    <button className="wheel-dir" onClick={() => dpad("up", "wintv")}>
                      ▲
                    </button>
                    <div />
                    <button className="wheel-dir" onClick={() => dpad("left", "wintv")}>
                      ◀
                    </button>
                    <button className="wheel-ok" onClick={() => dpad("ok", "wintv")}>
                      OK
                    </button>
                    <button className="wheel-dir" onClick={() => dpad("right", "wintv")}>
                      ▶
                    </button>
                    <div />
                    <button className="wheel-dir" onClick={() => dpad("down", "wintv")}>
                      ▼
                    </button>
                    <div />
                  </div>
                </div>

                <div className="grid-3">
                  <button className="btn" onClick={() => dpad("back", "wintv")}>
                    <Undo2 size={15} /> Atrás
                  </button>
                  <button className="btn" onClick={() => dpad("menu", "wintv")}>
                    <Settings size={15} /> Ajustes
                  </button>
                  <button className="btn" onClick={() => media("play_pause", "wintv")}>
                    <Play size={15} /> Play/Pausa
                  </button>
                </div>

                <div className="audio-panel">
                  <div className="audio-group">
                    <span className="audio-label">Volumen Windows (PC)</span>
                    <div className="grid-3">
                      <button className="btn compact" onClick={() => media("vol_down", "wintv")}>
                        <Volume1 size={14} /> Vol -
                      </button>
                      <button className="btn compact" onClick={() => media("mute", "wintv")}>
                        <VolumeX size={14} /> Mute
                      </button>
                      <button className="btn compact" onClick={() => media("vol_up", "wintv")}>
                        <Volume2 size={14} /> Vol +
                      </button>
                    </div>
                  </div>
                </div>

                <div className="grid-3">
                  <button className="btn" onClick={() => winAction("toggle_f11", "wintv")}>
                    <Maximize2 size={14} /> F11 Ventana
                  </button>
                  <button className="btn" onClick={() => winAction("next_monitor", "wintv")}>
                    <Monitor size={14} /> Pantalla
                  </button>
                  <button className="btn" onClick={() => winAction("minimize", "wintv")}>
                    <Minus size={14} /> Minimizar
                  </button>
                </div>

                <div className="grid-3">
                  <button className="btn emerald" onClick={() => launch("android_tv", "start")}>
                    Android TV
                  </button>
                  <button
                    className="btn"
                    onClick={() => launch("play_store", "com.android.vending")}
                  >
                    Play Store
                  </button>
                  <button className="btn" onClick={() => launch("streaming", "yt-tv")}>
                    YouTube TV
                  </button>
                </div>
              </>
            )}
          </div>
        )}

        {tab === "pad" && (
          <>
            <div className="input-row">
              <input
                className="text-input"
                value={textInput}
                onChange={(e) => setTextInput(e.target.value)}
                placeholder="Escribe en tu teclado y envía al TV..."
                onKeyDown={(e) => {
                  if (e.key === "Enter") sendText();
                }}
              />
              <button className="btn primary" onClick={sendText}>
                <Send size={16} />
              </button>
            </div>

            <div className="touchpad-row">
              <div
                className="touchpad"
                onTouchStart={(e) => {
                  const t = e.touches[0];
                  lastTouch.current = { x: t.clientX, y: t.clientY, moved: false };
                }}
                onTouchMove={(e) => {
                  const t = e.touches[0];
                  const prev = lastTouch.current;
                  if (!prev) return;
                  const dx = (t.clientX - prev.x) * 2.1;
                  const dy = (t.clientY - prev.y) * 2.1;
                  if (Math.abs(dx) > 1 || Math.abs(dy) > 1) {
                    prev.moved = true;
                    const now = performance.now();
                    if (now - lastMoveSent.current > 16) {
                      lastMoveSent.current = now;
                      sendCmd({ type: "mouse_move", dx, dy });
                    }
                  }
                  prev.x = t.clientX;
                  prev.y = t.clientY;
                }}
                onTouchEnd={() => {
                  if (lastTouch.current && !lastTouch.current.moved) {
                    vibe();
                    sendCmd({ type: "mouse_click", button: "left" });
                  }
                  lastTouch.current = null;
                }}
              >
                <MousePointer2 size={30} color="#38bdf8" />
                <span>Desliza para mover · Toca para clic</span>
              </div>

              <div
                className="scroll-rail"
                onTouchStart={(e) => {
                  lastScrollY.current = e.touches[0].clientY;
                }}
                onTouchMove={(e) => {
                  const y = e.touches[0].clientY;
                  if (lastScrollY.current !== null) {
                    const dy = (lastScrollY.current - y) * 3.0;
                    if (Math.abs(dy) > 2) {
                      sendCmd({ type: "scroll", dy });
                    }
                  }
                  lastScrollY.current = y;
                }}
                onTouchEnd={() => {
                  lastScrollY.current = null;
                }}
              >
                <span>▲</span>
                <span>Scroll</span>
                <span>▼</span>
              </div>
            </div>

            <div className="grid-4">
              <button className="btn" onClick={() => media("escape")}>
                ESC
              </button>
              <button className="btn" onClick={() => media("enter")}>
                Enter
              </button>
              <button className="btn" onClick={() => media("backspace")}>
                Borrar
              </button>
              <button className="btn" onClick={() => media("alt_f4")}>
                Alt+F4
              </button>
            </div>

            <div className="grid-3">
              <button
                className="btn"
                onClick={() => {
                  vibe();
                  sendCmd({ type: "mouse_click", button: "left" });
                }}
              >
                Clic Izq
              </button>
              <button
                className="btn"
                onClick={() => {
                  vibe();
                  sendCmd({ type: "toggle_air_mouse" });
                }}
              >
                Air-Mouse
              </button>
              <button
                className="btn"
                onClick={() => {
                  vibe();
                  sendCmd({ type: "mouse_click", button: "right" });
                }}
              >
                Clic Der
              </button>
            </div>
          </>
        )}

        {tab === "gamepad" && (
          <GamepadView
            skin={skin}
            onSkinChange={setSkin}
            landscape={landscape}
            onToggleLandscape={toggleLandscape}
            hwGamepadName={hwGamepadName}
            sendCmd={sendCmd}
            vibe={vibe}
          />
        )}

        {tab === "apps" && (
          <div style={{ display: "flex", flexDirection: "column", gap: 10 }}>
            <div className="input-row">
              <input
                className="text-input"
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
                placeholder="Buscar juego o app..."
              />
              <button className="btn" onClick={loadCatalog}>
                Actualizar
              </button>
            </div>

            <div className="chip-row">
              {(
                [
                  ["all", "Todos"],
                  ["streaming", "Streaming"],
                  ["games", "Juegos PC"],
                  ["android", "Android TV"],
                ] as const
              ).map(([id, label]) => (
                <button
                  key={id}
                  className={`chip ${filter === id ? "active" : ""}`}
                  onClick={() => setFilter(id)}
                >
                  {label}
                </button>
              ))}
            </div>

            {!catalog && (
              <div className="card">Conéctate al PC para cargar tus juegos y aplicaciones.</div>
            )}

            {filteredItems.map((item) => (
              <div key={`${item.kind}-${item.id}`} className="catalog-item">
                <div className="catalog-left">
                  <div className="catalog-badge" style={{ background: item.accent }}>
                    {item.title.slice(0, 2).toUpperCase()}
                  </div>
                  <div style={{ minWidth: 0 }}>
                    <div
                      style={{
                        fontWeight: 700,
                        whiteSpace: "nowrap",
                        overflow: "hidden",
                        textOverflow: "ellipsis",
                      }}
                    >
                      {item.title}
                    </div>
                    <div style={{ fontSize: 12, color: "#64748b" }}>{item.sub}</div>
                  </div>
                </div>
                <button className="btn primary" onClick={() => launch(item.kind, item.id)}>
                  {item.actionLabel}
                </button>
              </div>
            ))}
          </div>
        )}
      </main>

      {actionToast && <div className="remote-toast">{actionToast}</div>}

      {!landscape && (
        <nav className="bottom-nav">
          <button
            className={`nav-item ${tab === "tv" ? "active" : ""}`}
            onClick={() => handleSelectTab("tv")}
          >
            <Tv size={19} />
            <span>Control</span>
          </button>
          <button
            className={`nav-item ${tab === "pad" ? "active" : ""}`}
            onClick={() => handleSelectTab("pad")}
          >
            <MousePointer2 size={19} />
            <span>Ratón/Tec</span>
          </button>
          <button
            className={`nav-item ${tab === "gamepad" ? "active" : ""}`}
            onClick={() => handleSelectTab("gamepad")}
          >
            <Gamepad2 size={19} />
            <span>Mando</span>
          </button>
          <button
            className={`nav-item ${tab === "apps" ? "active" : ""}`}
            onClick={() => handleSelectTab("apps")}
          >
            <LayoutGrid size={19} />
            <span>Apps/Juegos</span>
          </button>
        </nav>
      )}

      {showConnectModal && (
        <div className="modal-backdrop">
          <div className="card" style={{ width: "100%", maxWidth: 400 }}>
            <div
              style={{
                display: "flex",
                alignItems: "center",
                justifyContent: "space-between",
                marginBottom: 12,
              }}
            >
              <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                <Wifi size={17} color="#38bdf8" />
                <strong>Conectar con WinTV en tu PC</strong>
              </div>
              <button className="icon-btn" onClick={() => setShowConnectModal(false)}>
                <X size={16} />
              </button>
            </div>
            <p style={{ fontSize: 12, color: "#94a3b8", margin: "0 0 10px", lineHeight: 1.4 }}>
              <strong>Paso 1:</strong> Conecta tu celular al mismo Wi-Fi de tu computador.
              <br />
              <strong>Paso 2:</strong> En WinTV ve a <strong>Ajustes</strong> (o pulsa{" "}
              <em>Conectar Celular</em>) y escanea el código QR.
            </p>
            <div className="input-row" style={{ marginBottom: 10 }}>
              <input
                className="text-input"
                value={serverInput}
                onChange={(e) => setServerInput(e.target.value)}
                placeholder="192.168.1.100:8765"
              />
              <button className="btn primary" onClick={() => connectTo(serverInput)}>
                Conectar
              </button>
            </div>
            <button
              className="btn"
              style={{ width: "100%" }}
              onClick={() => setScanning((s) => !s)}
            >
              <QrCode size={16} />
              {scanning ? "Cancelar escáner QR" : "Escanear QR de WinTV"}
            </button>
            {recentPcs.length > 0 && (
              <div style={{ marginTop: 12 }}>
                <div className="audio-label" style={{ marginBottom: 6 }}>
                  PCs conectados recientemente
                </div>
                <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
                  {recentPcs.map((pcUrl) => (
                    <button
                      key={pcUrl}
                      className="btn compact"
                      style={{ justifyContent: "space-between", padding: "8px 12px" }}
                      onClick={() => connectTo(pcUrl)}
                    >
                      <span>{pcUrl.replace(/^https?:\/\//, "")}</span>
                      <span style={{ color: "#38bdf8" }}>Reconectar</span>
                    </button>
                  ))}
                </div>
              </div>
            )}
            {scanning && <div id="qr-reader" style={{ marginTop: 12 }} />}
            {statusMsg && (
              <p style={{ color: "#fca5a5", fontSize: 12, marginTop: 8 }}>{statusMsg}</p>
            )}
          </div>
        </div>
      )}
    </div>
  );
}
