#!/usr/bin/env python3
"""Generate the three untinted twig overlays used by the branched leaf blocks.

Each overlay is a transparent 16x16 PNG with a small log-coloured twig. The block model
draws it as a second, slightly inflated cube over the tinted leaf cube, so the twig keeps
oak/birch/whitebeam bark colours while the leaves keep their own block tint.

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

# Shared twig silhouette: main diagonal, short forks and one-pixel highlight/shadow edges.
MAIN = [(1, 14), (2, 13), (3, 12), (4, 11), (5, 10), (6, 9), (7, 8), (8, 7),
        (9, 6), (10, 5), (11, 4), (12, 3)]
THICK = [(2, 14), (4, 12), (6, 10), (8, 8), (10, 6), (11, 5)]
FORKS = [
    [(4, 11), (4, 10), (3, 9), (3, 8), (2, 8)],
    [(6, 9), (7, 10), (7, 11), (8, 12), (8, 13)],
    [(8, 7), (9, 7), (10, 7), (11, 7), (12, 7)],
    [(10, 5), (11, 6), (12, 6), (13, 6)],
    [(7, 8), (6, 7), (5, 7), (4, 6)],
]
HIGHLIGHT = [(2, 13), (4, 11), (6, 9), (8, 7), (10, 5), (12, 3),
             (4, 9), (7, 10), (9, 7), (11, 6), (6, 7)]
SHADOW = [(2, 14), (4, 12), (6, 10), (8, 8), (10, 6), (11, 5),
          (3, 9), (7, 11), (10, 7), (12, 6), (5, 7)]
LICHEN = [(3, 8), (12, 7), (8, 12)]

# Colours sampled/derived from the matching log bark. Branch pixels are never tinted.
PALETTES = {
    "oak": {"base": (101, 76, 48, 255), "light": (133, 103, 67, 255),
            "dark": (71, 51, 32, 255), "green": (89, 103, 61, 255)},
    "birch": {"base": (212, 207, 194, 255), "light": (241, 238, 229, 255),
              "dark": (166, 159, 145, 255), "green": (126, 137, 103, 255)},
    "whitebeam": {"base": (151, 121, 84, 255), "light": (181, 151, 111, 255),
                  "dark": (112, 85, 58, 255), "green": (92, 108, 66, 255)},
}


def make_overlay(palette: dict[str, tuple[int, int, int, int]]) -> Image.Image:
    image = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    for x, y in SHADOW:
        image.putpixel((x, y), palette["dark"])
    for x, y in MAIN + THICK + [p for fork in FORKS for p in fork]:
        image.putpixel((x, y), palette["base"])
    for x, y in HIGHLIGHT:
        image.putpixel((x, y), palette["light"])
    for x, y in LICHEN:
        image.putpixel((x, y), palette["green"])
    return image


def preview(image: Image.Image) -> Image.Image:
    backdrop = Image.new("RGBA", (16, 16), (83, 116, 62, 255))
    for x, y in [(2, 2), (6, 1), (12, 2), (1, 6), (7, 5), (13, 7),
                 (2, 11), (6, 13), (11, 10)]:
        backdrop.putpixel((x, y), (63, 92, 48, 255))
    backdrop.alpha_composite(image)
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
    print(f"wrote {len(PALETTES)} branch overlays to {TEXTURE_DIR}")


if __name__ == "__main__":
    main()
