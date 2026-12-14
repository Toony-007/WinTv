"""Generador de recursos gráficos BMP para el instalador y desinstalador NSIS de WinTV.

Produce cuatro bitmaps RGB sin compresión (24 bits) al doble de la resolución base
de Modern UI 2 (`164x314` -> `328x628` para barras laterales y `150x57` -> `300x114`
para cabeceras) con tipografía Segoe UI y el logotipo oficial de WinTV, garantizando
nitidez en pantallas con escalado DPI del 100% al 200%.
"""

from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ASSETS_DIR = Path(__file__).resolve().parent
ICON_PATH = ASSETS_DIR.parent.parent.parent / "icons" / "icon.png"
FONTS_DIR = Path(r"C:\Windows\Fonts")


def load_font(filename: str, size: int) -> ImageFont.FreeTypeFont:
    """Carga una fuente TrueType del sistema Windows con respaldo seguro."""
    font_file = FONTS_DIR / filename
    if font_file.exists():
        return ImageFont.truetype(str(font_file), size=size)
    return ImageFont.load_default()


def create_vertical_gradient(
    width: int,
    height: int,
    stops: list[tuple[float, tuple[int, int, int]]],
) -> Image.Image:
    """Construye un fondo con degradado vertical suave interpolando paradas RGB."""
    img = Image.new("RGBA", (width, height))
    pixels = img.load()
    for y in range(height):
        t = y / max(1, height - 1)
        color = stops[-1][1]
        for idx in range(len(stops) - 1):
            t0, c0 = stops[idx]
            t1, c1 = stops[idx + 1]
            if t0 <= t <= t1:
                local_t = (t - t0) / max(1e-6, t1 - t0)
                color = tuple(int(c0[i] + (c1[i] - c0[i]) * local_t) for i in range(3))
                break
        for x in range(width):
            pixels[x, y] = (*color, 255)
    return img


def add_radial_glow(
    base: Image.Image,
    center: tuple[int, int],
    radius: int,
    glow_rgb: tuple[int, int, int],
    max_alpha: int,
) -> None:
    """Superpone un resplandor radial suave alrededor de un punto dado."""
    overlay = Image.new("RGBA", base.size, (0, 0, 0, 0))
    px = overlay.load()
    cx, cy = center
    r2 = float(radius * radius)
    x0 = max(0, cx - radius)
    x1 = min(base.width, cx + radius)
    y0 = max(0, cy - radius)
    y1 = min(base.height, cy + radius)
    for y in range(y0, y1):
        dy = y - cy
        for x in range(x0, x1):
            dx = x - cx
            d2 = dx * dx + dy * dy
            if d2 < r2:
                falloff = (1.0 - (d2 / r2) ** 0.5) ** 2.1
                alpha = int(max_alpha * falloff)
                if alpha > 0:
                    px[x, y] = (*glow_rgb, alpha)
    base.alpha_composite(overlay)


def load_rounded_icon(size: int) -> Image.Image:
    """Carga icon.png redimensionado con alta calidad y bordes suaves."""
    icon = Image.open(ICON_PATH).convert("RGBA")
    return icon.resize((size, size), Image.Resampling.LANCZOS)


def draw_centered_text(
    draw: ImageDraw.ImageDraw,
    center_x: int,
    y: int,
    text: str,
    font: ImageFont.FreeTypeFont,
    fill: tuple[int, int, int, int],
) -> None:
    """Dibuja texto centrado horizontalmente respecto a `center_x`."""
    bbox = draw.textbbox((0, 0), text, font=font)
    text_w = bbox[2] - bbox[0]
    draw.text((center_x - text_w // 2 - bbox[0], y), text, font=font, fill=fill)


def build_sidebar(
    output_path: Path,
    gradient_stops: list[tuple[float, tuple[int, int, int]]],
    glow_rgb: tuple[int, int, int],
    accent_rgb: tuple[int, int, int],
    badge_text: str,
    badge_fill: tuple[int, int, int, int],
    badge_border: tuple[int, int, int, int],
    badge_text_rgb: tuple[int, int, int, int],
    footer_lines: list[str],
) -> None:
    """Genera una imagen lateral 328x628 (2x de 164x314) para bienvenida/fin."""
    width, height = 328, 628
    canvas = create_vertical_gradient(width, height, gradient_stops)
    add_radial_glow(canvas, (width // 2, 198), 148, glow_rgb, max_alpha=92)

    icon_size = 112
    icon = load_rounded_icon(icon_size)
    icon_x = (width - icon_size) // 2
    icon_y = 142
    canvas.alpha_composite(icon, (icon_x, icon_y))

    draw = ImageDraw.Draw(canvas)

    # Línea de acento vertical de 2 px en el borde derecho
    draw.rectangle([width - 2, 0, width - 1, height - 1], fill=(*accent_rgb, 235))

    title_font = load_font("segoeuib.ttf", 40)
    badge_font = load_font("segoeuisl.ttf", 17)
    footer_font = load_font("segoeui.ttf", 16)

    draw_centered_text(draw, width // 2, 282, "WinTV", title_font, (248, 250, 252, 255))

    # Insignia centrada bajo el título (compuesta con alpha real sobre el fondo oscuro)
    b_bbox = draw.textbbox((0, 0), badge_text, font=badge_font)
    b_w = b_bbox[2] - b_bbox[0]
    b_h = b_bbox[3] - b_bbox[1]
    pill_w = b_w + 34
    pill_h = b_h + 16
    pill_x0 = (width - pill_w) // 2
    pill_y0 = 342
    pill_overlay = Image.new("RGBA", canvas.size, (0, 0, 0, 0))
    pill_draw = ImageDraw.Draw(pill_overlay)
    pill_draw.rounded_rectangle(
        [pill_x0, pill_y0, pill_x0 + pill_w, pill_y0 + pill_h],
        radius=pill_h // 2,
        fill=badge_fill,
        outline=badge_border,
        width=2,
    )
    # Divisor sutil compuesto con alpha real
    div_y = 508
    pill_draw.line([(56, div_y), (width - 56, div_y)], fill=(*accent_rgb, 110), width=1)
    canvas.alpha_composite(pill_overlay)

    draw = ImageDraw.Draw(canvas)
    draw.text(
        (pill_x0 + (pill_w - b_w) // 2 - b_bbox[0], pill_y0 + (pill_h - b_h) // 2 - b_bbox[1] - 1),
        badge_text,
        font=badge_font,
        fill=badge_text_rgb,
    )

    line_y = 532
    for line in footer_lines:
        draw_centered_text(draw, width // 2, line_y, line, footer_font, (168, 184, 206, 255))
        line_y += 28

    canvas.convert("RGB").save(output_path, format="BMP")


def build_header(
    output_path: Path,
    accent_rgb: tuple[int, int, int],
    subtitle_text: str,
    subtitle_rgb: tuple[int, int, int, int],
    title_rgb: tuple[int, int, int, int],
) -> None:
    """Genera una cabecera 300x114 (2x de 150x57) sobre fondo blanco puro para MUI_HEADERIMAGE_RIGHT."""
    width, height = 300, 114
    canvas = Image.new("RGBA", (width, height), (255, 255, 255, 255))

    # Resplandor muy suave en el extremo derecho para integrar el icono sin bordes duros
    add_radial_glow(canvas, (width - 18, height // 2), 95, accent_rgb, max_alpha=24)

    icon_size = 54
    icon = load_rounded_icon(icon_size)
    draw = ImageDraw.Draw(canvas)

    title_font = load_font("segoeuib.ttf", 26)
    sub_font = load_font("segoeuisl.ttf", 14)

    title_str = "WinTV"
    t_box = draw.textbbox((0, 0), title_str, font=title_font)
    s_box = draw.textbbox((0, 0), subtitle_text, font=sub_font)
    text_block_w = max(t_box[2] - t_box[0], s_box[2] - s_box[0])

    right_margin = 22
    gap = 12
    icon_x = width - right_margin - icon_size
    icon_y = (height - icon_size) // 2
    canvas.alpha_composite(icon, (icon_x, icon_y))

    # Alineación derecha limpia del título y subtítulo junto al icono
    t_w = t_box[2] - t_box[0]
    s_w = s_box[2] - s_box[0]
    text_right = icon_x - gap
    draw.text((text_right - t_w - t_box[0], 26), title_str, font=title_font, fill=title_rgb)
    draw.text((text_right - s_w - s_box[0], 62), subtitle_text, font=sub_font, fill=subtitle_rgb)

    # Sutil barra vertical derecha de acento
    draw.rectangle([width - 4, 18, width - 1, height - 18], fill=(*accent_rgb, 210))

    canvas.convert("RGB").save(output_path, format="BMP")


def main() -> None:
    """Genera los cuatro bitmaps del instalador y desinstalador en `assets/`."""
    build_sidebar(
        output_path=ASSETS_DIR / "sidebar-install.bmp",
        gradient_stops=[
            (0.0, (6, 11, 22)),
            (0.52, (13, 30, 58)),
            (1.0, (7, 19, 38)),
        ],
        glow_rgb=(14, 165, 233),
        accent_rgb=(14, 165, 233),
        badge_text="v2.2.0",
        badge_fill=(14, 165, 233, 38),
        badge_border=(56, 189, 248, 190),
        badge_text_rgb=(186, 230, 253, 255),
        footer_lines=["Smart TV · Gaming PC", "Android TV · Control Móvil"],
    )

    build_sidebar(
        output_path=ASSETS_DIR / "sidebar-uninstall.bmp",
        gradient_stops=[
            (0.0, (11, 14, 23)),
            (0.52, (24, 29, 44)),
            (1.0, (12, 16, 27)),
        ],
        glow_rgb=(217, 119, 6),
        accent_rgb=(217, 119, 6),
        badge_text="Desinstalador",
        badge_fill=(217, 119, 6, 36),
        badge_border=(245, 158, 11, 175),
        badge_text_rgb=(253, 230, 138, 255),
        footer_lines=["Limpieza completa del", "sistema sin residuos"],
    )

    build_header(
        output_path=ASSETS_DIR / "header-install.bmp",
        accent_rgb=(14, 165, 233),
        subtitle_text="v2.2.0",
        subtitle_rgb=(2, 132, 199, 255),
        title_rgb=(15, 23, 42, 255),
    )

    build_header(
        output_path=ASSETS_DIR / "header-uninstall.bmp",
        accent_rgb=(148, 163, 184),
        subtitle_text="Desinstalador",
        subtitle_rgb=(100, 116, 139, 255),
        title_rgb=(30, 41, 59, 255),
    )

    for name in (
        "sidebar-install.bmp",
        "sidebar-uninstall.bmp",
        "header-install.bmp",
        "header-uninstall.bmp",
    ):
        p = ASSETS_DIR / name
        im = Image.open(p)
        print(f"Generated {name}: {im.size}, mode={im.mode}, bytes={p.stat().st_size}")


if __name__ == "__main__":
    main()
