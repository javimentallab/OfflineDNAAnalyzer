"""Draw the application icon (double helix on a rounded square) at 1024 px.

Usage: python -I tools/make_icon.py src-tauri/icons/source.png
Then: npx tauri icon src-tauri/icons/source.png
"""
import math
import sys

from PIL import Image, ImageDraw

S = 1024
SS = 4  # supersampling
W = S * SS

img = Image.new("RGBA", (W, W), (0, 0, 0, 0))
d = ImageDraw.Draw(img)
d.rounded_rectangle([0, 0, W - 1, W - 1], radius=int(W * 0.22), fill=(15, 50, 58, 255))

top, bottom = int(W * 0.14), int(W * 0.86)
cx, amp = W / 2, W * 0.2
turns = 1.5
steps = 600
a_pts, b_pts = [], []
for i in range(steps + 1):
    t = i / steps
    y = top + t * (bottom - top)
    ph = t * turns * 2 * math.pi
    a_pts.append((cx + amp * math.sin(ph), y, math.cos(ph)))
    b_pts.append((cx - amp * math.sin(ph), y, -math.cos(ph)))

# Rungs first, so the strands draw over them.
for k in range(1, 14):
    t = k / 14
    i = int(t * steps)
    (xa, ya, _), (xb, yb, _) = a_pts[i], b_pts[i]
    d.line([(xa, ya), (xb, yb)], fill=(120, 200, 190, 255), width=int(W * 0.018))


def strand(pts, colour, back):
    w = int(W * 0.05)
    for (x1, y1, z1), (x2, y2, _) in zip(pts, pts[1:]):
        if (z1 < 0) == back:
            d.line([(x1, y1), (x2, y2)], fill=colour, width=w)
            d.ellipse([x2 - w / 2, y2 - w / 2, x2 + w / 2, y2 + w / 2], fill=colour)


strand(a_pts, (60, 140, 135, 255), True)
strand(b_pts, (60, 140, 135, 255), True)
strand(a_pts, (94, 234, 212, 255), False)
strand(b_pts, (253, 230, 138, 255), False)

img.resize((S, S), Image.LANCZOS).save(sys.argv[1])
