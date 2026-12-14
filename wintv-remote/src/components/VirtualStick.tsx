/**
 * @file Joystick analógico virtual multitáctil basado en Pointer Capture.
 *
 * Emite coordenadas normalizadas en el rango `[-1, 1]` con eje Y invertido positivo hacia arriba
 * para que pueda conectarse tanto a cruceta direccional como a cursor Air-Mouse.
 */

import { useRef, useState } from "react";

interface VirtualStickProps {
  /** Etiqueta grabada en la perilla (`L3`, `R3`, `LS`, `RS`). */
  label?: string;
  /** Tema visual según el perfil de consola elegido. */
  variant?: "ps" | "x360" | "xone";
  /** Diámetro total de la base en píxeles CSS. */
  size?: number;
  /** Callback continuo con vector normalizado `(nx, ny)`. */
  onMove: (nx: number, ny: number) => void;
}

/**
 * Palanca táctil circular que captura el dedo activo (`setPointerCapture`) para evitar perder
 * arrastre al salir del contorno mientras el pulgar permanece presionado.
 */
export function VirtualStick({ label, variant = "ps", size = 104, onMove }: VirtualStickProps) {
  const baseRef = useRef<HTMLDivElement | null>(null);
  const pointerIdRef = useRef<number | null>(null);
  const [offset, setOffset] = useState({ x: 0, y: 0 });

  const maxRadius = size * 0.32;

  /** Recalcula el desplazamiento limitado al radio máximo y notifica valores normalizados. */
  const updateFromClient = (clientX: number, clientY: number) => {
    const el = baseRef.current;
    if (!el) return;
    const rect = el.getBoundingClientRect();
    const cx = rect.left + rect.width / 2;
    const cy = rect.top + rect.height / 2;
    let dx = clientX - cx;
    let dy = clientY - cy;
    const dist = Math.hypot(dx, dy);
    if (dist > maxRadius) {
      dx = (dx / dist) * maxRadius;
      dy = (dy / dist) * maxRadius;
    }
    setOffset({ x: dx, y: dy });
    onMove(dx / maxRadius, -dy / maxRadius); // Y positivo = arriba
  };

  /** Centra suavemente la perilla al soltar o cancelar el toque. */
  const reset = () => {
    pointerIdRef.current = null;
    setOffset({ x: 0, y: 0 });
    onMove(0, 0);
  };

  return (
    <div
      ref={baseRef}
      className={`vstick-base vstick-${variant}`}
      style={{ width: size, height: size }}
      onPointerDown={(e) => {
        e.preventDefault();
        e.currentTarget.setPointerCapture(e.pointerId);
        pointerIdRef.current = e.pointerId;
        updateFromClient(e.clientX, e.clientY);
      }}
      onPointerMove={(e) => {
        if (pointerIdRef.current !== e.pointerId) return;
        updateFromClient(e.clientX, e.clientY);
      }}
      onPointerUp={(e) => {
        if (pointerIdRef.current === e.pointerId) reset();
      }}
      onPointerCancel={reset}
    >
      <div
        className={`vstick-knob vstick-knob-${variant}`}
        style={{
          transform: `translate(${offset.x}px, ${offset.y}px)`,
        }}
      >
        {label && <span>{label}</span>}
      </div>
    </div>
  );
}
