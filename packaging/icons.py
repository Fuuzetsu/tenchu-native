#!/usr/bin/env python3
"""Produce platform icon resources from the selected, transparent Cut seal."""

import argparse
import math
from pathlib import Path

from PIL import Image


def generate(source, destination):
    with Image.open(source) as image:
        image = image.convert("RGBA")
        bounds = image.getchannel("A").point(lambda a: 255 if a >= 16 else 0).getbbox()
        if bounds is None:
            raise ValueError("The application icon is empty")
        image = image.crop(bounds)

    def render(size, adaptive=False):
        extent = math.hypot(*image.size) if adaptive else max(image.size)
        scale = size * (66 / 108 if adaptive else 0.9) / extent
        dimensions = tuple(max(1, round(n * scale)) for n in image.size)
        resized = image.resize(dimensions, Image.Resampling.LANCZOS)
        canvas = Image.new("RGBA", (size, size))
        canvas.alpha_composite(resized, tuple((size - n) // 2 for n in dimensions))
        return canvas

    def png(path, size, adaptive=False):
        path = destination / path
        path.parent.mkdir(parents=True, exist_ok=True)
        render(size, adaptive).save(path, optimize=True)

    destination.mkdir(parents=True, exist_ok=True)
    png("icon-256.png", 256)
    sizes = [16, 24, 32, 48, 64, 128, 256]
    render(256).save(destination / "tenchu.ico", sizes=[(n, n) for n in sizes])
    (destination / "web").mkdir(exist_ok=True)
    render(48).save(destination / "web/favicon.ico", sizes=[(n, n) for n in [16, 32, 48]])
    png("web/favicon-32.png", 32)
    png("web/icon-192.png", 192)
    png("web/icon-512.png", 512)

    ps4 = Image.new("RGBA", (512, 512), "#f5f2e9")
    ps4.alpha_composite(render(512))
    ps4.convert("RGB").save(destination / "ps4.png", optimize=True)

    vita = destination / "vita"
    live = vita / "livearea/contents"
    live.mkdir(parents=True)
    render(128).quantize(256).save(vita / "icon0.png")
    gate = Image.new("RGBA", (280, 158), "#f5f2e9")
    gate.alpha_composite(render(146), (67, 6))
    gate.quantize(256).save(live / "startup.png")
    background = Image.new("RGBA", (840, 500), "#0e1118")
    seal = render(576)
    seal.putalpha(seal.getchannel("A").point(lambda a: a // 3))
    background.alpha_composite(seal, (-105, -45))
    background.quantize(256).save(live / "bg.png")

    android = destination / "android"
    for density, size in [("mdpi", 48), ("hdpi", 72), ("xhdpi", 96), ("xxhdpi", 144), ("xxxhdpi", 192)]:
        png(f"android/mipmap-{density}/ic_launcher.png", size)
        png(f"android/drawable-{density}/ic_launcher_foreground.png", size * 108 // 48, adaptive=True)
    adaptive = android / "mipmap-anydpi-v26"
    adaptive.mkdir()
    (adaptive / "ic_launcher.xml").write_text(
        '<?xml version="1.0" encoding="utf-8"?>\n'
        '<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">\n'
        '    <background android:drawable="@color/icon_background" />\n'
        '    <foreground android:drawable="@drawable/ic_launcher_foreground" />\n'
        '</adaptive-icon>\n'
    )
    (android / "values").mkdir()
    (android / "values/colors.xml").write_text(
        '<?xml version="1.0" encoding="utf-8"?>\n'
        '<resources><color name="icon_background">#f5f2e9</color></resources>\n'
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    generate(args.source, args.destination)
