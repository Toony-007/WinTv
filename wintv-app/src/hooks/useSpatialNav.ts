/**
 * @file Hook de navegación espacial 10-foot UI (cruceta de mando, móvil y teclado).
 *
 * Implementa movimiento direccional borde-a-borde con memoria del último elemento
 * enfocado (`lastFocused`) y clase explícita `.tv-focused`, ya que WebView2 no activa
 * la pseudoclase CSS `:focus-visible` cuando `.focus()` se invoca desde WebSockets o eventos Tauri.
 */

import { useCallback, useEffect } from "react";

/** Comandos de navegación aceptados desde teclado, mando físico HID/XInput o app móvil. */
export type NavCommand =
  | "up"
  | "down"
  | "left"
  | "right"
  | "ok"
  | "back"
  | "home"
  | "menu"
  | "favorite"
  | "tab_left"
  | "tab_right";

/** Referencia persistente al último elemento navegado para evitar perder foco si `activeElement` cae en `body`. */
let lastFocused: HTMLElement | null = null;

/**
 * Recopila todos los controles navegables visibles marcados con `data-nav="true"`.
 * @returns Lista de elementos HTML con dimensiones visibles en pantalla.
 */
export function getFocusableElements(): HTMLElement[] {
  return Array.from(document.querySelectorAll<HTMLElement>('[data-nav="true"]')).filter((el) => {
    const style = window.getComputedStyle(el);
    if (style.display === "none" || style.visibility === "hidden") return false;
    const rect = el.getBoundingClientRect();
    return rect.width > 0 && rect.height > 0;
  });
}

/**
 * Aplica el foco visual (`.tv-focused`) y de teclado sobre un elemento navegable.
 * @param el Elemento objetivo o `null` para limpiar resaltado previo.
 */
function setFocusedNavElement(el: HTMLElement | null) {
  document.querySelectorAll<HTMLElement>(".tv-focused").forEach((prev) => {
    if (prev !== el) {
      prev.classList.remove("tv-focused");
    }
  });
  if (!el || !el.isConnected) {
    return;
  }
  el.classList.add("tv-focused");
  lastFocused = el;
  el.focus({ preventScroll: true });
  el.scrollIntoView({ behavior: "smooth", block: "nearest", inline: "nearest" });
}

/**
 * Enfoca automáticamente el primer control útil del área de contenido al iniciar o cambiar de pestaña.
 */
export function focusFirstContentElement() {
  const items = getFocusableElements();
  const preferred =
    items.find((el) => !el.closest(".tv-nav") && !el.closest(".tv-win-controls")) || items[0];
  if (preferred) {
    setFocusedNavElement(preferred);
  }
}

/** Calcula el solapamiento lineal entre dos intervalos 1D `[a1, a2]` y `[b1, b2]`. */
function intervalOverlap(a1: number, a2: number, b1: number, b2: number): number {
  return Math.max(0, Math.min(a2, b2) - Math.max(a1, b1));
}

/** Calcula la distancia mínima borde-a-borde entre dos intervalos 1D (`0` si se solapan). */
function intervalGap(a1: number, a2: number, b1: number, b2: number): number {
  if (a2 < b1) return b1 - a2;
  if (b2 < a1) return a1 - b2;
  return 0;
}

/**
 * Mueve el foco espacial hacia el candidato más coherente en la dirección solicitada.
 *
 * En horizontal prioriza elementos en la misma fila visual antes de saltar de fila;
 * en vertical pondera fuertemente `gapY` borde-a-borde para avanzar a la fila inmediata
 * sin saltarse filas de botones pequeños.
 */
function moveSpatial(dir: "up" | "down" | "left" | "right") {
  const items = getFocusableElements();
  if (items.length === 0) return;

  const active = document.activeElement as HTMLElement | null;
  const current =
    active && items.includes(active)
      ? active
      : lastFocused && lastFocused.isConnected && items.includes(lastFocused)
      ? lastFocused
      : null;

  if (!current) {
    focusFirstContentElement();
    return;
  }

  const cr = current.getBoundingClientRect();
  const cx = cr.left + cr.width / 2;
  const cy = cr.top + cr.height / 2;

  let best: HTMLElement | null = null;
  let bestScore = Number.POSITIVE_INFINITY;

  if (dir === "left" || dir === "right") {
    // Pasada 1: permanecer estrictamente en la misma fila visual (solapamiento vertical).
    for (const el of items) {
      if (el === current) continue;
      const r = el.getBoundingClientRect();
      const ex = r.left + r.width / 2;
      const ey = r.top + r.height / 2;

      const inDir =
        dir === "left" ? ex < cx - 8 && r.left < cr.left - 4 : ex > cx + 8 && r.right > cr.right + 4;
      if (!inDir) continue;

      const vOverlap = intervalOverlap(cr.top, cr.bottom, r.top, r.bottom);
      const maxH = Math.max(cr.height, r.height);
      if (vOverlap <= 0 && Math.abs(ey - cy) > maxH * 0.75) continue;

      const gapX = dir === "left" ? Math.max(0, cr.left - r.right) : Math.max(0, r.left - cr.right);
      const gapY = intervalGap(cr.top, cr.bottom, r.top, r.bottom);
      const score = gapX + gapY * 3.0 + Math.abs(ey - cy) * 0.4;
      if (score < bestScore) {
        bestScore = score;
        best = el;
      }
    }

    // Pasada 2: respaldo para carruseles o grillas escalonadas dentro de una banda vertical cercana.
    if (!best) {
      for (const el of items) {
        if (el === current) continue;
        const r = el.getBoundingClientRect();
        const ex = r.left + r.width / 2;
        const ey = r.top + r.height / 2;

        const inDir =
          dir === "left" ? ex < cx - 8 && r.left < cr.left - 4 : ex > cx + 8 && r.right > cr.right + 4;
        if (!inDir || Math.abs(ey - cy) >= 220) continue;

        const score = Math.abs(ex - cx) + Math.abs(ey - cy) * 4.5;
        if (score < bestScore) {
          bestScore = score;
          best = el;
        }
      }
    }
  } else {
    // Navegación vertical: priorizar salto de fila inmediato mediante gapY borde-a-borde.
    for (const el of items) {
      if (el === current) continue;
      const r = el.getBoundingClientRect();
      const ex = r.left + r.width / 2;
      const ey = r.top + r.height / 2;

      const inDir =
        dir === "down" ? ey > cy + 8 && r.top > cr.top + 4 : ey < cy - 8 && r.bottom < cr.bottom - 4;
      if (!inDir) continue;

      const rawGapY = dir === "down" ? Math.max(0, r.top - cr.bottom) : Math.max(0, cr.top - r.bottom);
      const gapY = rawGapY === 0 ? Math.abs(ey - cy) * 0.35 : rawGapY;
      const gapX = intervalGap(cr.left, cr.right, r.left, r.right);
      const score = gapY * 3.0 + gapX * 0.85 + Math.abs(ex - cx) * 0.12;
      if (score < bestScore) {
        bestScore = score;
        best = el;
      }
    }
  }

  if (best) {
    setFocusedNavElement(best);
  }
}

/**
 * Conecta teclado estándar (`Arrow*`, `Enter`, `Escape`) y despachador remoto/mando
 * con la navegación espacial de WinTV.
 *
 * @param onExtraCommand Callback para comandos de alto nivel (`home`, `back`, `menu`, `favorite`, pestañas).
 * @returns Función despachadora invocada por eventos `"remote-nav"` del backend.
 */
export function useSpatialNav(onExtraCommand: (cmd: NavCommand) => void) {
  const handleCommand = useCallback(
    (cmd: NavCommand) => {
      if (cmd === "up" || cmd === "down" || cmd === "left" || cmd === "right") {
        moveSpatial(cmd);
        return;
      }
      if (cmd === "ok") {
        const items = getFocusableElements();
        const active = document.activeElement as HTMLElement | null;
        const target =
          active && active.dataset.nav === "true"
            ? active
            : lastFocused && lastFocused.isConnected && items.includes(lastFocused)
            ? lastFocused
            : null;
        if (!target) {
          focusFirstContentElement();
          return;
        }
        setFocusedNavElement(target);
        // En campos de texto mantenemos el foco abierto para escribir desde PC o teclado remoto.
        if (target.tagName !== "INPUT" && target.tagName !== "TEXTAREA") {
          target.click();
        }
        return;
      }
      onExtraCommand(cmd);
    },
    [onExtraCommand]
  );

  useEffect(() => {
    const onFocusIn = (e: FocusEvent) => {
      const target = e.target as HTMLElement | null;
      if (target && target.dataset?.nav === "true") {
        document.querySelectorAll<HTMLElement>(".tv-focused").forEach((prev) => {
          if (prev !== target) prev.classList.remove("tv-focused");
        });
        target.classList.add("tv-focused");
        lastFocused = target;
      }
    };

    const onKeyDown = (e: KeyboardEvent) => {
      const tag = (e.target as HTMLElement)?.tagName;
      const isTextInput = tag === "INPUT" || tag === "TEXTAREA";

      if (isTextInput && e.key !== "Escape") {
        return;
      }

      switch (e.key) {
        case "ArrowUp":
          e.preventDefault();
          handleCommand("up");
          break;
        case "ArrowDown":
          e.preventDefault();
          handleCommand("down");
          break;
        case "ArrowLeft":
          e.preventDefault();
          handleCommand("left");
          break;
        case "ArrowRight":
          e.preventDefault();
          handleCommand("right");
          break;
        case "Enter":
          if (!isTextInput) {
            e.preventDefault();
            handleCommand("ok");
          }
          break;
        case "Escape":
        case "Backspace":
          if (!isTextInput) {
            e.preventDefault();
            handleCommand("back");
          }
          break;
        default:
          break;
      }
    };

    window.addEventListener("focusin", onFocusIn);
    window.addEventListener("keydown", onKeyDown);
    return () => {
      window.removeEventListener("focusin", onFocusIn);
      window.removeEventListener("keydown", onKeyDown);
    };
  }, [handleCommand]);

  return handleCommand;
}
