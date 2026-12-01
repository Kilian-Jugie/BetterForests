#!/usr/bin/env python3
"""Generate the four untinted twig overlays used by the branched leaf blocks.

Each overlay is a transparent 16x16 PNG with sparse, wrapped twig fragments. The block model
draws it as a second, slightly inflated cube over the tinted leaf cube. The twig palette is
mixed between the matching log bark and leaf green, so it blends while the leaves keep their
own block tint.

Run from `mods/better_forests`:

    python3 tools/generate_branch_overlays.py
    python3 tools/generate_branch_overlays.py --preview target/texture-previews

Requires Python 3 and Pillow.
"""
from __future__ import annotations

import argparse
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
TEXTURE_DIR = ROOT / "assets" / "better_forests" / "textures" / "block"

# Sparse, single-pixel twig fragments spread over the tile. Coordinates are wrapped, so
# fragments crossing an edge continue on the opposite side and the overlay stays tileable.
PATHS = [
    # A broken diagonal from the left edge into the upper-right quadrant.
    [(0, 12), (1, 11), (2, 10), (3, 9), (4, 8), (5, 7), (6, 6), (7, 5),
     (8, 4), (9, 4), (10, 3), (11, 3)],
    # Its lower fork.
    [(4, 8), (4, 9), (3, 10), (2, 10)],
    # Upper-left fragment.
    [(2, 2), (3, 3), (4, 3), (5, 4)],
    # Right-edge fragment.
    [(12, 13), (13, 12), (14, 11), (15, 10)],
    # Lower-right fragment.
    [(8, 14), (9, 13), (10, 13), (11, 12)],
    # A vertical fragment that wraps across the top/bottom edge.
    [(6, 14), (6, 15), (6, 0), (6, 1), (6, 2)],
    # Left-centre twig.
    [(0, 7), (1, 7), (2, 8), (3, 8)],
    # Small central fork.
    [(10, 7), (11, 8), (12, 8), (13, 7)],
]
HIGHLIGHT = [(2, 11), (6, 6), (9, 4), (2, 3)]
SHADOW = [(1, 12), (4, 8), (6, 6), (8, 4), (12, 13), (3, 3), (5, 14)]

# Colours are mixed between the matching log bark and the leaves' effective green, so the
# twigs blend rather than standing out as bare wood.
PALETTES = {
    "oak": {"base": (93, 100, 55, 255), "light": (109, 115, 67, 255),
            "dark": (76, 83, 45, 255)},
    "birch": {"base": (150, 176, 116, 255), "light": (169, 190, 137, 255),
              "dark": (128, 154, 99, 255)},
    "whitebeam": {"base": (101, 99, 58, 255), "light": (119, 116, 72, 255),
                  "dark": (80, 80, 44, 255)},
    "beech": {"base": (111, 142, 98, 255), "light": (132, 162, 118, 255),
              "dark": (88, 116, 78, 255)},
}


def make_overlay(palette: dict[str, tuple[int, int, int, int]]) -> Image.Image:
    image = Image.new("RGBA", (16, 16), (0, 0, 0, 0))

    def put(x: int, y: int, color: tuple[int, int, int, int]) -> None:
        image.putpixel((x % 16, y % 16), color)

    for x, y in SHADOW:
        put(x, y, palette["dark"])
    for path in PATHS:
        for x, y in path:
            put(x, y, palette["base"])
    for x, y in HIGHLIGHT:
        put(x, y, palette["light"])
    return image


def preview(image: Image.Image, tiled: bool = False) -> Image.Image:
    backdrop = Image.new("RGBA", (16, 16), (83, 116, 62, 255))
    for x, y in [(2, 2), (6, 1), (12, 2), (1, 6), (7, 5), (13, 7),
                 (2, 11), (6, 13), (11, 10)]:
        backdrop.putpixel((x, y), (63, 92, 48, 255))
    backdrop.alpha_composite(image)
    if tiled:
        out = Image.new("RGBA", (64, 64))
        for ty in range(4):
            for tx in range(4):
                out.paste(backdrop, (tx * 16, ty * 16))
        return out.resize((512, 512), Image.Resampling.NEAREST)
    return backdrop.resize((256, 256), Image.Resampling.NEAREST)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--preview", type=Path, help="write enlarged previews here")
    args = parser.parse_args()

    TEXTURE_DIR.mkdir(parents=True, exist_ok=True)
    for name, palette in PALETTES.items():
        overlay = make_overlay(palette)
        overlay.save(TEXTURE_DIR / f"branched_{name}_branch.png")
        if args.preview:
            args.preview.mkdir(parents=True, exist_ok=True)
            preview(overlay).save(args.preview / f"branched_{name}_branch.png")
            preview(overlay, tiled=True).save(
                args.preview / f"branched_{name}_branch_tiled.png"
            )
    print(f"wrote {len(PALETTES)} branch overlays to {TEXTURE_DIR}")


if __name__ == "__main__":
    main()
