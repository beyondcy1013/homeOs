#!/usr/bin/env python3
"""Generate HomeOS brand icons (.ico and Android adaptive mipmaps)."""

from pathlib import Path
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent


def draw_icon(size: int, round_mask: bool = False) -> Image.Image:
    # Draw at 4x resolution for crisp anti-aliasing
    scale = 4
    w = size * scale
    img = Image.new("RGBA", (w, w), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)

    bg_color = (15, 118, 110, 255)  # #0F766E deep emerald
    bg_inner = (17, 94, 89, 255)    # #115E59
    gold = (245, 158, 11, 255)      # #F59E0B warm amber/gold
    cream = (248, 250, 252, 255)    # #F8FAFC crisp white

    if round_mask:
        draw.ellipse((0, 0, w - 1, w - 1), fill=bg_color)
        pad = int(w * 0.06)
        draw.ellipse((pad, pad, w - 1 - pad, w - 1 - pad), fill=bg_inner)
    else:
        radius = int(w * 0.22)
        draw.rounded_rectangle((0, 0, w - 1, w - 1), radius=radius, fill=bg_color)
        pad = int(w * 0.06)
        draw.rounded_rectangle(
            (pad, pad, w - 1 - pad, w - 1 - pad),
            radius=max(1, int(radius * 0.8)),
            fill=bg_inner,
        )

    # Roof polygon (golden home chevron)
    cx = w * 0.5
    roof_top = w * 0.20
    roof_mid_y = w * 0.45
    roof_left = w * 0.19
    roof_right = w * 0.81
    stroke = max(4, int(w * 0.08))

    draw.line(
        [(roof_left, roof_mid_y), (cx, roof_top), (roof_right, roof_mid_y)],
        fill=gold,
        width=stroke,
        joint="curve",
    )

    # House walls / base frame in soft white
    wall_left = w * 0.27
    wall_right = w * 0.73
    wall_top = w * 0.46
    wall_bottom = w * 0.77
    wall_stroke = max(3, int(w * 0.065))
    draw.line(
        [
            (wall_left, wall_top),
            (wall_left, wall_bottom),
            (wall_right, wall_bottom),
            (wall_right, wall_top),
        ],
        fill=cream,
        width=wall_stroke,
        joint="curve",
    )

    # Upward investment growth line inside the house
    p1 = (w * 0.35, w * 0.67)
    p2 = (w * 0.46, w * 0.57)
    p3 = (w * 0.55, w * 0.63)
    p4 = (w * 0.66, w * 0.49)
    chart_stroke = max(3, int(w * 0.06))
    draw.line([p1, p2, p3, p4], fill=gold, width=chart_stroke, joint="curve")
    r_dot = max(2, int(w * 0.045))
    draw.ellipse((p4[0] - r_dot, p4[1] - r_dot, p4[0] + r_dot, p4[1] + r_dot), fill=cream)

    return img.resize((size, size), Image.Resampling.LANCZOS)


def main() -> None:
    base_256 = draw_icon(256, round_mask=False)
    ico_sizes = [(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    for target in [ROOT / "icon.ico", ROOT / "static" / "icon.ico", ROOT / "docs" / "icon.ico"]:
        target.parent.mkdir(parents=True, exist_ok=True)
        base_256.save(target, format="ICO", sizes=ico_sizes)

    res_dir = ROOT / "android" / "app" / "src" / "main" / "res"
    densities = {
        "mdpi": 48,
        "hdpi": 72,
        "xhdpi": 96,
        "xxhdpi": 144,
        "xxxhdpi": 192,
    }
    for density, px in densities.items():
        d_dir = res_dir / f"mipmap-{density}"
        d_dir.mkdir(parents=True, exist_ok=True)
        draw_icon(px, round_mask=False).save(d_dir / "ic_launcher.png", format="PNG")
        draw_icon(px, round_mask=True).save(d_dir / "ic_launcher_round.png", format="PNG")

    anydpi_dir = res_dir / "mipmap-anydpi-v26"
    anydpi_dir.mkdir(parents=True, exist_ok=True)
    adaptive_xml = """<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@color/ic_launcher_background" />
    <foreground android:drawable="@drawable/ic_launcher_foreground" />
</adaptive-icon>
"""
    (anydpi_dir / "ic_launcher.xml").write_text(adaptive_xml, encoding="utf-8")
    (anydpi_dir / "ic_launcher_round.xml").write_text(adaptive_xml, encoding="utf-8")

    drawable_dir = res_dir / "drawable"
    drawable_dir.mkdir(parents=True, exist_ok=True)
    foreground_xml = """<?xml version="1.0" encoding="utf-8"?>
<vector xmlns:android="http://schemas.android.com/apk/res/android"
    android:width="108dp"
    android:height="108dp"
    android:viewportWidth="108"
    android:viewportHeight="108">
    <path
        android:pathData="M24,50 L54,26 L84,50"
        android:strokeWidth="6.5"
        android:strokeColor="#F59E0B"
        android:strokeLineCap="round"
        android:strokeLineJoin="round" />
    <path
        android:pathData="M32,51 L32,80 L76,80 L76,51"
        android:strokeWidth="5.5"
        android:strokeColor="#F8FAFC"
        android:strokeLineCap="round"
        android:strokeLineJoin="round" />
    <path
        android:pathData="M40,70 L50,60 L58,66 L69,53"
        android:strokeWidth="5"
        android:strokeColor="#F59E0B"
        android:strokeLineCap="round"
        android:strokeLineJoin="round" />
    <path
        android:pathData="M69,53 m-3.5,0 a3.5,3.5 0 1,0 7,0 a3.5,3.5 0 1,0 -7,0"
        android:fillColor="#F8FAFC" />
</vector>
"""
    (drawable_dir / "ic_launcher_foreground.xml").write_text(foreground_xml, encoding="utf-8")

    values_dir = res_dir / "values"
    values_dir.mkdir(parents=True, exist_ok=True)
    (values_dir / "ic_launcher_background.xml").write_text(
        """<?xml version="1.0" encoding="utf-8"?>
<resources>
    <color name="ic_launcher_background">#0F766E</color>
</resources>
""",
        encoding="utf-8",
    )
    print("Generated icons successfully.")


if __name__ == "__main__":
    main()
