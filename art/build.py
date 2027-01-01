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


def shape(d, key):
    return f'<path d="{d}" fill="{HEX[key]}"/>'


# ── Systems ──────────────────────────────────────────────────────────────────

def linux():
    """A penguin, seen from the front."""
    return [
        f'<ellipse cx="180" cy="220" rx="112" ry="126" fill="{HEX["a"]}"/>',
        f'<ellipse cx="180" cy="100" rx="74" ry="88" fill="{HEX["a"]}"/>',
        shape("M 84 170 C 40 210 26 250 34 276 C 56 274 82 250 96 226 Z", "a"),
        shape("M 276 170 C 320 210 334 250 326 276 C 304 274 278 250 264 226 Z", "a"),
        f'<ellipse cx="180" cy="238" rx="78" ry="96" fill="{HEX["w"]}"/>',
        disc(152, 84, 23, "w"), disc(208, 84, 23, "w"),
        disc(158, 88, 11, "k"), disc(202, 88, 11, "k"),
        poly([(142, 118), (218, 118), (180, 150)], "b"),
        f'<ellipse cx="118" cy="334" rx="62" ry="22" fill="{HEX["b"]}"/>',
        f'<ellipse cx="242" cy="334" rx="62" ry="22" fill="{HEX["b"]}"/>',
    ]


def arch():
    return [shape("M 180 8 C 164 48 154 74 136 112 C 147 124 160 137 182 153 "
                  "C 158 143 142 133 130 123 C 107 171 71 240 8 352 "
                  "C 58 323 97 305 133 298 C 131 291 130 284 130 276 L 130 274 "
                  "C 131 242 148 217 168 219 C 188 221 203 246 202 278 C 202 285 201 291 200 297 "
                  "C 236 305 275 323 352 352 C 338 326 326 303 314 281 C 296 267 277 249 238 229 "
                  "C 265 236 284 244 299 253 C 181 34 192 42 180 8 Z", "a")]


def debian():
    """The swirl, as a line that gets wider and thinner."""
    points, turns = [], 1.9
    for i in range(121):
        t = i / 120
        r = 150 * (1 - t) ** 0.85 + 20
        points.append(polar(184 - 18 * t, 176 + 4 * t, r, 70 - 360 * turns * t))
    out = []
    for i, ((x1, y1), (x2, y2)) in enumerate(zip(points, points[1:])):
        t = i / 120
        out.append(path(f"M {x1:.1f} {y1:.1f} L {x2:.1f} {y2:.1f}", "a", 10 + 26 * math.sin(math.pi * min(1, t * 1.15)) ** 0.8))
    return out


def ubuntu():
    """Three people who hold hands in a circle."""
    out = [disc(180, 180, 172, "a"), ring(180, 180, 84, "w", 30)]
    for deg in (0, 120, 240):
        x, y = polar(180, 180, 116, deg + 180)
        out.append(path("M 180 180 L {:.1f} {:.1f}".format(*polar(180, 180, 130, deg + 120 + 120)), "a", 14, "butt"))
        out.append(disc(x, y, 38, "a"))
        out.append(disc(x, y, 26, "w"))
    return out


def fedora():
    return [
        disc(180, 180, 172, "a"),
        path("M 246 92 C 200 76 168 104 168 146 L 168 250 C 168 292 128 304 100 284 C 72 262 82 212 124 212", "w", 30),
        path("M 124 212 L 226 212", "w", 30),
    ]


def nixos():
    """Six lambdas in the shape of a snowflake."""
    points = [(-98, 5), (25, 217), (-32, 218), (-64, 161), (-97, 217), (-125, 217), (-139, 193), (-92, 112), (-126, 54)]
    return [f'<g transform="translate(180 180) scale(0.69) rotate({i * 60})">{poly(points, "ab"[i % 2])}</g>'
            for i in range(6)]


def alpine():
    hexagon = [polar(180, 180, 174, i * 60) for i in range(6)]
    return [poly(hexagon, "a"),
            path("M 54 236 L 142 148 L 230 236", "w", 27),
            path("M 196 176 L 226 146 L 312 232", "w", 27)]


def manjaro():
    return [f'<rect x="20" y="20" width="200" height="90" fill="{HEX["a"]}"/>',
            f'<rect x="20" y="110" width="90" height="230" fill="{HEX["a"]}"/>',
            f'<rect x="130" y="130" width="90" height="210" fill="{HEX["a"]}"/>',
            f'<rect x="240" y="20" width="100" height="320" fill="{HEX["a"]}"/>']


def macos():
    return [
        shape("M 180 112 C 214 88 276 86 306 130 C 250 166 258 240 318 262 "
              "C 300 312 266 352 236 352 C 212 352 204 338 180 338 C 156 338 146 352 122 352 "
              "C 78 352 36 268 36 200 C 36 104 130 76 180 112 Z", "a"),
        shape("M 178 90 C 174 48 204 14 244 8 C 250 50 220 88 178 90 Z", "a"),
    ]


def pc():
    """A screen with a prompt, and a tower next to it."""
    def box(x, y, w, h, key):
        return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{HEX[key]}"/>'
    return [
        box(5, 60, 220, 180, "a"), box(20, 80, 190, 140, "k"),
        path("M 46 112 L 82 142 L 46 172", "w", 15), path("M 96 178 L 146 178", "w", 15, "butt"),
        box(95, 240, 40, 50, "b"), box(50, 290, 130, 20, "a"),
        box(245, 20, 110, 290, "a"), box(260, 40, 80, 20, "k"), box(260, 80, 80, 20, "k"),
        disc(300, 164, 36, "k"), disc(300, 164, 22, "b"), disc(300, 250, 36, "k"), disc(300, 250, 22, "b"),
    ]


# ── Languages ────────────────────────────────────────────────────────────────

def rust():
    """A gear with an R."""
    out = []
    for i in range(24):
        a = i * 15
        out.append(poly([polar(180, 180, 140, a - 6), polar(180, 180, 174, a - 2.5),
                         polar(180, 180, 174, a + 2.5), polar(180, 180, 140, a + 6)], "a"))
    out.append(ring(180, 180, 132, "a", 34))
    out.append(path("M 128 262 L 128 108", "a", 34, "butt"))
    out.append(path("M 112 122 L 200 122 C 242 122 242 184 200 184 L 128 184", "a", 30, "butt"))
    out.append(path("M 184 190 L 244 262", "a", 34, "butt"))
    return out


def python():
    body = ("M 178 10 C 118 10 104 34 104 62 L 104 98 L 184 98 L 184 112 L 70 112 "
            "C 32 112 10 142 10 182 C 10 226 32 250 66 250 L 92 250 L 92 212 "
            "C 92 184 114 164 142 164 L 218 164 C 242 164 258 146 258 122 L 258 62 "
            "C 258 30 230 10 178 10 Z")
    return [shape(body, "a"), disc(142, 56, 15, "w"),
            f'<g transform="rotate(180 180 180)">{shape(body, "b")}{disc(142, 56, 15, "w")}</g>']


def go():
    """The word with lines of speed."""
    return [
        path("M 30 132 L 92 132", "b", 20, "butt"),
        path("M 4 172 L 74 172", "b", 20, "butt"),
        path("M 40 212 L 84 212", "b", 20, "butt"),
        path("M 208 142 C 190 108 116 112 108 178 C 102 246 190 262 206 186 L 160 186", "a", 32, "butt"),
        ring(280, 180, 58, "a", 32),
    ]


def square(letters):
    return [f'<rect x="20" y="20" width="320" height="320" fill="{HEX["a"]}"/>'] + letters


S = "M 306 196 C 290 168 232 166 232 202 C 232 244 308 226 308 272 C 308 314 240 312 222 278"


def javascript():
    return square([path("M 168 166 L 168 270 C 168 312 116 312 102 278", "w", 30, "butt"), path(S, "w", 30, "butt")])


def typescript():
    return square([path("M 82 182 L 206 182", "w", 30, "butt"), path("M 144 182 L 144 314", "w", 32, "butt"),
                   path(S, "w", 30, "butt")])


def c_family():
    hexagon = [polar(180, 180, 172, i * 60 - 90) for i in range(6)]
    (x1, y1), (x2, y2) = polar(180, 180, 76, -42), polar(180, 180, 76, 42)
    return [poly(hexagon, "a"),
            path(f"M {x1:.1f} {y1:.1f} A 76 76 0 1 0 {x2:.1f} {y2:.1f}", "w", 42, "butt")]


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
    "LINUX": (linux, {
        "b": (0xFFC83D, 0xF59E0B, False), "a": (0x5B6675, 0x343B46, False),
        "w": (0xFFFFFF, 0xDDE3EA, True), "k": (0x14181D, 0x14181D, False)}),
    "ARCH": (arch, {"a": (0x4FC3F7, 0x1793D1, False)}),
    "DEBIAN": (debian, {"a": (0xF0437A, 0xC70036, False)}),
    "UBUNTU": (ubuntu, {"a": (0xFF7A45, 0xD9430F, False), "w": (0xFFFFFF, 0xFFEDE6, True)}),
    "FEDORA": (fedora, {"a": (0x6FA8EB, 0x2F5FA8, False), "w": (0xFFFFFF, 0xE6EFFB, True)}),
    "NIXOS": (nixos, {"a": (0x8CC8F0, 0x6FB0E0, False), "b": (0x6C8FE0, 0x4A68B8, False)}),
    "ALPINE": (alpine, {"a": (0x3F8FC4, 0x0D597F, False), "w": (0xFFFFFF, 0xE3F2FA, True)}),
    "MANJARO": (manjaro, {"a": (0x4FDDA0, 0x2FA876, False)}),
    "MACOS": (macos, {"a": (0xE8ECF1, 0x9AA4B0, False)}),
    "PC": (pc, {
        "a": (0x7DD3C8, 0x3B8C96, False), "b": (0xB79BFF, 0x8B5CF6, False),
        "w": (0xEFFFF8, 0xEFFFF8, False), "k": (0x1B2530, 0x141B24, True)}),
    "RUST": (rust, {"a": (0xF5A06B, 0xC4532D, False)}),
    "PYTHON": (python, {
        "a": (0x5FA4DC, 0x2F6CA3, False), "b": (0xFFE873, 0xFFC331, False), "w": (0xFFFFFF, 0xFFFFFF, True)}),
    "GO": (go, {"a": (0x4FDCF7, 0x00A3CC, False), "b": (0x8BE9FA, 0x4CC7E0, False)}),
    "JAVASCRIPT": (javascript, {"a": (0xFFEB5C, 0xEBCB1E, False), "w": (0x2A2A20, 0x1E1E14, True)}),
    "TYPESCRIPT": (typescript, {"a": (0x4F9BE8, 0x2A66AC, False), "w": (0xFFFFFF, 0xE6F0FB, True)}),
    "C": (c_family, {"a": (0x7B9BE0, 0x3A56A8, False), "w": (0xFFFFFF, 0xE8EEFB, True)}),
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
