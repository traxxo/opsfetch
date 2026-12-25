#!/usr/bin/env python3
"""Draw the opsfetch logos and write them to src/art_data.rs as pixel maps.

Needs rsvg-convert (librsvg) and Pillow. Run from the repository root:

    python3 art/build.py

A logo is COLS x ROWS terminal cells. Every cell is split in 2x2 pixels, so a
pixel is half as wide as it is tall. The drawings use a 360x360 canvas with
flat colours; each colour stands for one palette entry, and the gradients are
added by opsfetch itself when it prints the logo (src/art.rs).
"""
import io
import math
import subprocess
from collections import Counter

from PIL import Image

COLS, ROWS = 36, 18
W, H = COLS * 2, ROWS * 2
SS = 4  # samples per pixel width

# Flat drawing colours. The key is the letter used in the pixel maps.
KEYS = {
    "a": (255, 0, 0), "b": (0, 255, 0), "c": (0, 0, 255),
    "d": (255, 255, 0), "e": (255, 0, 255), "f": (0, 255, 255),
    "g": (128, 0, 0), "h": (0, 128, 0), "i": (0, 0, 128),
    "w": (255, 255, 255), "k": (0, 0, 0),
}
HEX = {k: "#%02x%02x%02x" % v for k, v in KEYS.items()}


def poly(points, key, extra=""):
    pts = " ".join(f"{x:.1f},{y:.1f}" for x, y in points)
    return f'<polygon points="{pts}" fill="{HEX[key]}" {extra}/>'


def path(d, key, width, cap="round"):
    return (f'<path d="{d}" fill="none" stroke="{HEX[key]}" stroke-width="{width}" '
            f'stroke-linecap="{cap}" stroke-linejoin="round"/>')


def disc(x, y, r, key):
    return f'<circle cx="{x}" cy="{y}" r="{r}" fill="{HEX[key]}"/>'


def ring(x, y, r, key, width):
    return (f'<circle cx="{x}" cy="{y}" r="{r}" fill="none" stroke="{HEX[key]}" '
            f'stroke-width="{width}"/>')


def polar(cx, cy, r, deg):
    a = math.radians(deg)
    return cx + r * math.cos(a), cy + r * math.sin(a)


def stack():
    """Three floating slabs of a rack: the ops stack."""
    out = []
    cx, half, rise, thick = 180, 164, 72, 44
    for y, (top, left, right) in ((236, "ghi"), (156, "def"), (76, "abc")):
        out.append(poly([(cx - half, y), (cx, y + rise), (cx, y + rise + thick), (cx - half, y + thick)], left))
        out.append(poly([(cx + half, y), (cx, y + rise), (cx, y + rise + thick), (cx + half, y + thick)], right))
        out.append(poly([(cx, y - rise), (cx + half, y), (cx, y + rise), (cx - half, y)], top))
        # status lights on the left face
        for i in range(3):
            x = 40 + i * 25
            ly = round((y + (x + 5 - (cx - half)) * rise / half + thick / 2 - 10) / 10) * 10
            out.append(f'<rect x="{x}" y="{ly}" width="10" height="20" fill="{HEX["k"]}"/>')
    # a prompt on the top slab
    out.append(path("M 128 56 L 172 76 L 128 96", "w", 15))
    out.append(path("M 192 98 L 236 98", "w", 14, "butt"))
    return out


def kubernetes():
    cx, cy = 180, 184
    hept = [polar(cx, cy, 158, -90 + i * 360 / 7) for i in range(7)]
    out = [poly(hept, "a", f'stroke="{HEX["a"]}" stroke-width="36" stroke-linejoin="round"')]
    out.append(ring(cx, cy, 78, "w", 17))
    for i in range(7):
        a = -90 + i * 360 / 7
        (x1, y1), (x2, y2) = polar(cx, cy, 26, a), polar(cx, cy, 128, a)
        out.append(path(f"M {x1:.1f} {y1:.1f} L {x2:.1f} {y2:.1f}", "w", 13))
    out.append(disc(cx, cy, 27, "w"))
    out.append(disc(cx, cy, 11, "a"))
    return out


def terraform():
    def left(x, y):
        return [(x, y), (x + 100, y + 58), (x + 100, y + 170), (x, y + 112)]

    def right(x, y):
        return [(x, y + 58), (x + 100, y), (x + 100, y + 112), (x, y + 170)]

    s = 'transform="translate(3 0) scale(1.0 0.9)"'
    return [f"<g {s}>",
            poly(left(16, 8), "a"), poly(left(127, 72), "a"),
            poly(left(127, 198 + 0), "a"), poly(right(238, 72), "b"), "</g>"]


def ansible():
    return [disc(180, 180, 172, "a"),
            path("M 104 268 L 184 82 L 262 268", "w", 27),
            path("M 146 172 L 258 264", "w", 24)]


def actions():
    return [
        path("M 104 170 L 104 246 Q 104 284 142 284 L 210 284", "b", 20),
        path("M 170 92 L 214 92 Q 240 92 240 118 L 240 160", "b", 20),
        disc(104, 92, 86, "a"),
        poly([(78, 46), (78, 138), (154, 92)], "w", f'stroke="{HEX["w"]}" stroke-width="8" stroke-linejoin="round"'),
        disc(262, 196, 0, "c"),
        disc(264, 270, 82, "c"),
        path("M 224 272 L 254 302 L 306 240", "w", 21),
        disc(240, 160, 22, "b"),
    ]


def docker():
    out = []
    size, step = 40, 50  # whole pixels, so that all containers look the same
    grid = [(3, 0), (1, 1), (2, 1), (3, 1), (0, 2), (1, 2), (2, 2), (3, 2), (4, 2)]
    for col, row in grid:
        x, y = 20 + col * step, 30 + row * step
        out.append(f'<rect x="{x}" y="{y}" width="{size}" height="{size}" fill="{HEX["b"]}"/>')
        for bar in (10, 25):
            out.append(f'<rect x="{x + bar}" y="{y + 10}" width="5" height="20" fill="{HEX["c"]}"/>')
    body = ("M 8 182 L 272 182 C 296 182 300 164 294 148 C 288 132 292 116 304 104 "
            "C 318 114 326 130 326 146 C 338 142 350 144 358 150 C 352 174 334 184 312 186 "
            "C 292 262 236 312 146 312 C 58 312 8 262 8 182 Z")
    out.append(f'<path d="{body}" fill="{HEX["a"]}"/>')
    out.append(disc(90, 228, 14, "w"))
    out.append(path("M 42 262 Q 92 300 142 262", "c", 12))
    out.append(path("M 6 340 Q 36 318 64 340 T 122 340 T 180 340 T 238 340 T 296 340 T 354 340", "d", 13))
    return out


def gitops():
    out = []
    cx = cy = 180
    for start, key in ((200, "a"), (20, "b")):
        x1, y1 = polar(cx, cy, 142, start)
        x2, y2 = polar(cx, cy, 142, start + 122)
        out.append(path(f"M {x1:.1f} {y1:.1f} A 142 142 0 0 1 {x2:.1f} {y2:.1f}", key, 40, "butt"))
        tip = polar(cx, cy, 142, start + 158)
        out.append(poly([polar(cx, cy, 96, start + 119), polar(cx, cy, 188, start + 119), tip], key))
    # branch and merge in the middle
    out.append(path("M 146 128 L 146 232", "w", 16))
    out.append(path("M 146 206 Q 214 204 214 150", "w", 16))
    for x, y in ((146, 125), (146, 235), (216, 145)):
        out.append(disc(x, y, 23, "c"))
        out.append(f'<rect x="{x - 6}" y="{y // 10 * 10 - 5}" width="10" height="20" fill="{HEX["k"]}"/>')
    return out


def git():
    sq = f'<rect x="58" y="58" width="244" height="244" rx="26" fill="{HEX["a"]}" transform="rotate(45 180 180)"/>'
    return [sq,
            path("M 122 58 L 180 116 L 180 262", "w", 19),
            path("M 180 118 L 244 182", "w", 19),
            disc(180, 116, 25, "w"), disc(180, 262, 25, "w"), disc(244, 184, 25, "w")]


# name -> (drawing, {key: (gradient start, gradient end, drawn as a hole without colour)})
LOGOS = {
    "DEFAULT": (stack, {
        "a": (0x5EF1FF, 0x22B8F0, False), "b": (0x1595D3, 0x0F75B8, True), "c": (0x0E5C97, 0x0A4678, True),
        "d": (0xB79BFF, 0x8B5CF6, False), "e": (0x7440E0, 0x5B2DC0, True), "f": (0x4C249F, 0x3A1A80, True),
        "g": (0xFF8AD0, 0xF43F9E, False), "h": (0xC8267C, 0xA31B63, True), "i": (0x861550, 0x690F3E, True),
        "k": (0xEFFFF8, 0xEFFFF8, False), "w": (0xFFFFFF, 0xF2FBFF, True)}),
    "K8S": (kubernetes, {"a": (0x5C93FF, 0x1E4FC2, False), "w": (0xFFFFFF, 0xDCE8FF, True)}),
    "TERRAFORM": (terraform, {"a": (0xA877F0, 0x6C34B4, False), "b": (0x6A35B8, 0x42187F, False)}),
    "ANSIBLE": (ansible, {"a": (0xFF4B4B, 0xB80012, False), "w": (0xFFFFFF, 0xFFE3E3, True)}),
    "GITHUB_ACTIONS": (actions, {
        "a": (0x58A6FF, 0x1668DC, False), "b": (0x8B98A9, 0x66727F, False),
        "c": (0x56D364, 0x1F8A3B, False), "w": (0xFFFFFF, 0xF0FFF4, True)}),
    "DOCKER": (docker, {
        "a": (0x3FB0FF, 0x0B63C4, False), "b": (0x86D3FF, 0x3E9BEA, False), "c": (0x1C6FC0, 0x0A4C94, True),
        "d": (0x2FE0E8, 0x3B82F6, False), "w": (0xFFFFFF, 0xFFFFFF, True)}),
    "GITOPS": (gitops, {
        "a": (0x4FD1FF, 0x3B6CF6, False), "b": (0xB07CFF, 0xE0409E, False),
        "c": (0xFFB454, 0xF0662E, False), "k": (0x7A2E10, 0x7A2E10, True), "w": (0xFFFFFF, 0xE8ECF5, False)}),
    "GIT": (git, {"a": (0xFF7A4D, 0xD63A1C, False), "w": (0xFFFFFF, 0xFFEDE6, True)}),
}


def raster(shapes):
    svg = (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 360 360" '
           f'shape-rendering="crispEdges">{"".join(shapes)}</svg>')
    png = subprocess.run(["rsvg-convert", "-w", str(W * SS), "-h", str(H * SS * 2)],
                         input=svg.encode(), stdout=subprocess.PIPE, check=True).stdout
    return Image.open(io.BytesIO(png)).convert("RGBA")


def pixel_map(shapes):
    px = raster(shapes).load()
    rows = []
    for y in range(H):
        row = ""
        for x in range(W):
            votes = Counter()
            for sy in range(SS * 2):
                for sx in range(SS):
                    r, g, b, alpha = px[x * SS + sx, y * SS * 2 + sy]
                    votes[" " if alpha < 128 else
                          min(KEYS, key=lambda k: sum((p - q) ** 2 for p, q in zip(KEYS[k], (r, g, b))))] += 1
            row += votes.most_common(1)[0][0]
        rows.append(row)
    return rows


def main():
    out = ["// Written by art/build.py. Change the drawings there, not here.", "",
           "use crate::art::{Ink, Logo};", ""]
    for name, (draw, inks) in LOGOS.items():
        rows = pixel_map(draw())
        unknown = set("".join(rows)) - set(inks) - {" "}
        assert not unknown, f"{name}: no ink for {unknown}"
        out.append(f"pub const LOGO_{name}: Logo = Logo {{")
        out.append("    inks: &[")
        for key, (start, end, hole) in inks.items():
            out.append(f"        Ink {{ key: b'{key}', from: 0x{start:06X}, to: 0x{end:06X}, hole: {str(hole).lower()} }},")
        out.append("    ],")
        out.append("    pixels: &[")
        out.extend(f'        "{row}",' for row in rows)
        out.append("    ],")
        out.append("};")
        out.append("")
    with open("src/art_data.rs", "w") as f:
        f.write("\n".join(out[:-1]) + "\n")


if __name__ == "__main__":
    main()
