#!/usr/bin/env python3
"""Generate the whitebeam log side and end-grain textures.

The side is deliberately a seamless 16x16 tile: the base shading uses periodic fields and
every bark stroke/green fleck is drawn with wrapped coordinates, so the top and bottom rows
continue across a stack of logs (and the left/right edges continue around the block). Keep
the detail small and distributed; a large distinctive patch reads as an obvious repeat when
the tile is laid out over a trunk.

Run from `mods/better_forests` (or from anywhere; paths are resolved from this file):

    python3 tools/generate_whitebeam_log.py
    python3 tools/generate_whitebeam_log.py --preview target/texture-previews

The preview writes a 4x4 tiled side image and an enlarged top image, both nearest-neighbour.
Requires Python 3 and Pillow.
"""
from __future__ import annotations

import argparse
import math
import random
from pathlib import Path

from PIL import Image

SIZE = 16
TAU = math.tau
SEED = 9417

# Warm light-brown bark, a little darker than the first approved pass. Keeping the palette
# here makes a future tweak a one-place change.
BASE = (133, 98, 64)
DARK = (101, 74, 46)
LIGHT = (155, 120, 79)
GREEN = (88, 105, 64)

# End-grain rings sit close to the bark base so the square pattern stays subtle.
RING_LIGHT = (139, 103, 67)
RING_DARK = (127, 94, 62)

ROOT = Path(__file__).resolve().parents[1]
TEXTURE_DIR = ROOT / "assets" / "better_forests" / "textures" / "block"


def wrap(value: int, size: int = SIZE) -> int:
    return value % size


def blend(image: Image.Image, x: int, y: int, color: tuple[int, int, int], amount: float) -> None:
    """Blend a wrapped pixel with an RGB colour; keeps the tile edges continuous."""
    x, y = wrap(x), wrap(y)
    red, green, blue, alpha = image.getpixel((x, y))
    image.putpixel(
        (x, y),
        (
            round(red * (1.0 - amount) + color[0] * amount),
            round(green * (1.0 - amount) + color[1] * amount),
            round(blue * (1.0 - amount) + color[2] * amount),
            alpha,
        ),
    )


def make_side() -> Image.Image:
    rng = random.Random(SEED)
    image = Image.new("RGBA", (SIZE, SIZE))

    # Low-amplitude periodic base: no broad light/dark patch and no hard tile seam.
    for y in range(SIZE):
        for x in range(SIZE):
            shade = (
                3.5 * math.sin(TAU * 2 * x / SIZE + 0.7)
                + 2.5 * math.sin(TAU * 3 * y / SIZE + 1.8)
                + 1.6 * math.sin(TAU * 5 * x / SIZE + TAU * 2 * y / SIZE + 0.3)
            )
            image.putpixel(
                (x, y),
                (
                    round(BASE[0] + shade),
                    round(BASE[1] + shade * 0.9),
                    round(BASE[2] + shade * 0.75),
                    255,
                ),
            )

    # Short vertical birch-like strokes for relief. Small and scattered, never one big band.
    for _ in range(34):
        x, y = rng.randrange(SIZE), rng.randrange(SIZE)
        length = rng.randrange(1, 5)
        tone = DARK if rng.random() < 0.55 else LIGHT
        amount = rng.uniform(0.22, 0.48)
        for dy in range(length):
            blend(image, x, y + dy, tone, amount)
            if rng.random() < 0.10:
                blend(image, x + 1, y + dy, tone, amount * 0.35)
    for _ in range(12):
        x, y = rng.randrange(SIZE), rng.randrange(SIZE)
        length = rng.randrange(5, 9)
        tone = DARK if rng.random() < 0.60 else LIGHT
        amount = rng.uniform(0.16, 0.32)
        for dy in range(length):
            blend(image, x, y + dy, tone, amount)

    # Small greener flecks on a jittered 4x4 grid. Many weak marks, not one patch.
    for cy in range(0, SIZE, 4):
        for cx in range(0, SIZE, 4):
            if rng.random() < 0.70:
                x = cx + rng.randrange(3)
                y = cy + rng.randrange(3)
                amount = rng.uniform(0.18, 0.32)
                blend(image, x, y, GREEN, amount)
                if rng.random() < 0.45:
                    blend(image, x, y + 1, GREEN, amount * 0.65)
                if rng.random() < 0.30:
                    blend(image, x + 1, y, GREEN, amount * 0.55)

    return image


def make_top() -> Image.Image:
    """Square end-grain rings, like vanilla oak, instead of circular rings."""
    rng = random.Random(SEED)
    image = Image.new("RGBA", (SIZE, SIZE))

    def varied(color: tuple[int, int, int], delta: int) -> tuple[int, int, int]:
        return tuple(max(0, min(255, channel + delta)) for channel in color)  # type: ignore[return-value]

    for y in range(SIZE):
        for x in range(SIZE):
            # Chebyshev distance makes concentric squares. The outer one-pixel border is
            # dark bark; the alternating rings inside are the end grain.
            distance = max(abs(x - 7.5), abs(y - 7.5))
            if distance > 6.5:
                color = varied(DARK, rng.randint(-3, 3))
            else:
                level = int(distance)
                color = varied(RING_LIGHT if level % 2 == 0 else RING_DARK, rng.randint(-3, 3))
                if level >= 2 and rng.random() < 0.10:
                    amount = rng.uniform(0.10, 0.20)
                    color = tuple(
                        round(channel * (1 - amount) + GREEN[i] * amount)
                        for i, channel in enumerate(color)
                    )
            # A small dark centre square as the pith; keeps the square pattern symmetric.
            if 7 <= x <= 8 and 7 <= y <= 8:
                color = varied(DARK, rng.randint(-3, 3))
            image.putpixel((x, y), (*color, 255))
    return image


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--preview", type=Path, help="write enlarged/tiled preview images here")
    args = parser.parse_args()

    TEXTURE_DIR.mkdir(parents=True, exist_ok=True)
    side = make_side()
    top = make_top()
    side.save(TEXTURE_DIR / "whitebeam_log.png")
    top.save(TEXTURE_DIR / "whitebeam_log_top.png")

    if args.preview:
        args.preview.mkdir(parents=True, exist_ok=True)
        tiled = Image.new("RGBA", (SIZE * 4, SIZE * 4))
        for ty in range(4):
            for tx in range(4):
                tiled.paste(side, (tx * SIZE, ty * SIZE))
        tiled.resize((512, 512), Image.Resampling.NEAREST).save(
            args.preview / "whitebeam_log_side_tiled.png"
        )
        side.resize((256, 256), Image.Resampling.NEAREST).save(
            args.preview / "whitebeam_log_side.png"
        )
        top.resize((256, 256), Image.Resampling.NEAREST).save(
            args.preview / "whitebeam_log_top.png"
        )

    opaque = sum(1 for alpha in side.getchannel("A").tobytes() if alpha)
    print(f"wrote {TEXTURE_DIR / 'whitebeam_log.png'} ({opaque}/256 opaque pixels)")
    print(f"wrote {TEXTURE_DIR / 'whitebeam_log_top.png'}")


if __name__ == "__main__":
    main()
