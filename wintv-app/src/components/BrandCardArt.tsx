/**
 * @file Arte vectorial estilizado por marca para tarjetas de streaming, Android TV y juegos sin carátula.
 * Garantiza estética Smart TV nítida sin depender de descargas externas ni romper tarjetas cuando no hay imagen.
 */

interface BrandArtProps {
  /** Identificador de plataforma o paquete Android (`"yt-tv"`, `"com.netflix.ninja"`, etc.). */
  id: string;
  /** Nombre visible usado como monograma de respaldo si no hay marca predefinida. */
  name: string;
  /** Color hexadecimal de respaldo para el halo de fondo. */
  accent?: string;
}

interface BrandTheme {
  bg: string;
  glow: string;
  mark: string;
  markColor: string;
}

/**
 * Resuelve paleta, degradado y emblema visual según el identificador o nombre de la tarjeta.
 */
function resolveBrand(id: string, name: string, fallbackAccent = "#38bdf8"): BrandTheme {
  const key = `${id} ${name}`.toLowerCase();
  if (key.includes("yt-tv") || key.includes("youtube")) {
    return {
      bg: "linear-gradient(135deg, #2b090c 0%, #5c0b14 55%, #16090e 100%)",
      glow: "rgba(239, 68, 68, 0.45)",
      mark: "▶ TV",
      markColor: "#ef4444",
    };
  }
  if (key.includes("stremio")) {
    return {
      bg: "linear-gradient(135deg, #1b1035 0%, #3b1c78 58%, #100b24 100%)",
      glow: "rgba(139, 92, 246, 0.45)",
      mark: "◈",
      markColor: "#a78bfa",
    };
  }
  if (key.includes("netflix")) {
    return {
      bg: "linear-gradient(135deg, #240407 0%, #6b0812 56%, #0c0609 100%)",
      glow: "rgba(229, 9, 20, 0.5)",
      mark: "N",
      markColor: "#e50914",
    };
  }
  if (key.includes("prime")) {
    return {
      bg: "linear-gradient(135deg, #071b2e 0%, #0d4b75 58%, #07121e 100%)",
      glow: "rgba(0, 168, 225, 0.45)",
      mark: "prime",
      markColor: "#38bdf8",
    };
  }
  if (key.includes("disney")) {
    return {
      bg: "linear-gradient(135deg, #081338 0%, #163796 58%, #070d24 100%)",
      glow: "rgba(59, 130, 246, 0.45)",
      mark: "D+",
      markColor: "#60a5fa",
    };
  }
  if (key.includes("twitch")) {
    return {
      bg: "linear-gradient(135deg, #1d0d36 0%, #521ea8 58%, #0f071f 100%)",
      glow: "rgba(145, 70, 255, 0.5)",
      mark: "⌘",
      markColor: "#c084fc",
    };
  }
  if (key.includes("spotify")) {
    return {
      bg: "linear-gradient(135deg, #062112 0%, #0e592d 58%, #07140d 100%)",
      glow: "rgba(29, 185, 84, 0.45)",
      mark: "♫",
      markColor: "#4ade80",
    };
  }
  if (key.includes("plex")) {
    return {
      bg: "linear-gradient(135deg, #231806 0%, #5e3e08 58%, #120d06 100%)",
      glow: "rgba(229, 160, 13, 0.45)",
      mark: "❯",
      markColor: "#fbbf24",
    };
  }
  if (key.includes("vending") || key.includes("play store")) {
    return {
      bg: "linear-gradient(135deg, #07261f 0%, #0c5746 58%, #071821 100%)",
      glow: "rgba(16, 185, 129, 0.45)",
      mark: "▸",
      markColor: "#34d399",
    };
  }
  if (key.includes("android") || key.includes("google tv")) {
    return {
      bg: "linear-gradient(135deg, #0b1c36 0%, #143d6b 55%, #0c2620 100%)",
      glow: "rgba(56, 189, 248, 0.45)",
      mark: "GTV",
      markColor: "#7dd3fc",
    };
  }
  if (key.includes("crunchyroll")) {
    return {
      bg: "linear-gradient(135deg, #2b1204 0%, #7c3008 58%, #140905 100%)",
      glow: "rgba(249, 115, 22, 0.45)",
      mark: "CR",
      markColor: "#fb923c",
    };
  }
  if (key.includes("hbo") || key.includes("max")) {
    return {
      bg: "linear-gradient(135deg, #0a1030 0%, #232d8f 58%, #090b1f 100%)",
      glow: "rgba(99, 102, 241, 0.45)",
      mark: "MAX",
      markColor: "#818cf8",
    };
  }
  return {
    bg: `linear-gradient(135deg, #0f172a 0%, #1e293b 55%, #090d16 100%)`,
    glow: `${fallbackAccent}55`,
    mark: name.slice(0, 2).toUpperCase(),
    markColor: fallbackAccent,
  };
}

/**
 * Componente decorativo de fondo para cada tarjeta del lanzador WinTV.
 */
export function BrandCardArt({ id, name, accent }: BrandArtProps) {
  const theme = resolveBrand(id, name, accent);
  return (
    <div className="brand-art" style={{ background: theme.bg }}>
      <div
        className="brand-art-glow"
        style={{ background: `radial-gradient(circle, ${theme.glow}, transparent 68%)` }}
      />
      <div className="brand-art-grid" />
      <div className="brand-art-emblem" style={{ color: theme.markColor }}>
        {theme.mark}
      </div>
    </div>
  );
}
