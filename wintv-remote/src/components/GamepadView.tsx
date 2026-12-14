import { useEffect, useRef } from "react";
import { Maximize2, Minimize2, RotateCw } from "lucide-react";
import { VirtualStick } from "./VirtualStick";

export type ControllerSkin = "ps" | "x360" | "xone";

interface GamepadViewProps {
  skin: ControllerSkin;
  onSkinChange: (skin: ControllerSkin) => void;
  landscape: boolean;
  onToggleLandscape: () => void;
  hwGamepadName: string | null;
  sendCmd: (payload: Record<string, unknown>) => void;
  vibe: (ms?: number) => void;
}

export function GamepadView({
  skin,
  onSkinChange,
  landscape,
  onToggleLandscape,
  hwGamepadName,
  sendCmd,
  vibe,
}: GamepadViewProps) {
  const leftVec = useRef({ x: 0, y: 0 });
  const rightVec = useRef({ x: 0, y: 0 });

  useEffect(() => {
    let lastDirSent = 0;
    const id = window.setInterval(() => {
      const { x: lx, y: ly } = leftVec.current;
      const now = performance.now();
      if (now - lastDirSent > 160) {
        if (ly > 0.5) {
          sendCmd({ type: "dpad", action: "up" });
          lastDirSent = now;
        } else if (ly < -0.5) {
          sendCmd({ type: "dpad", action: "down" });
          lastDirSent = now;
        } else if (lx < -0.5) {
          sendCmd({ type: "dpad", action: "left" });
          lastDirSent = now;
        } else if (lx > 0.5) {
          sendCmd({ type: "dpad", action: "right" });
          lastDirSent = now;
        }
      }

      const { x: rx, y: ry } = rightVec.current;
      if (Math.abs(rx) > 0.14 || Math.abs(ry) > 0.14) {
        sendCmd({ type: "mouse_move", dx: rx * 15, dy: -ry * 15 });
      }
    }, 24);
    return () => clearInterval(id);
  }, [sendCmd]);

  const dpad = (action: string) => {
    vibe();
    sendCmd({ type: "dpad", action });
  };

  const media = (action: string) => {
    vibe();
    sendCmd({ type: "media", action });
  };

  const mouseClick = (button: "left" | "right") => {
    vibe();
    sendCmd({ type: "mouse_click", button });
  };

  const stickSize = landscape ? 116 : 122;

  const renderDpad = () => (
    <div className={`gp-dpad gp-dpad-${skin}`}>
      <div />
      <button className="gp-dpad-arm" onPointerDown={() => dpad("up")}>
        ▲
      </button>
      <div />
      <button className="gp-dpad-arm" onPointerDown={() => dpad("left")}>
        ◀
      </button>
      <div className="gp-dpad-center" />
      <button className="gp-dpad-arm" onPointerDown={() => dpad("right")}>
        ▶
      </button>
      <div />
      <button className="gp-dpad-arm" onPointerDown={() => dpad("down")}>
        ▼
      </button>
      <div />
    </div>
  );

  const renderFaceButtons = () => {
    if (skin === "ps") {
      return (
        <div className="gp-face">
          <div />
          <button className="gp-btn gp-ps-tri" onPointerDown={() => dpad("menu")}>
            △
          </button>
          <div />
          <button className="gp-btn gp-ps-sq" onPointerDown={() => mouseClick("right")}>
            □
          </button>
          <div />
          <button className="gp-btn gp-ps-cir" onPointerDown={() => dpad("back")}>
            ○
          </button>
          <div />
          <button className="gp-btn gp-ps-x" onPointerDown={() => dpad("ok")}>
            ✕
          </button>
          <div />
        </div>
      );
    }

    const prefix = skin === "x360" ? "gp-360" : "gp-xone";
    return (
      <div className="gp-face">
        <div />
        <button className={`gp-btn ${prefix}-y`} onPointerDown={() => dpad("menu")}>
          Y
        </button>
        <div />
        <button className={`gp-btn ${prefix}-x`} onPointerDown={() => mouseClick("right")}>
          X
        </button>
        <div />
        <button className={`gp-btn ${prefix}-b`} onPointerDown={() => dpad("back")}>
          B
        </button>
        <div />
        <button className={`gp-btn ${prefix}-a`} onPointerDown={() => dpad("ok")}>
          A
        </button>
        <div />
      </div>
    );
  };

  return (
    <div className={`gp-shell gp-skin-${skin} ${landscape ? "gp-landscape" : "gp-portrait"}`}>
      <div className="gp-toolbar">
        <div className="gp-skins">
          <button
            className={`gp-skin-pill ${skin === "ps" ? "active" : ""}`}
            onClick={() => onSkinChange("ps")}
          >
            PlayStation
          </button>
          <button
            className={`gp-skin-pill ${skin === "x360" ? "active" : ""}`}
            onClick={() => onSkinChange("x360")}
          >
            Xbox 360
          </button>
          <button
            className={`gp-skin-pill ${skin === "xone" ? "active" : ""}`}
            onClick={() => onSkinChange("xone")}
          >
            Xbox One
          </button>
        </div>

        <button className="gp-rotate-btn" onClick={onToggleLandscape}>
          {landscape ? <Minimize2 size={15} /> : <Maximize2 size={15} />}
          <span>{landscape ? "Vertical" : "Horizontal"}</span>
          <RotateCw size={14} />
        </button>
      </div>

      {hwGamepadName && !landscape && (
        <div className="gp-hw-banner">Mando Bluetooth activo: {hwGamepadName}</div>
      )}

      {/* Shoulder triggers & bumpers */}
      <div className="gp-shoulders">
        <div className="gp-shoulder-pair">
          <button className="gp-bumper" onPointerDown={() => mouseClick("right")}>
            {skin === "ps" ? "L2" : "LT"}
          </button>
          <button className="gp-bumper" onPointerDown={() => dpad("tab_left")}>
            {skin === "ps" ? "L1" : "LB"}
          </button>
        </div>
        <div className="gp-shoulder-pair">
          <button className="gp-bumper" onPointerDown={() => dpad("tab_right")}>
            {skin === "ps" ? "R1" : "RB"}
          </button>
          <button className="gp-bumper" onPointerDown={() => mouseClick("left")}>
            {skin === "ps" ? "R2" : "RT"}
          </button>
        </div>
      </div>

      {/* Landscape vs Portrait Ergonomic Console Deck */}
      {landscape ? (
        <div className="gp-deck-land">
          <div className="gp-land-cluster">
            {skin === "ps" ? (
              <>
                {renderDpad()}
                <VirtualStick
                  label="L3"
                  variant={skin}
                  size={stickSize}
                  onMove={(x, y) => {
                    leftVec.current = { x, y };
                  }}
                />
              </>
            ) : (
              <>
                <VirtualStick
                  label="LS"
                  variant={skin}
                  size={stickSize}
                  onMove={(x, y) => {
                    leftVec.current = { x, y };
                  }}
                />
                {renderDpad()}
              </>
            )}
          </div>

          <div className="gp-center">
            {skin === "ps" && (
              <button
                className="gp-touchpad-mini"
                onClick={() => {
                  vibe();
                  sendCmd({ type: "toggle_air_mouse" });
                }}
              >
                Touchpad · Air-Mouse
              </button>
            )}
            <div className="gp-center-row">
              <button className="gp-meta-btn" onClick={() => dpad("android_home")}>
                {skin === "ps" ? "SHARE · TV" : skin === "x360" ? "BACK · TV" : "VIEW · TV"}
              </button>
              <button className={`gp-guide-btn gp-guide-${skin}`} onClick={() => dpad("home")}>
                {skin === "ps" ? "PS" : "X"}
              </button>
              <button className="gp-meta-btn" onClick={() => media("play_pause")}>
                {skin === "ps" ? "OPTIONS" : skin === "x360" ? "START" : "MENU"}
              </button>
            </div>
            <div className="gp-hint-mini">
              Izq: Navegar · Der: Ratón · {skin === "ps" ? "PS" : "X"}: WinTV
            </div>
          </div>

          <div className="gp-land-cluster">
            <VirtualStick
              label={skin === "ps" ? "R3" : "RS"}
              variant={skin}
              size={stickSize}
              onMove={(x, y) => {
                rightVec.current = { x, y };
              }}
            />
            {renderFaceButtons()}
          </div>
        </div>
      ) : (
        <div className="gp-deck-port">
          <div className="gp-port-top">
            {renderDpad()}
            {renderFaceButtons()}
          </div>

          <div className="gp-center">
            <div className="gp-center-row">
              <button className="gp-meta-btn" onClick={() => dpad("android_home")}>
                {skin === "ps" ? "SHARE · Home TV" : skin === "x360" ? "BACK · Home TV" : "VIEW · Home TV"}
              </button>
              <button className={`gp-guide-btn gp-guide-${skin}`} onClick={() => dpad("home")}>
                {skin === "ps" ? "PS" : "X"}
              </button>
              <button className="gp-meta-btn" onClick={() => media("play_pause")}>
                {skin === "ps" ? "OPTIONS · ⏯" : skin === "x360" ? "START · ⏯" : "MENU · ⏯"}
              </button>
            </div>
            <button
              className="gp-touchpad-mini"
              onClick={() => {
                vibe();
                sendCmd({ type: "toggle_air_mouse" });
              }}
            >
              Touchpad · Activar/Desactivar Air-Mouse
            </button>
          </div>

          <div className="gp-port-sticks">
            <VirtualStick
              label={skin === "ps" ? "L3" : "LS"}
              variant={skin}
              size={stickSize}
              onMove={(x, y) => {
                leftVec.current = { x, y };
              }}
            />
            <VirtualStick
              label={skin === "ps" ? "R3" : "RS"}
              variant={skin}
              size={stickSize}
              onMove={(x, y) => {
                rightVec.current = { x, y };
              }}
            />
          </div>
        </div>
      )}
    </div>
  );
}
