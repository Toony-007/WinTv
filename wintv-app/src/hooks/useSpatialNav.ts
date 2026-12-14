import { useCallback, useEffect } from "react";

export type NavCommand =
  | "up"
  | "down"
  | "left"
  | "right"
  | "ok"
  | "back"
  | "home"
  | "menu"
  | "tab_left"
  | "tab_right";

export function getFocusableElements(): HTMLElement[] {
  return Array.from(document.querySelectorAll<HTMLElement>('[data-nav="true"]')).filter((el) => {
    const style = window.getComputedStyle(el);
    if (style.display === "none" || style.visibility === "hidden") return false;
    const rect = el.getBoundingClientRect();
    return rect.width > 0 && rect.height > 0;
  });
}

export function focusFirstContentElement() {
  const items = getFocusableElements();
  const preferred =
    items.find((el) => !el.closest(".tv-nav") && !el.closest(".tv-win-controls")) || items[0];
  if (preferred) {
    preferred.focus();
  }
}

function moveSpatial(dir: "up" | "down" | "left" | "right") {
  const items = getFocusableElements();
  if (items.length === 0) return;

  const current = document.activeElement as HTMLElement | null;
  if (!current || !items.includes(current)) {
    focusFirstContentElement();
    return;
  }

  const cr = current.getBoundingClientRect();
  const cx = cr.left + cr.width / 2;
  const cy = cr.top + cr.height / 2;

  let best: HTMLElement | null = null;
  let bestScore = Number.POSITIVE_INFINITY;

  for (const el of items) {
    if (el === current) continue;
    const r = el.getBoundingClientRect();
    const ex = r.left + r.width / 2;
    const ey = r.top + r.height / 2;
    const dx = ex - cx;
    const dy = ey - cy;

    let valid = false;
    let primary = 0;
    let secondary = 0;

    if (dir === "left" && dx < -12) {
      valid = true;
      primary = -dx;
      secondary = Math.abs(dy);
    } else if (dir === "right" && dx > 12) {
      valid = true;
      primary = dx;
      secondary = Math.abs(dy);
    } else if (dir === "up" && dy < -12) {
      valid = true;
      primary = -dy;
      secondary = Math.abs(dx);
    } else if (dir === "down" && dy > 12) {
      valid = true;
      primary = dy;
      secondary = Math.abs(dx);
    }

    if (!valid) continue;

    // Extra preference for staying inside horizontal rows on left/right
    const penalty = dir === "left" || dir === "right" ? secondary * 4.2 : secondary * 2.2;
    const score = primary + penalty;
    if (score < bestScore) {
      bestScore = score;
      best = el;
    }
  }

  if (best) {
    best.focus();
    best.scrollIntoView({ behavior: "smooth", block: "nearest", inline: "center" });
  }
}

export function useSpatialNav(onExtraCommand: (cmd: NavCommand) => void) {
  const handleCommand = useCallback(
    (cmd: NavCommand) => {
      if (cmd === "up" || cmd === "down" || cmd === "left" || cmd === "right") {
        moveSpatial(cmd);
        return;
      }
      if (cmd === "ok") {
        const active = document.activeElement as HTMLElement | null;
        if (active && active.dataset.nav === "true") {
          active.click();
        }
        return;
      }
      onExtraCommand(cmd);
    },
    [onExtraCommand]
  );

  useEffect(() => {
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

    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [handleCommand]);

  return handleCommand;
}
