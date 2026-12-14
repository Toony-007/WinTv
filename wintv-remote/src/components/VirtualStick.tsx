import { useRef, useState } from "react";

interface VirtualStickProps {
  label?: string;
  variant?: "ps" | "x360" | "xone";
  size?: number;
  onMove: (nx: number, ny: number) => void;
}

export function VirtualStick({ label, variant = "ps", size = 104, onMove }: VirtualStickProps) {
  const baseRef = useRef<HTMLDivElement | null>(null);
  const pointerIdRef = useRef<number | null>(null);
  const [offset, setOffset] = useState({ x: 0, y: 0 });

  const maxRadius = size * 0.32;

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
    onMove(dx / maxRadius, -dy / maxRadius); // positive ny = up
  };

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
