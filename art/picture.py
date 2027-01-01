#!/usr/bin/env python3
"""Turn coloured terminal output into a picture for the README. Needs Pillow.

    script -qc "stty cols 112; COLORTERM=truecolor opsfetch repo" /dev/null | python3 art/picture.py FONT BOLD_FONT docs/repo.png
"""
import re
import sys

from PIL import Image, ImageDraw, ImageFont

CW, CH, PAD = 10, 20, 24
BG, FG = (17, 20, 27), (192, 202, 245)
BASE = [(65, 72, 104), (247, 118, 142), (158, 206, 106), (224, 175, 104),
        (122, 162, 247), (187, 154, 247), (125, 207, 255), (192, 202, 245)]
BRIGHT = [(86, 95, 137), (255, 145, 165), (185, 230, 130), (245, 200, 130),
          (150, 185, 255), (210, 180, 255), (160, 225, 255), (255, 255, 255)]
# Filled quarters: 1 top left, 2 top right, 4 bottom left, 8 bottom right
QUADRANTS = " ▘▝▀▖▌▞▛▗▚▐▜▄▙▟█"


def cells(text):
    """Yield lines of (character, colour, background, bold)."""
    fg, bg, bold, dim = FG, None, False, False
    for line in text.replace("\r", "").strip("\n").split("\n"):
        row = []
        for code, char in re.findall(r"\x1b\[([\d;]*)m|(.)", line):
            if char:
                color = tuple((a + b) // 2 for a, b in zip(fg, BG)) if dim else fg
                row.append((char, color, bg, bold))
                continue
            n = [int(x or 0) for x in code.split(";")]
            if n[0] in (38, 48):
                fg, bg = (tuple(n[2:5]), bg) if n[0] == 38 else (fg, tuple(n[2:5]))
            elif n[0] == 0:
                fg, bg, bold, dim = FG, None, False, False
            elif n[0] == 1:
                bold = True
            elif n[0] == 2:
                dim = True
            elif n[0] == 39:
                fg = FG
            elif 30 <= n[0] < 38:
                fg = BASE[n[0] - 30]
            elif 90 <= n[0] < 98:
                fg = BRIGHT[n[0] - 90]
        yield row


def draw_cell(d, x, y, char, color, bg, font):
    mx, my = x + CW // 2, y + CH // 2
    if bg:
        d.rectangle((x, y, x + CW - 1, y + CH - 1), fill=bg)
    if char in QUADRANTS:
        mask = QUADRANTS.index(char)
        for i, (qx, qy) in enumerate([(x, y), (mx, y), (x, my), (mx, my)]):
            if mask >> i & 1:
                d.rectangle((qx, qy, qx + CW // 2 - 1, qy + CH // 2 - 1), fill=color)
    elif "▁" <= char <= "█":
        d.rectangle((x, y + CH - (ord(char) - 0x2580) * CH // 8, x + CW - 2, y + CH - 1), fill=color)
    elif char == "░":
        d.rectangle((x, y, x + CW - 1, y + CH - 1), fill=tuple((a + 3 * b) // 4 for a, b in zip(color, BG)))
    elif char == "─":
        d.line((x, my, x + CW, my), fill=color)
    elif char == "│":
        d.line((mx, y, mx, y + CH), fill=color)
    elif char in "╭╮╰╯":
        ex, ey = (x + CW if char in "╭╰" else x), (y + CH if char in "╭╮" else y)
        sx, sy = (1 if ex > mx else -1), (1 if ey > my else -1)
        d.line([(ex, my), (mx + 3 * sx, my), (mx + sx, my + sy), (mx, my + 3 * sy), (mx, ey)], fill=color)
    elif char == "■":
        d.rectangle((x, my - 5, x + CW - 1, my + 4), fill=color)
    elif char == "●":
        d.ellipse((x, my - 5, x + CW - 1, my + 4), fill=color)
    else:
        d.text((x, y + 15), char, font=font, fill=color, anchor="ls")


def main():
    regular, bold, target = sys.argv[1:]
    fonts = {False: ImageFont.truetype(regular, 16), True: ImageFont.truetype(bold, 16)}
    rows = list(cells(sys.stdin.read()))
    size = (max(map(len, rows)) * CW + 2 * PAD, len(rows) * CH + 2 * PAD)
    image = Image.new("RGBA", size, (0, 0, 0, 0))
    d = ImageDraw.Draw(image)
    d.rounded_rectangle((0, 0, size[0] - 1, size[1] - 1), 12, fill=BG)
    for j, row in enumerate(rows):
        for i, (char, color, bg, is_bold) in enumerate(row):
            if char != " " or bg:
                draw_cell(d, PAD + i * CW, PAD + j * CH, char, color, bg, fonts[is_bold])
    image.save(target, optimize=True)


if __name__ == "__main__":
    main()
