#!/usr/bin/env python3
"""Deterministic share cards and icons from the bundled logo and Geist fonts.

Requires Pillow and rsvg-convert. Called by webmetadata.py during web builds.
"""
from functools import lru_cache
from io import BytesIO
from pathlib import Path
import subprocess

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[3]
SCALE = 2
WIDTH, HEIGHT = 1200, 630


@lru_cache(maxsize=None)
def font(size, weight="Regular", mono=False):
    filename = "GeistMono-Regular.ttf" if mono else "Geist.ttf"
    face = ImageFont.truetype(ROOT / "examples/browser/fonts" / filename, size * SCALE)
    if not mono:
        face.set_variation_by_name(weight)
    return face


@lru_cache(maxsize=None)
def logo(size):
    png = subprocess.check_output([
        "rsvg-convert", "--width", str(size), "--height", str(size),
        str(ROOT / "assets/logo.svg"),
    ])
    return Image.open(BytesIO(png)).convert("RGBA")


def icons(output):
    (output / "favicon.svg").write_bytes((ROOT / "assets/logo.svg").read_bytes())
    logo(32).save(output / "favicon.png")
    logo(48).save(output / "favicon.ico", sizes=[(16, 16), (32, 32), (48, 48)])
    apple = Image.new("RGB", (180, 180), "#fafafa")
    apple.paste(logo(152), (14, 14), logo(152))
    apple.save(output / "apple-touch-icon.png")


def render(output, title, description, path, title_image=None):
    image = Image.new("RGB", (WIDTH * SCALE, HEIGHT * SCALE), "#fafafa")
    draw = ImageDraw.Draw(image)

    def box(bounds, fill, radius=12, outline=None):
        draw.rounded_rectangle(tuple(v * SCALE for v in bounds), radius=radius * SCALE,
                               fill=fill, outline=outline, width=SCALE)

    def text(x, y, value, size=20, color="#71717a", weight="Regular", mono=False):
        draw.text((x * SCALE, y * SCALE), value, font=font(size, weight, mono), fill=color)

    def line(points, color="#e4e4e7", width=1):
        draw.line(tuple(v * SCALE for v in points), fill=color, width=width * SCALE)

    def wrapped(value, x, baseline, size, max_width, max_lines=3, color="#71717a", weight="Regular"):
        words = value.split()
        lines = []
        while words and len(lines) < max_lines:
            current = words.pop(0)
            while words and draw.textlength(current + " " + words[0], font=font(size, weight)) <= max_width * SCALE:
                current += " " + words.pop(0)
            lines.append(current)
        if words:
            while draw.textlength(lines[-1] + "…", font=font(size, weight)) > max_width * SCALE:
                lines[-1] = lines[-1][:-1]
            lines[-1] += "…"
        leading = round(size * 1.25)
        first = baseline - (len(lines) - 1) * leading
        for index, value in enumerate(lines):
            draw.text((x * SCALE, (first + index * leading) * SCALE), value, anchor="ls",
                      font=font(size, weight), fill=color)
        return first - size

    # An editorial grid gives the neutral palette a little depth without a gradient.
    for x in range(780, WIDTH, 24):
        for y in range(0, HEIGHT, 24):
            draw.ellipse((x * SCALE, y * SCALE, x * SCALE + 2, y * SCALE + 2), fill="#d4d4d8")
    image.paste(logo(62 * SCALE), (55 * SCALE, 46 * SCALE), logo(62 * SCALE))
    text(127, 53, "icedcn", 40, "#18181b", "SemiBold")
    # Anchor the final line first, then stack the title above the description.
    top = wrapped(description, 64, HEIGHT - 59, 23, 625)
    native_heading = title_image is not None and title_image.is_file()
    if not native_heading:
        heading = "Components for iced." if path == "/" else title
        wrapped(heading, 60, top - 32, 64, 650, 2, "#18181b", "SemiBold")

    # Keep motifs illustrative: they complement the page title, not fake a screenshot.
    box((768, 145, 1136, 490), "#e4e4e7", 22)
    box((760, 137, 1128, 482), "#ffffff", 22, "#d4d4d8")
    if path == "/create":
        text(790, 166, "Make it yours.", 24, "#18181b", "Medium")
        for i, color in enumerate(["#18181b", "#f97316", "#8b5cf6", "#0d9488", "#2563eb"]):
            box((790 + i * 61, 220, 839 + i * 61, 285), color, 9)
        box((790, 317, 1098, 367), "#18181b", 9)
        text(862, 327, "Your next app", 20, "#fafafa", "Medium")
        line((800, 412, 1088, 412), "#e4e4e7", 5)
        line((800, 412, 976, 412), "#8b5cf6", 5)
        box((967, 402, 987, 422), "#ffffff", 10, "#8b5cf6")
    elif path == "/docs/theming":
        text(790, 166, "Accent colors", 24, "#18181b", "Medium")
        # Dark primary colors from the theme builder.
        accents = [
            ("Rose", "#a50036"), ("Orange", "#9f2d00"), ("Amber", "#973c00"), ("Emerald", "#006045"),
            ("Cyan", "#005f78"), ("Blue", "#193cb8"), ("Violet", "#5d0ec0"), ("Fuchsia", "#8a0194"),
        ]
        for i, (name, color) in enumerate(accents):
            x, y = 790 + i % 4 * 80, 221 + i // 4 * 121
            box((x, y, x + 68, y + 68), color, 10)
            text(x, y + 75, name, 16, "#52525b")
    elif path == "/examples/receipts":
        text(791, 166, "Receipt", 25, "#18181b", "Medium")
        text(791, 208, "ORDER #0042", 14, mono=True)
        for y, label, amount in [(266, "Components", "12"), (310, "Possibilities", "∞")]:
            text(791, y, label, 18)
            text(1058, y, amount, 18, "#18181b", mono=True)
        line((791, 355, 1095, 355))
        text(791, 382, "Made with icedcn", 18, "#18181b", "Medium")
        box((791, 426, 895, 452), "#dcfce7", 13)
        text(814, 429, "Ready", 14, "#166534", "Medium")
    elif path == "/docs/changelog":
        text(790, 166, "Recent commits", 24, "#18181b", "Medium")
        changes = [("0643768", "Command dialog"), ("c62bcf3", "Disclosure indicator"),
                   ("6079550", "Keyed accordion")]
        for i, (commit, summary) in enumerate(changes):
            y = 230 + i * 79
            if i:
                line((790, y - 21, 1098, y - 21))
            box((790, y, 882, y + 36), "#f4f4f5", 7)
            text(802, y + 6, commit, 16, "#52525b", mono=True)
            text(898, y + 4, summary, 19, "#18181b", "Medium")
    elif path == "/docs/conversations":
        text(790, 166, "Messages", 24, "#18181b", "Medium")
        box((790, 221, 1058, 275), "#f4f4f5", 20)
        text(809, 234, "Can you review my PR?", 20, "#18181b")
        box((858, 293, 1098, 347), "#18181b", 20)
        text(877, 306, "Just left a comment.", 20, "#fafafa")
        box((790, 365, 878, 419), "#f4f4f5", 20)
        for x in (812, 829, 846):
            box((x, 387, x + 10, 397), "#a1a1aa", 5)
    elif path == "/docs/components":
        text(790, 166, "Profile", 24, "#18181b", "Medium")
        text(790, 230, "Name", 19, "#18181b", "Medium")
        box((790, 267, 1098, 323), "#ffffff", 9, "#d4d4d8")
        text(807, 282, "Display name", 19)
        box((790, 366, 906, 420), "#18181b", 9)
        text(825, 379, "Save", 20, "#fafafa", "Medium")
    elif path.startswith("/docs/"):
        if path == "/docs/installation":
            label = "Terminal"
            lines = ["$ icedcn new my-app", "$ cd my-app", "$ cargo run"]
        elif path == "/docs/cargo":
            label = "Cargo.toml"
            lines = ["[dependencies.icedcn]", "features = [", '    "markdown",', '    "svg",', "]"]
        else:
            label = "src/main.rs"
            lines = ["column![", '    text("Profile"),', '    button("Save"),', "]", ".spacing(12)"]
        text(790, 166, label, 24, "#18181b", "Medium")
        box((790, 221, 1098, 449), "#18181b", 12)
        for i, value in enumerate(lines):
            color = "#c4b5fd" if value in ("column![", "]", "[dependencies.icedcn]") else "#fafafa"
            text(810, 245 + i * 39, value, 19, color, mono=True)
    else:
        text(791, 166, "Build something.", 24, "#18181b", "Medium")
        box((790, 226, 1098, 277), "#ffffff", 9, "#d4d4d8")
        text(807, 240, "Your next idea", 18)
        box((790, 297, 978, 347), "#18181b", 9)
        text(830, 310, "Get started", 19, "#fafafa", "Medium")
        box((998, 306, 1098, 338), "#e4e4e7", 16)
        box((1069, 309, 1095, 335), "#ffffff", 13)
        box((790, 390, 813, 413), "#18181b", 5)
        line((796, 401, 801, 406, 808, 397), "#ffffff", 2)
        text(827, 389, "Ready when you are", 18, "#52525b")
        for i, height in enumerate([14, 25, 21, 37, 30, 47]):
            box((990 + i * 17, 458 - height, 1000 + i * 17, 458), "#a1a1aa" if i < 5 else "#18181b", 3)

    image = image.resize((WIDTH, HEIGHT), Image.Resampling.LANCZOS)
    if native_heading:
        # iced renders the title at the final card resolution.
        with Image.open(title_image) as label:
            image.paste(label, (60, top - label.height - 12))
    image.save(output, optimize=True)
