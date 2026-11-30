#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# Draws Cupcat's bundled sticker graphics: original flat designs, made
# with PIL from simple shapes and DejaVu Bold. Nothing here copies
# CapCut's sticker art, brand characters, or any licensed graphic.
# Run from the repo root: python3 scripts/draw-stickers.py
# Output: src/crates/concat/ui/assets/stickers/<id>.png (512x512 RGBA).
"""Draw Cupcat's original sticker graphics (15 across 4 groups)."""

import math
import os
from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
OUT = os.path.join(ROOT, "src", "crates", "concat", "ui", "assets", "stickers")
FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"

SIZE = 512
RED = (229, 57, 53)
DARK_RED = (183, 28, 28)
GREEN = (67, 160, 71)
YELLOW = (255, 193, 7)
GOLD_DARK = (245, 127, 23)
BLUE = (30, 136, 229)
ORANGE = (251, 140, 0)
MAGENTA = (216, 27, 96)
PINK = (236, 64, 122)
INK = (33, 33, 33)
WHITE = (255, 255, 255)


def font_for(draw, text, max_w, start):
    size = start
    while size > 10:
        f = ImageFont.truetype(FONT, size)
        if draw.textlength(text, font=f) <= max_w:
            return f
        size -= 4
    return ImageFont.truetype(FONT, 10)


def star_points(cx, cy, outer, inner, points=5, rot=-90):
    pts = []
    for i in range(points * 2):
        r = outer if i % 2 == 0 else inner
        a = math.radians(rot + i * 180 / points)
        pts.append((cx + r * math.cos(a), cy + r * math.sin(a)))
    return pts


def sparkle_points(cx, cy, r):
    # A 4-point sparkle: long points, pinched waist.
    pts = []
    for i, (dx, dy) in enumerate([(0, -1), (0.22, -0.22), (1, 0), (0.22, 0.22),
                                  (0, 1), (-0.22, 0.22), (-1, 0), (-0.22, -0.22)]):
        pts.append((cx + dx * r, cy + dy * r))
    return pts


def heart(draw, cx, top, w, h, fill):
    # Two circles and a triangle: the classic flat heart.
    r = w / 4
    draw.ellipse([cx - w / 2, top, cx - w / 2 + 2 * r, top + 2 * r], fill=fill)
    draw.ellipse([cx + w / 2 - 2 * r, top, cx + w / 2, top + 2 * r], fill=fill)
    draw.polygon([(cx - w / 2 + 6, top + r), (cx + w / 2 - 6, top + r),
                  (cx, top + h)], fill=fill)


def text_center(draw, box, text, fill, start, max_w=None):
    x0, y0, x1, y1 = box
    f = font_for(draw, text, max_w or (x1 - x0 - 16), start)
    draw.text(((x0 + x1) / 2, (y0 + y1) / 2), text, font=f, fill=fill,
              anchor="mm")


def bubble(draw, box, radius, tail, fill, outline=None, width=8):
    draw.rounded_rectangle(box, radius=radius, fill=fill,
                           outline=outline, width=width)
    draw.polygon(tail, fill=fill)
    if outline is not None:
        # The tail's two outer edges, so the outline reads as one shape.
        draw.line([tail[0], tail[2]], fill=outline, width=width)
        draw.line([tail[1], tail[2]], fill=outline, width=width)


def layer():
    return Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))


def save(img, name):
    path = os.path.join(OUT, name + ".png")
    img.save(path)
    print(f"{name}.png")


def draw_subscribe():
    img = layer()
    d = ImageDraw.Draw(img)
    d.rounded_rectangle([36, 196, 476, 316], radius=36, fill=RED)
    text_center(d, (36, 196, 476, 316), "SUBSCRIBE", WHITE, 62, max_w=400)
    # Hand cursor overlapping the button's bottom-right corner.
    cursor = [(340, 282), (340, 362), (360, 342), (374, 374), (390, 366),
              (378, 336), (404, 336)]
    d.polygon(cursor, fill=WHITE, outline=INK)
    save(img, "subscribe")


def draw_yes_burst():
    img = layer()
    d = ImageDraw.Draw(img)
    d.polygon(star_points(256, 256, 225, 178, points=16, rot=-90),
              fill=YELLOW, outline=GOLD_DARK)
    d.line(star_points(256, 256, 225, 178, points=16, rot=-90) +
           [star_points(256, 256, 225, 178, points=16, rot=-90)[0]],
           fill=GOLD_DARK, width=6)
    txt = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    td = ImageDraw.Draw(txt)
    text_center(td, (56, 156, 456, 356), "YES!", INK, 120, max_w=380)
    img = Image.alpha_composite(img, txt.rotate(-8, resample=Image.BICUBIC,
                                                center=(256, 256)))
    save(img, "yes-burst")


def draw_ok_bubble():
    img = layer()
    d = ImageDraw.Draw(img)
    bubble(d, (56, 116, 456, 356), 48, [(140, 348), (205, 348), (148, 432)],
           WHITE, outline=INK)
    text_center(d, (56, 116, 456, 356), "OK", INK, 150, max_w=360)
    save(img, "ok-bubble")


def draw_thumbs_up():
    img = layer()
    d = ImageDraw.Draw(img)
    # Sleeve cuff at the bottom, fist above it, thumb up on the left,
    # leaning out so it reads as a thumb and not a stamp handle.
    d.rounded_rectangle([168, 392, 384, 452], radius=18, fill=BLUE)
    d.line([(268, 300), (312, 128)], fill=INK, width=96)
    d.line([(268, 300), (312, 128)], fill=YELLOW, width=78)
    d.ellipse([268, 84, 356, 172], fill=YELLOW)
    d.rounded_rectangle([168, 258, 384, 408], radius=44, fill=INK)
    d.rounded_rectangle([178, 268, 374, 398], radius=36, fill=YELLOW)
    # Three finger seams on the fist.
    for x in (238, 288, 338):
        d.line([(x, 288), (x, 378)], fill=GOLD_DARK, width=8)
    save(img, "thumbs-up")


def draw_heart():
    img = layer()
    d = ImageDraw.Draw(img)
    heart(d, 256, 110, 340, 300, RED)
    save(img, "heart")


def draw_star():
    img = layer()
    d = ImageDraw.Draw(img)
    pts = star_points(256, 256, 215, 88)
    d.polygon(pts, fill=YELLOW, outline=GOLD_DARK)
    d.line(pts + [pts[0]], fill=GOLD_DARK, width=6)
    save(img, "star")


def draw_checkmark():
    img = layer()
    d = ImageDraw.Draw(img)
    d.ellipse([56, 56, 456, 456], fill=GREEN)
    d.line([(168, 262), (236, 330), (352, 178)], fill=WHITE, width=56,
           joint="curve")
    for x, y in ((168, 262), (236, 330), (352, 178)):
        d.ellipse([x - 28, y - 28, x + 28, y + 28], fill=WHITE)
    save(img, "checkmark")


def draw_sparkles():
    img = layer()
    d = ImageDraw.Draw(img)
    for cx, cy, r in ((196, 216, 140), (352, 306, 96), (336, 142, 58)):
        pts = sparkle_points(cx, cy, r)
        d.polygon(pts, fill=YELLOW, outline=GOLD_DARK)
        d.line(pts + [pts[0]], fill=GOLD_DARK, width=5)
    for cx, cy, r in ((120, 380, 14), (420, 200, 11)):
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=YELLOW)
    save(img, "sparkles")


def draw_arrow(down=True, color=BLUE, name="arrow-down"):
    img = layer()
    d = ImageDraw.Draw(img)
    if down:
        d.rectangle([216, 66, 296, 336], fill=color)
        d.polygon([(256, 452), (116, 296), (396, 296)], fill=color)
    else:
        d.rectangle([216, 176, 296, 446], fill=color)
        d.polygon([(256, 60), (116, 216), (396, 216)], fill=color)
    save(img, name)


def draw_arrow_up_right():
    img = layer()
    d = ImageDraw.Draw(img)
    d.rectangle([216, 176, 296, 446], fill=MAGENTA)
    d.polygon([(256, 60), (116, 216), (396, 216)], fill=MAGENTA)
    img = img.rotate(-45, resample=Image.BICUBIC, center=(256, 256))
    save(img, "arrow-up-right")


def draw_arrow_left():
    img = layer()
    d = ImageDraw.Draw(img)
    # A curve sweeping from the top-right around the bottom to point left.
    d.arc([120, 120, 392, 392], start=330, end=180, fill=PINK, width=34)
    d.polygon([(66, 256), (140, 214), (140, 298)], fill=PINK)
    save(img, "arrow-left")


def draw_no_bubble():
    img = layer()
    d = ImageDraw.Draw(img)
    bubble(d, (56, 116, 456, 356), 48, [(306, 348), (372, 348), (360, 432)],
           RED)
    text_center(d, (56, 116, 456, 356), "No", WHITE, 150, max_w=360)
    save(img, "no-bubble")


def draw_x_mark():
    img = layer()
    d = ImageDraw.Draw(img)
    d.rounded_rectangle([96, 96, 416, 416], radius=48, fill=RED)
    d.line([(158, 158), (354, 354)], fill=WHITE, width=54)
    d.line([(354, 158), (158, 354)], fill=WHITE, width=54)
    for x, y in ((158, 158), (354, 354), (354, 158), (158, 354)):
        d.ellipse([x - 27, y - 27, x + 27, y + 27], fill=WHITE)
    save(img, "x-mark")


def draw_plus():
    img = layer()
    d = ImageDraw.Draw(img)
    d.ellipse([66, 66, 446, 446], fill=RED)
    d.rounded_rectangle([216, 126, 296, 386], radius=20, fill=WHITE)
    d.rounded_rectangle([126, 216, 386, 296], radius=20, fill=WHITE)
    save(img, "plus")


def main():
    os.makedirs(OUT, exist_ok=True)
    draw_subscribe()
    draw_yes_burst()
    draw_ok_bubble()
    draw_thumbs_up()
    draw_heart()
    draw_star()
    draw_checkmark()
    draw_sparkles()
    draw_arrow(down=True, color=BLUE, name="arrow-down")
    draw_arrow_up_right()
    draw_arrow(down=False, color=ORANGE, name="arrow-up")
    draw_arrow_left()
    draw_no_bubble()
    draw_x_mark()
    draw_plus()


if __name__ == "__main__":
    main()
