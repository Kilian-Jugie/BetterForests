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

# Warm light-brown bark. Keeping the palette here makes a future tweak a one-place change.
BASE = (141, 104, 68)
DARK = (108, 79, 49)
LIGHT = (164, 128, 84)
GREEN = (94, 112, 68)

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
    rng = random.Random(SEED)
    image = Image.new("RGBA", (SIZE, SIZE))
    cx = cy = 7.5
    for y in range(SIZE):
        for x in range(SIZE):
            dx, dy = x - cx, y - cy
            distance = math.hypot(dx, dy)
            ring = 0.5 + 0.5 * math.sin(distance * 1.8 + 0.4)
            mix = 0.40 + 0.32 * ring
            red = DARK[0] * (1 - mix) + LIGHT[0] * mix
            green = DARK[1] * (1 - mix) + LIGHT[1] * mix
            blue = DARK[2] * (1 - mix) + LIGHT[2] * mix
            if distance > 4.5 and rng.random() < 0.13:
                amount = rng.uniform(0.12, 0.24)
                red = red * (1 - amount) + GREEN[0] * amount
                green = green * (1 - amount) + GREEN[1] * amount
                blue = blue * (1 - amount) + GREEN[2] * amount
            image.putpixel((x, y), (round(red), round(green), round(blue), 255))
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
