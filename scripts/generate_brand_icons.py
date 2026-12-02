#!/usr/bin/env python3
"""
Generate bespoke Halberd/Blade & Imperial Seal Monogram brand SVG and Tauri icon assets
for DWOrigins Super.
"""

from __future__ import annotations

import io
import pathlib
import struct
from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parent.parent
SVG_OUT = ROOT / "src" / "assets" / "brand-emblem.svg"
ICONS_DIR = ROOT / "src-tauri" / "icons"

SVG_CONTENT = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" fill="none">
  <defs>
    <linearGradient id="dwo-seal-bg" x1="8" y1="6" x2="56" y2="58" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#141923"/>
      <stop offset="100%" stop-color="#090C11"/>
    </linearGradient>
    <linearGradient id="dwo-crimson-hi" x1="14" y1="8" x2="50" y2="54" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#F43F5E"/>
      <stop offset="55%" stop-color="#E11D48"/>
      <stop offset="100%" stop-color="#9F1239"/>
    </linearGradient>
    <linearGradient id="dwo-gold" x1="24" y1="22" x2="40" y2="40" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#EED49B"/>
      <stop offset="50%" stop-color="#D4AF6A"/>
      <stop offset="100%" stop-color="#9E7B3B"/>
    </linearGradient>
  </defs>

  <!-- Octagonal Imperial Seal Backing -->
  <polygon
    points="18,4 46,4 60,18 60,46 46,60 18,60 4,46 4,18"
    fill="url(#dwo-seal-bg)"
    stroke="#253042"
    stroke-width="1.6"
  />
  <polygon
    points="20,7.5 44,7.5 56.5,20 56.5,44 44,56.5 20,56.5 7.5,44 7.5,20"
    fill="none"
    stroke="#D4AF6A"
    stroke-opacity="0.28"
    stroke-width="1"
  />

  <!-- Left Crescent Halberd Blade -->
  <path
    d="M30 27.5 L12.5 16.5 C15 24.5 18.5 30 24.5 34.5 L30 31.5 Z"
    fill="#BE123C"
  />
  <path
    d="M30 27.5 L12.5 16.5 L22.5 28.5 L30 30 Z"
    fill="url(#dwo-crimson-hi)"
  />

  <!-- Right Crescent Halberd Blade -->
  <path
    d="M34 27.5 L51.5 16.5 C49 24.5 45.5 30 39.5 34.5 L34 31.5 Z"
    fill="#9F1239"
  />
  <path
    d="M34 27.5 L51.5 16.5 L41.5 28.5 L34 30 Z"
    fill="url(#dwo-crimson-hi)"
  />

  <!-- Vertical Halberd Spear Spine (Chiseled Two-Tone) -->
  <polygon points="32,7.5 34.6,23.5 32,56.5" fill="#9F1239" />
  <polygon points="32,7.5 29.4,23.5 32,56.5" fill="url(#dwo-crimson-hi)" />

  <!-- Imperial Gold Crossguard & Diamond Seal Monogram -->
  <polygon
    points="32,23.5 39.5,31 32,38.5 24.5,31"
    fill="#0B0E14"
    stroke="url(#dwo-gold)"
    stroke-width="2"
  />
  <polygon points="32,27 35.8,31 32,35 28.2,31" fill="url(#dwo-gold)" />

  <!-- Pommel Collar -->
  <rect x="29.5" y="45" width="5" height="2.2" rx="0.8" fill="url(#dwo-gold)" />
</svg>
"""


def s(val: float) -> float:
    """Scale 64x64 vector coordinate to 1024x1024 supersampled canvas."""
    return val * 16.0


def pts(*coords: tuple[float, float]) -> list[tuple[float, float]]:
    return [(s(x), s(y)) for x, y in coords]


def render_master_1024() -> Image.Image:
    size = 1024
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img, "RGBA")

    # Outer octagonal obsidian seal backing
    outer_oct = pts(
        (18, 4), (46, 4), (60, 18), (60, 46),
        (46, 60), (18, 60), (4, 46), (4, 18),
    )
    draw.polygon(outer_oct, fill=(11, 14, 20, 255))
    draw.line(outer_oct + [outer_oct[0]], fill=(39, 50, 68, 255), width=26, joint="curve")

    # Inner recessed surface sheen polygon
    mid_oct = pts(
        (19, 5.5), (45, 5.5), (58.5, 19), (58.5, 45),
        (45, 58.5), (19, 58.5), (5.5, 45), (5.5, 19),
    )
    draw.polygon(mid_oct, fill=(15, 20, 29, 255))

    # Inner champagne-gold seal frame
    inner_oct = pts(
        (20, 7.5), (44, 7.5), (56.5, 20), (56.5, 44),
        (44, 56.5), (20, 56.5), (7.5, 44), (7.5, 20),
    )
    draw.line(inner_oct + [inner_oct[0]], fill=(212, 175, 106, 84), width=14)

    # Left crescent halberd blade (lower body + crisp upper bevel)
    draw.polygon(
        pts((30, 27.5), (12.0, 16.0), (15.5, 25.0), (19.5, 30.8), (24.8, 35.0), (30, 31.5)),
        fill=(190, 18, 60, 255),
    )
    draw.polygon(
        pts((30, 27.5), (12.0, 16.0), (22.5, 28.5), (30, 30.2)),
        fill=(244, 63, 94, 255),
    )

    # Right crescent halberd blade
    draw.polygon(
        pts((34, 27.5), (52.0, 16.0), (48.5, 25.0), (44.5, 30.8), (39.2, 35.0), (34, 31.5)),
        fill=(159, 18, 57, 255),
    )
    draw.polygon(
        pts((34, 27.5), (52.0, 16.0), (41.5, 28.5), (34, 30.2)),
        fill=(225, 29, 72, 255),
    )

    # Vertical halberd spear spine (chiseled left/right facets)
    draw.polygon(pts((32, 7.2), (35.0, 23.5), (32, 56.8)), fill=(159, 18, 57, 255))
    draw.polygon(pts((32, 7.2), (29.0, 23.5), (32, 56.8)), fill=(244, 63, 94, 255))

    # Gold crossguard diamond outer bezel
    draw.polygon(
        pts((32, 22.2), (40.8, 31), (32, 39.8), (23.2, 31)),
        fill=(212, 175, 106, 255),
    )
    # Recessed dark center inside crossguard
    draw.polygon(
        pts((32, 24.8), (38.2, 31), (32, 37.2), (25.8, 31)),
        fill=(11, 14, 20, 255),
    )
    # Brushed gold center monogram jewel
    draw.polygon(
        pts((32, 27.2), (35.8, 31), (32, 34.8), (28.2, 31)),
        fill=(238, 212, 155, 255),
    )

    # Pommel collar
    draw.rounded_rectangle(
        [s(29.2), s(44.8), s(34.8), s(47.2)],
        radius=12,
        fill=(212, 175, 106, 255),
    )

    return img


def write_icns(master: Image.Image, dest: pathlib.Path) -> None:
    """Write a minimal valid Apple .icns containing PNG-encoded icon chunks."""
    chunks = []
    for ostype, px in [(b"icp4", 16), (b"icp5", 32), (b"icp6", 64), (b"ic07", 128), (b"ic08", 256)]:
        buf = io.BytesIO()
        master.resize((px, px), Image.Resampling.LANCZOS).save(buf, format="PNG")
        png_bytes = buf.getvalue()
        chunks.append(ostype + struct.pack(">I", len(png_bytes) + 8) + png_bytes)
    body = b"".join(chunks)
    header = b"icns" + struct.pack(">I", len(body) + 8)
    dest.write_bytes(header + body)


def main() -> None:
    SVG_OUT.parent.mkdir(parents=True, exist_ok=True)
    ICONS_DIR.mkdir(parents=True, exist_ok=True)

    SVG_OUT.write_text(SVG_CONTENT, encoding="utf-8")
    master = render_master_1024()

    master.resize((32, 32), Image.Resampling.LANCZOS).save(ICONS_DIR / "32x32.png", format="PNG")
    master.resize((128, 128), Image.Resampling.LANCZOS).save(ICONS_DIR / "128x128.png", format="PNG")
    master.resize((256, 256), Image.Resampling.LANCZOS).save(ICONS_DIR / "128x128@2x.png", format="PNG")

    master.save(
        ICONS_DIR / "icon.ico",
        format="ICO",
        sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )
    write_icns(master, ICONS_DIR / "icon.icns")
    print("Generated brand-emblem.svg and Tauri icon suite in", ICONS_DIR)


if __name__ == "__main__":
    main()
