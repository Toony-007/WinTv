import { useCallback, useEffect, useMemo, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { QRCodeSVG } from "qrcode.react";
import {
  Tv,
  Gamepad2,
  PlaySquare,
  Smartphone,
  Settings,
  Home,
  MousePointer2,
  Sparkles,
  Download,
  Power,
  RefreshCw,
  Maximize2,
  Plus,
  Trash2,
  Play,
  Square,
  Monitor,
  Minus,
  X,
  Volume2,
} from "lucide-react";
import { BrandCardArt } from "./components/BrandCardArt";
import { focusFirstContentElement, useSpatialNav, NavCommand } from "./hooks/useSpatialNav";
import { DashboardData, FocusedPreview, GamepadInfo, NavTab } from "./types";

const TABS: { id: NavTab; label: string; icon: typeof Home }[] = [
  { id: "home", label: "Inicio", icon: Home },
  { id: "games", label: "Juegos PC", icon: Gamepad2 },
  { id: "streaming", label: "Streaming", icon: PlaySquare },
  { id: "android", label: "Android TV", icon: Sparkles },
  { id: "remote", label: "Control Celular", icon: Smartphone },
  { id: "settings", label: "Ajustes", icon: Settings },
];

export default function App() {
  const [data, setData] = useState<DashboardData | null>(null);
  const [tab, setTab] = useState<NavTab>("home");
  const [clock, setClock] = useState<string>("");
  const [toast, setToast] = useState<string | null>(null);
  const [preview, setPreview] = useState<FocusedPreview>({
    title: "WinTV Smart Hub",
    subtitle: "Juegos de PC nativos, Streaming TV y Google TV con Play Store en un solo lugar.",
    badge: "Windows TV",
    accent: "#38bdf8",
    artwork: null,
  });

  const [customName, setCustomName] = useState("");
  const [customPath, setCustomPath] = useState("");
  const [apkPath, setApkPath] = useState("");
  const [isFullscreen, setIsFullscreen] = useState(true);

  const showToast = useCallback((msg: string) => {
    setToast(msg);
    setTimeout(() => {
      setToast((prev) => (prev === msg ? null : prev));
    }, 3400);
  }, []);

  const refreshData = useCallback(async () => {
    try {
      const res = await invoke<DashboardData>("get_dashboard_data");
      setData(res);
      setPreview((prev) => {
        if (prev.title !== "WinTV Smart Hub") return prev;
        if (res.games.length > 0) {
          const top = res.games[res.games.length - 1];
          return {
            title: top.name,
            subtitle: `Listo para jugar al 100% nativo desde ${top.source.toUpperCase()}`,
            badge: top.source.toUpperCase(),
            accent: top.accent || "#38bdf8",
            artwork: top.hero_artwork || top.artwork,
            launchKind: "game",
            launchId: top.id,
          };
        }
        const yt = res.config.streaming_apps[0];
        if (yt) {
          return {
            title: yt.name,
            subtitle: yt.subtitle,
            badge: "Streaming TV",
            accent: yt.accent,
            launchKind: "streaming",
            launchId: yt.id,
          };
        }
        return prev;
      });
    } catch (e) {
      showToast(`Error cargando datos: ${String(e)}`);
    }
  }, [showToast]);

  useEffect(() => {
    refreshData().then(() => {
      setTimeout(() => focusFirstContentElement(), 120);
    });
    const timer = setInterval(() => {
      const now = new Date();
      setClock(
        now.toLocaleTimeString("es-ES", {
          hour: "2-digit",
          minute: "2-digit",
        })
      );
    }, 1000);
    return () => clearInterval(timer);
  }, [refreshData]);

  useEffect(() => {
    setTimeout(() => focusFirstContentElement(), 80);
  }, [tab]);

  useEffect(() => {
    const id = setInterval(async () => {
      try {
        const st = await invoke<DashboardData["android_status"]>("android_get_status");
        setData((prev) => (prev ? { ...prev, android_status: st } : prev));
      } catch {
        // ignore
      }
    }, 5000);
    return () => clearInterval(id);
  }, []);

  const handleExtraNav = useCallback((cmd: NavCommand) => {
    if (cmd === "home" || cmd === "back") {
      setTab("home");
    } else if (cmd === "menu") {
      setTab("settings");
    } else if (cmd === "tab_left") {
      setTab((prev) => {
        const i = TABS.findIndex((t) => t.id === prev);
        return TABS[(i - 1 + TABS.length) % TABS.length].id;
      });
    } else if (cmd === "tab_right") {
      setTab((prev) => {
        const i = TABS.findIndex((t) => t.id === prev);
        return TABS[(i + 1) % TABS.length].id;
      });
    }
  }, []);

  const navDispatch = useSpatialNav(handleExtraNav);

  useEffect(() => {
    const unlisteners: Array<() => void> = [];

    listen<string>("remote-nav", (e) => {
      navDispatch(e.payload as NavCommand);
    }).then((u) => unlisteners.push(u));

    listen<number>("gamepad-status", (e) => {
      setData((prev) => (prev ? { ...prev, gamepad_count: e.payload } : prev));
    }).then((u) => unlisteners.push(u));

    listen<GamepadInfo>("gamepad-info", (e) => {
      setData((prev) =>
        prev
          ? {
              ...prev,
              gamepad_count: e.payload.count,
              gamepad_name: e.payload.name,
              gamepad_kind: e.payload.kind,
            }
          : prev
      );
      if (e.payload.count > 0 && e.payload.name) {
        showToast(`Mando conectado: ${e.payload.name}`);
      }
    }).then((u) => unlisteners.push(u));

    listen<boolean>("air-mouse-status", (e) => {
      setData((prev) => (prev ? { ...prev, air_mouse: e.payload } : prev));
      showToast(e.payload ? "Modo Ratón (Air-Mouse) activado" : "Modo Ratón desactivado");
    }).then((u) => unlisteners.push(u));

    listen<number>("remote-clients", (e) => {
      setData((prev) =>
        prev ? { ...prev, pairing: { ...prev.pairing, clients_connected: e.payload } } : prev
      );
    }).then((u) => unlisteners.push(u));

    listen<string>("remote-text", (e) => {
      const active = document.activeElement as HTMLInputElement | null;
      if (active && active.tagName === "INPUT") {
        const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")?.set;
        setter?.call(active, active.value + e.payload);
        active.dispatchEvent(new Event("input", { bubbles: true }));
      }
    }).then((u) => unlisteners.push(u));

    const onResize = () => {
      getCurrentWindow()
        .isFullscreen()
        .then(setIsFullscreen)
        .catch(() => {});
    };
    onResize();
    window.addEventListener("resize", onResize);

    return () => {
      unlisteners.forEach((u) => u());
      window.removeEventListener("resize", onResize);
    };
  }, [navDispatch, showToast]);

  const launchItem = async (kind: string, id: string, label?: string) => {
    try {
      if (label) showToast(`Abriendo ${label}...`);
      const msg = await invoke<string>("launch_item", { kind, id });
      showToast(msg);
      setTimeout(refreshData, 2200);
    } catch (e) {
      showToast(String(e));
    }
  };

  const handleAddCustom = async () => {
    if (!customName.trim() || !customPath.trim()) {
      showToast("Ingresa un nombre y la ruta al .exe o URL");
      return;
    }
    try {
      const updated = await invoke<DashboardData["games"]>("add_custom_app", {
        name: customName.trim(),
        path: customPath.trim(),
        args: null,
      });
      setData((prev) => (prev ? { ...prev, games: updated } : prev));
      setCustomName("");
      setCustomPath("");
      showToast("Aplicación añadida a WinTV");
    } catch (e) {
      showToast(String(e));
    }
  };

  const handleRemoveCustom = async (id: string) => {
    try {
      const updated = await invoke<DashboardData["games"]>("remove_custom_app", { id });
      setData((prev) => (prev ? { ...prev, games: updated } : prev));
      showToast("Acceso eliminado");
    } catch (e) {
      showToast(String(e));
    }
  };

  const handleInstallApk = async () => {
    if (!apkPath.trim()) {
      showToast("Escribe la ruta completa al archivo .apk");
      return;
    }
    try {
      showToast("Instalando APK en Android TV...");
      const res = await invoke<string>("android_install_apk", { apkPath: apkPath.trim() });
      showToast(res);
      setApkPath("");
      refreshData();
    } catch (e) {
      showToast(String(e));
    }
  };

  const ambientStyle = useMemo(
    () => ({
      background: `radial-gradient(circle at 70% 18%, ${preview.accent}33, transparent 52%)`,
    }),
    [preview.accent]
  );

  const streaming = data?.config.streaming_apps ?? [];
  const games = data?.games ?? [];
  const androidApps = data?.android_apps ?? [];
  const androidStatus = data?.android_status;
  const isPs = data?.gamepad_kind === "playstation";

  const gamepadLabel = useMemo(() => {
    if (!data || data.gamepad_count === 0) return "Sin mando";
    if (data.gamepad_kind === "playstation") return "PS4 / DualShock";
    if (data.gamepad_kind === "xbox") return "Mando Xbox";
    return data.gamepad_name || `${data.gamepad_count} Mando`;
  }, [data]);

  return (
    <div className="tv-shell">
      <div className="tv-ambient" style={ambientStyle} />

      <header className="tv-topbar">
        <div className="tv-brand">
          <div className="tv-brand-badge">
            <Tv size={20} color="#fff" />
          </div>
          <span>WinTV</span>
          <span className="tv-brand-ver">v{data?.version || "1.3.0"}</span>
        </div>

        <nav className="tv-nav" aria-label="Menú principal">
          {TABS.map((t) => {
            const Icon = t.icon;
            return (
              <button
                key={t.id}
                data-nav="true"
                className={`tv-nav-btn ${tab === t.id ? "active" : ""}`}
                onClick={() => setTab(t.id)}
              >
                <Icon size={16} />
                {t.label}
              </button>
            );
          })}
        </nav>

        <div className="tv-status-group">
          {data?.air_mouse && (
            <span className="status-pill warn">
              <MousePointer2 size={14} /> Air-Mouse
            </span>
          )}
          <span
            className={`status-pill ${
              (data?.gamepad_count ?? 0) > 0 ? (isPs ? "ps" : "ok") : ""
            }`}
          >
            <Gamepad2 size={14} />
            {gamepadLabel}
          </span>
          <span className={`status-pill ${(data?.pairing.clients_connected ?? 0) > 0 ? "ok" : ""}`}>
            <Smartphone size={14} />
            {(data?.pairing.clients_connected ?? 0) > 0
              ? `${data?.pairing.clients_connected} Celular`
              : "QR"}
          </span>
          <span className="tv-clock">{clock}</span>

          <div className="tv-win-controls">
            <button
              className="win-ctrl-btn"
              title="Mover a otra pantalla"
              onClick={() =>
                invoke<string>("move_wintv_next_monitor")
                  .then(showToast)
                  .catch((e) => showToast(String(e)))
              }
            >
              <Monitor size={15} />
            </button>
            {isFullscreen && (
              <button
                className="win-ctrl-btn"
                title="Minimizar WinTV"
                onClick={() => invoke("power_action", { action: "minimize" })}
              >
                <Minus size={15} />
              </button>
            )}
            <button
              className="win-ctrl-btn"
              title="Alternar Ventana / Pantalla Completa (F11)"
              onClick={() =>
                invoke<boolean>("toggle_fullscreen")
                  .then(setIsFullscreen)
                  .catch(() => {})
              }
            >
              <Maximize2 size={15} />
            </button>
            {isFullscreen && (
              <button
                className="win-ctrl-btn close"
                title="Salir de WinTV"
                onClick={() => invoke("power_action", { action: "exit" })}
              >
                <X size={15} />
              </button>
            )}
          </div>
        </div>
      </header>

      <main className="tv-content">
        {tab === "home" && (
          <>
            <section className="hero-banner">
              {preview.artwork && <img className="hero-art" src={preview.artwork} alt="" />}
              <div className="hero-vignette" />
              <div className="hero-info">
                <span className="hero-tag">{preview.badge}</span>
                <h1 className="hero-title">{preview.title}</h1>
                <p className="hero-subtitle">{preview.subtitle}</p>
                {preview.launchKind && preview.launchId && (
                  <button
                    data-nav="true"
                    className="tv-action-btn primary"
                    onClick={() =>
                      launchItem(preview.launchKind!, preview.launchId!, preview.title)
                    }
                  >
                    <Play size={16} /> Abrir ahora
                  </button>
                )}
              </div>
              <div className="hero-hints">
                {isPs ? (
                  <>
                    <span>PS4: ✕ Abrir · ○ Atrás · L1/R1 Pestañas · Options F11</span>
                    <span>Botón PS = WinTV · Share = Home Google TV · Touchpad = Ratón</span>
                  </>
                ) : (
                  <>
                    <span>Mando: A Abrir · B Atrás · LB/RB Pestañas · F11 Ventana</span>
                    <span>Back+Start = Volver a WinTV · LB+RB+Back = Air-Mouse</span>
                  </>
                )}
              </div>
            </section>

            <section className="section-block">
              <div className="section-header">
                <h2 className="section-title">
                  <PlaySquare size={18} color="#38bdf8" /> Streaming &amp; TV en vivo
                </h2>
              </div>
              <div className="carousel-row">
                {streaming.map((app) => (
                  <button
                    key={app.id}
                    data-nav="true"
                    className="tv-card"
                    onClick={() => launchItem("streaming", app.id, app.name)}
                    onFocus={() =>
                      setPreview({
                        title: app.name,
                        subtitle: app.subtitle,
                        badge: app.local_exe ? "App PC Nativa" : "Streaming TV",
                        accent: app.accent,
                        artwork: null,
                        launchKind: "streaming",
                        launchId: app.id,
                      })
                    }
                  >
                    <BrandCardArt id={app.id} name={app.name} accent={app.accent} />
                    <div className="tv-card-accent" style={{ background: app.accent }} />
                    <div className="tv-card-scrim" />
                    <div className="tv-card-body">
                      <span className="tv-card-badge">{app.category}</span>
                      <h3 className="tv-card-title">{app.name}</h3>
                      <p className="tv-card-sub">{app.subtitle}</p>
                    </div>
                  </button>
                ))}
              </div>
            </section>

            <section className="section-block">
              <div className="section-header">
                <h2 className="section-title">
                  <Gamepad2 size={18} color="#a855f7" /> Tus Juegos de PC ({games.length})
                </h2>
              </div>
              <div className="carousel-row">
                {games.length === 0 && (
                  <button
                    data-nav="true"
                    className="tv-card"
                    onClick={() => setTab("settings")}
                    onFocus={() =>
                      setPreview({
                        title: "Agregar juegos o programas",
                        subtitle: "No se detectaron juegos aún. Añade cualquier .exe en Ajustes.",
                        badge: "PC Gaming",
                        accent: "#a855f7",
                      })
                    }
                  >
                    <BrandCardArt id="custom-add" name="+" accent="#a855f7" />
                    <div className="tv-card-accent" style={{ background: "#a855f7" }} />
                    <div className="tv-card-scrim" />
                    <div className="tv-card-body">
                      <span className="tv-card-badge">Acceso rápido</span>
                      <h3 className="tv-card-title">Agregar juego / .EXE</h3>
                      <p className="tv-card-sub">Configura tus accesos directos</p>
                    </div>
                  </button>
                )}
                {games.map((g) => (
                  <button
                    key={g.id}
                    data-nav="true"
                    className="tv-card"
                    onClick={() => launchItem("game", g.id, g.name)}
                    onFocus={() =>
                      setPreview({
                        title: g.name,
                        subtitle: `Ejecutar nativamente en Windows (${g.source.toUpperCase()})`,
                        badge: g.source.toUpperCase(),
                        accent: g.accent,
                        artwork: g.hero_artwork || g.artwork,
                        launchKind: "game",
                        launchId: g.id,
                      })
                    }
                  >
                    <BrandCardArt id={g.id} name={g.name} accent={g.accent} />
                    {g.artwork && (
                      <img
                        className="tv-card-img"
                        src={g.artwork}
                        alt={g.name}
                        onError={(e) => {
                          (e.currentTarget as HTMLImageElement).style.display = "none";
                        }}
                      />
                    )}
                    <div className="tv-card-accent" style={{ background: g.accent }} />
                    <div className="tv-card-scrim" />
                    <div className="tv-card-body">
                      <span className="tv-card-badge">{g.source}</span>
                      <h3 className="tv-card-title">{g.name}</h3>
                      <p className="tv-card-sub">Rendimiento nativo PC</p>
                    </div>
                  </button>
                ))}
              </div>
            </section>

            <section className="section-block">
              <div className="section-header">
                <h2 className="section-title">
                  <Sparkles size={18} color="#34d399" /> Android TV &amp; Google Play Store
                </h2>
              </div>
              <div className="carousel-row">
                <button
                  data-nav="true"
                  className="tv-card"
                  onClick={() => launchItem("android_tv", "start", "Android TV")}
                  onFocus={() =>
                    setPreview({
                      title: "Entorno Google TV / Android TV",
                      subtitle: androidStatus?.running
                        ? "Android TV activo — pulsa F11 para alternar modo ventana o mover entre pantallas"
                        : "Inicia el sistema Google TV oficial con audio calibrado y aceleración GPU",
                      badge: "Google TV Engine",
                      accent: "#10b981",
                      launchKind: "android_tv",
                      launchId: "start",
                    })
                  }
                >
                  <BrandCardArt id="google-tv" name="Google TV" accent="#10b981" />
                  <div className="tv-card-accent" style={{ background: "#10b981" }} />
                  <div className="tv-card-scrim" />
                  <div className="tv-card-body">
                    <span className="tv-card-badge">
                      {androidStatus?.running ? "ACTIVO" : "LISTO"}
                    </span>
                    <h3 className="tv-card-title">Entorno Android TV</h3>
                    <p className="tv-card-sub">F11 Ventana / Pantalla Completa</p>
                  </div>
                </button>

                {androidApps.map((a) => (
                  <button
                    key={a.package}
                    data-nav="true"
                    className="tv-card"
                    onClick={() =>
                      launchItem(a.is_store ? "play_store" : "android", a.package, a.name)
                    }
                    onFocus={() =>
                      setPreview({
                        title: a.name,
                        subtitle: `Paquete Android: ${a.package}`,
                        badge: a.is_store ? "Play Store" : "App Android",
                        accent: a.is_store ? "#22c55e" : "#38bdf8",
                        launchKind: a.is_store ? "play_store" : "android",
                        launchId: a.package,
                      })
                    }
                  >
                    <BrandCardArt
                      id={a.package}
                      name={a.name}
                      accent={a.is_store ? "#22c55e" : "#38bdf8"}
                    />
                    <div
                      className="tv-card-accent"
                      style={{ background: a.is_store ? "#22c55e" : "#38bdf8" }}
                    />
                    <div className="tv-card-scrim" />
                    <div className="tv-card-body">
                      <span className="tv-card-badge">{a.is_store ? "Tienda" : "Android"}</span>
                      <h3 className="tv-card-title">{a.name}</h3>
                      <p className="tv-card-sub">{a.package}</p>
                    </div>
                  </button>
                ))}
              </div>
            </section>
          </>
        )}

        {tab === "games" && (
          <section>
            <div className="section-header">
              <h2 className="section-title">Biblioteca de Juegos y Programas PC</h2>
              <div className="btn-row">
                <button data-nav="true" className="tv-action-btn" onClick={refreshData}>
                  <RefreshCw size={16} /> Reescanear Steam / Epic
                </button>
                <button
                  data-nav="true"
                  className="tv-action-btn primary"
                  onClick={() => setTab("settings")}
                >
                  <Plus size={16} /> Añadir .EXE manual
                </button>
              </div>
            </div>
            <div className="grid-cards">
              {games.map((g) => (
                <button
                  key={g.id}
                  data-nav="true"
                  className="tv-card"
                  onClick={() => launchItem("game", g.id, g.name)}
                >
                  <BrandCardArt id={g.id} name={g.name} accent={g.accent} />
                  {g.artwork && (
                    <img
                      className="tv-card-img"
                      src={g.artwork}
                      alt={g.name}
                      onError={(e) => {
                        (e.currentTarget as HTMLImageElement).style.display = "none";
                      }}
                    />
                  )}
                  <div className="tv-card-accent" style={{ background: g.accent }} />
                  <div className="tv-card-scrim" />
                  <div className="tv-card-body">
                    <span className="tv-card-badge">{g.source}</span>
                    <h3 className="tv-card-title">{g.name}</h3>
                    <p className="tv-card-sub">{g.launch_target}</p>
                  </div>
                </button>
              ))}
            </div>
          </section>
        )}

        {tab === "streaming" && (
          <section>
            <div className="section-header">
              <h2 className="section-title">Streaming &amp; Navegación TV</h2>
            </div>
            <div className="grid-cards">
              {streaming.map((app) => (
                <button
                  key={app.id}
                  data-nav="true"
                  className="tv-card"
                  onClick={() => launchItem("streaming", app.id, app.name)}
                >
                  <BrandCardArt id={app.id} name={app.name} accent={app.accent} />
                  <div className="tv-card-accent" style={{ background: app.accent }} />
                  <div className="tv-card-scrim" />
                  <div className="tv-card-body">
                    <span className="tv-card-badge">{app.category}</span>
                    <h3 className="tv-card-title">{app.name}</h3>
                    <p className="tv-card-sub">{app.subtitle}</p>
                  </div>
                </button>
              ))}
            </div>
          </section>
        )}

        {tab === "android" && (
          <div className="panel-grid">
            <div className="panel">
              <h2>Motor Android TV &amp; Google Play Store</h2>
              <p>
                Estado SDK:{" "}
                <strong>{androidStatus?.sdk_found ? "Instalado" : "No detectado"}</strong> · Perfil{" "}
                <strong>{androidStatus?.avd_name}</strong>:{" "}
                <strong>{androidStatus?.avd_exists ? "Listo" : "Pendiente"}</strong> · Motor:{" "}
                <strong>{androidStatus?.running ? "En ejecución" : "Detenido"}</strong> · Audio
                WASAPI:{" "}
                <strong>
                  {androidStatus?.audio_bridge_active
                    ? "Activo (Sin Estática)"
                    : androidStatus?.scrcpy_found
                    ? "Listo"
                    : "No instalado"}
                </strong>
              </p>
              <div className="btn-row">
                <button
                  data-nav="true"
                  className="tv-action-btn primary"
                  onClick={() =>
                    invoke<string>("android_start")
                      .then((m) => {
                        showToast(m);
                        setTimeout(refreshData, 2500);
                      })
                      .catch((e) => showToast(String(e)))
                  }
                >
                  <Play size={16} /> Abrir Android TV
                </button>
                <button
                  data-nav="true"
                  className="tv-action-btn"
                  onClick={() =>
                    invoke<string>("android_home")
                      .then(showToast)
                      .catch((e) => showToast(String(e)))
                  }
                >
                  <Home size={16} /> Home Google TV
                </button>
                <button
                  data-nav="true"
                  className="tv-action-btn"
                  onClick={() => launchItem("play_store", "com.android.vending", "Play Store")}
                >
                  <Sparkles size={16} /> Play Store
                </button>
                <button
                  data-nav="true"
                  className="tv-action-btn"
                  onClick={() =>
                    invoke<boolean>("android_toggle_fullscreen")
                      .then((fs) => showToast(fs ? "Android TV: Pantalla completa" : "Android TV: Modo ventana"))
                      .catch((e) => showToast(String(e)))
                  }
                >
                  <Maximize2 size={16} /> Ventana / Fullscreen (F11)
                </button>
                <button
                  data-nav="true"
                  className="tv-action-btn"
                  onClick={() =>
                    invoke<string>("android_move_next_monitor")
                      .then(showToast)
                      .catch((e) => showToast(String(e)))
                  }
                >
                  <Monitor size={16} /> Mover a otra pantalla
                </button>
                <button
                  data-nav="true"
                  className="tv-action-btn"
                  onClick={() =>
                    invoke<string>("android_minimize")
                      .then(showToast)
                      .catch((e) => showToast(String(e)))
                  }
                >
                  <Minus size={16} /> Minimizar Android TV
                </button>
                <button
                  data-nav="true"
                  className="tv-action-btn primary"
                  onClick={() =>
                    invoke<string>("android_boost_audio")
                      .then(showToast)
                      .catch((e) => showToast(String(e)))
                  }
                >
                  <Volume2 size={16} /> Calibrar Audio Limpio
                </button>
                <button
                  data-nav="true"
                  className="tv-action-btn danger"
                  onClick={() =>
                    invoke<string>("android_stop")
                      .then((m) => {
                        showToast(m);
                        refreshData();
                      })
                      .catch((e) => showToast(String(e)))
                  }
                >
                  <Square size={16} /> Detener Android TV
                </button>
              </div>

              <h3>Calidad y Motor de Audio (Cero Estática)</h3>
              <p>
                Audio Digital WASAPI captura el audio PCM limpio directo de Android sin usar el
                driver ruidoso del emulador. Cambiar el motor aplica al reiniciar Android TV.
              </p>
              <div className="btn-row" style={{ marginBottom: 10 }}>
                {(
                  [
                    ["wasapi_digital", "Audio Digital WASAPI (Sin Estática)"],
                    ["dsound", "DirectSound"],
                    ["hda_legacy", "HDA Clásico"],
                    ["winaudio", "WinAudio"],
                  ] as const
                ).map(([mode, label]) => (
                  <button
                    key={mode}
                    data-nav="true"
                    className={`tv-action-btn ${
                      (data?.config.android_audio_mode || "wasapi_digital") === mode
                        ? "primary"
                        : ""
                    }`}
                    onClick={() => {
                      const lvl = data?.config.android_audio_level ?? 11;
                      invoke<string>("set_android_audio_settings", {
                        audioMode: mode,
                        audioLevel: lvl,
                      })
                        .then((m) => {
                          showToast(m);
                          refreshData();
                        })
                        .catch((e) => showToast(String(e)));
                    }}
                  >
                    {label}
                  </button>
                ))}
              </div>
              <div className="btn-row" style={{ marginBottom: 10 }}>
                {!androidStatus?.scrcpy_found && (
                  <button
                    data-nav="true"
                    className="tv-action-btn primary"
                    onClick={() => {
                      showToast("Descargando puente Audio Digital WASAPI (scrcpy)...");
                      invoke<string>("android_install_scrcpy")
                        .then((m) => {
                          showToast(m);
                          refreshData();
                        })
                        .catch((e) => showToast(String(e)));
                    }}
                  >
                    <Download size={16} /> Instalar Puente WASAPI (scrcpy)
                  </button>
                )}
                {androidStatus?.scrcpy_found && androidStatus?.adb_connected && (
                  <button
                    data-nav="true"
                    className="tv-action-btn"
                    onClick={() =>
                      invoke<string>("android_restart_audio_bridge")
                        .then((m) => {
                          showToast(m);
                          refreshData();
                        })
                        .catch((e) => showToast(String(e)))
                    }
                  >
                    <RefreshCw size={16} /> Reiniciar Puente Audio WASAPI
                  </button>
                )}
              </div>
              <div className="btn-row">
                {(
                  [
                    [9, "Suave (9/15)"],
                    [11, "Óptimo Limpio (11/15)"],
                    [13, "Alto (13/15)"],
                    [15, "Máximo (15/15)"],
                  ] as const
                ).map(([lvl, label]) => (
                  <button
                    key={lvl}
                    data-nav="true"
                    className={`tv-action-btn ${
                      (data?.config.android_audio_level ?? 11) === lvl ? "primary" : ""
                    }`}
                    onClick={() => {
                      const mode = data?.config.android_audio_mode || "wasapi_digital";
                      invoke<string>("set_android_audio_settings", {
                        audioMode: mode,
                        audioLevel: lvl,
                      })
                        .then((m) => {
                          showToast(m);
                          refreshData();
                        })
                        .catch((e) => showToast(String(e)));
                    }}
                  >
                    <Volume2 size={14} /> {label}
                  </button>
                ))}
              </div>
              {(!androidStatus?.sdk_found || !androidStatus?.avd_exists) && (
                <div style={{ marginTop: 16 }}>
                  <p>
                    ¿Usando WinTV en otro PC nuevo? Instala el motor Android TV + Play Store en 1
                    clic:
                  </p>
                  <button
                    data-nav="true"
                    className="tv-action-btn primary"
                    onClick={() =>
                      invoke<string>("android_portable_setup")
                        .then(showToast)
                        .catch((e) => showToast(String(e)))
                    }
                  >
                    <Download size={16} /> Instalar Motor Android TV Automáticamente
                  </button>
                </div>
              )}
            </div>

            <div className="panel">
              <h2>Instalar archivo .APK en Android TV</h2>
              <p>
                Además de la Google Play Store, puedes instalar cualquier APK directamente escribiendo
                su ruta en este PC.
              </p>
              <input
                className="tv-input"
                placeholder="Ej: C:\Users\TuUsuario\Downloads\app.apk"
                value={apkPath}
                onChange={(e) => setApkPath(e.target.value)}
              />
              <button data-nav="true" className="tv-action-btn primary" onClick={handleInstallApk}>
                <Download size={16} /> Instalar APK vía ADB
              </button>
            </div>
          </div>
        )}

        {tab === "remote" && data && (
          <div className="panel-grid">
            <div className="panel qr-panel">
              <div className="qr-box">
                <QRCodeSVG value={data.pairing.url} size={200} />
              </div>
              <div style={{ flex: "1 1 260px", minWidth: 0 }}>
                <h2>Controla WinTV y Android TV desde tu celular</h2>
                <p>
                  1. Conecta tu teléfono al mismo Wi-Fi de este PC.
                  <br />
                  2. Abre <strong>WinTV-Remote.apk</strong> (v{data.version}) y escanea este QR o
                  escribe la dirección:
                </p>
                <div
                  style={{
                    fontSize: 22,
                    fontWeight: 800,
                    color: "#38bdf8",
                    marginBottom: 10,
                  }}
                >
                  {data.pairing.ip}:{data.pairing.port}
                </div>
                <p>
                  También puedes abrir <code>{data.pairing.url}</code> directamente en el navegador
                  de cualquier teléfono sin instalar nada.
                </p>
                <span className="status-pill ok">
                  Dispositivos conectados ahora: {data.pairing.clients_connected}
                </span>
              </div>
            </div>
          </div>
        )}

        {tab === "settings" && (
          <div className="panel-grid">
            <div className="panel">
              <h2>Pantalla, Mando y Sistema (WinTV v{data?.version || "1.3.0"})</h2>
              <p>
                Mando detectado: <strong>{gamepadLabel}</strong>.
                <br />
                <strong>Controles PS4 / DualShock 4:</strong> ✕ Abrir · ○ Atrás · △ Buscar/Ajustes ·
                L1/R1 Pestañas / -10s +10s · <strong>Botón PS</strong> = Volver a WinTV ·{" "}
                <strong>Share</strong> = Home Google TV · <strong>Touchpad</strong> = Air-Mouse ·{" "}
                <strong>Options</strong> = Ventana F11 / Play-Pausa.
              </p>
              <div className="btn-row">
                <button
                  data-nav="true"
                  className="tv-action-btn"
                  onClick={() => invoke("toggle_fullscreen")}
                >
                  <Maximize2 size={16} /> Ventana / Fullscreen (F11)
                </button>
                <button
                  data-nav="true"
                  className="tv-action-btn"
                  onClick={() =>
                    invoke<string>("move_wintv_next_monitor")
                      .then(showToast)
                      .catch((e) => showToast(String(e)))
                  }
                >
                  <Monitor size={16} /> Mover WinTV a otra pantalla
                </button>
                <button
                  data-nav="true"
                  className="tv-action-btn"
                  onClick={() => invoke("toggle_air_mouse")}
                >
                  <MousePointer2 size={16} />{" "}
                  {data?.air_mouse ? "Desactivar Air-Mouse" : "Activar Air-Mouse"}
                </button>
                <button
                  data-nav="true"
                  className="tv-action-btn"
                  onClick={() => invoke("power_action", { action: "minimize" })}
                >
                  <Minus size={16} /> Minimizar a Windows
                </button>
                <button
                  data-nav="true"
                  className="tv-action-btn"
                  onClick={() => invoke("power_action", { action: "sleep" })}
                >
                  <Power size={16} /> Suspender PC
                </button>
                <button
                  data-nav="true"
                  className="tv-action-btn danger"
                  onClick={() => invoke("power_action", { action: "exit" })}
                >
                  <Power size={16} /> Salir de WinTV
                </button>
              </div>
            </div>

            <div className="panel">
              <h2>Agregar Juego o Programa (.EXE)</h2>
              <p>Añade emuladores, juegos fuera de Steam o programas de Windows.</p>
              <input
                className="tv-input"
                placeholder="Nombre (ej. RetroArch, Minecraft, Chrome)"
                value={customName}
                onChange={(e) => setCustomName(e.target.value)}
              />
              <input
                className="tv-input"
                placeholder="Ruta al .exe o URL (ej. C:\Juegos\game.exe)"
                value={customPath}
                onChange={(e) => setCustomPath(e.target.value)}
              />
              <button data-nav="true" className="tv-action-btn primary" onClick={handleAddCustom}>
                <Plus size={16} /> Guardar en WinTV
              </button>

              {(data?.config.custom_apps.length ?? 0) > 0 && (
                <div style={{ marginTop: 14, display: "flex", flexDirection: "column", gap: 8 }}>
                  {data?.config.custom_apps.map((c) => (
                    <div
                      key={c.id}
                      style={{
                        display: "flex",
                        justifyContent: "space-between",
                        alignItems: "center",
                        padding: "8px 12px",
                        background: "rgba(15,23,42,0.7)",
                        borderRadius: 10,
                      }}
                    >
                      <span>{c.name}</span>
                      <button
                        data-nav="true"
                        className="tv-action-btn danger"
                        style={{ padding: "6px 10px" }}
                        onClick={() => handleRemoveCustom(c.id)}
                      >
                        <Trash2 size={14} />
                      </button>
                    </div>
                  ))}
                </div>
              )}
            </div>
          </div>
        )}
      </main>

      {toast && <div className="toast">{toast}</div>}
    </div>
  );
}
