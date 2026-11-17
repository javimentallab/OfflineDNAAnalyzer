"""Builds the world map kept inside the program for the globe (ui/src/assets/globe).

Sources, both public domain:
- NASA Blue Marble Next Generation, topography and bathymetry, July 2004, 21600x10800
  (https://science.nasa.gov/earth/earth-observatory/blue-marble-next-generation/):
  world.topo.bathy.200407.3x21600x10800.jpg
- Natural Earth 1:50m and 1:110m vectors (https://www.naturalearthdata.com/):
  ne_50m_admin_0_boundary_lines_land, ne_50m_coastline, ne_110m_land,
  ne_110m_admin_0_boundary_lines_land (each .zip unpacked into a folder of its name).

Usage: python -I make_assets.py <folder with the downloads> <ui/src/assets/globe>
Needs Pillow. Lines are kept as flat [lon, lat, lon, lat, ...] lists rounded to 0.01°.
"""

import json
import os
import struct
import sys

from PIL import Image

Image.MAX_IMAGE_PIXELS = None


def read_shp(path):
    """Parts of every polyline or polygon of a shapefile, as lists of (lon, lat)."""
    with open(path, "rb") as f:
        data = f.read()
    out = []
    pos = 100
    while pos + 8 <= len(data):
        _, length = struct.unpack(">ii", data[pos : pos + 8])
        rec = data[pos + 8 : pos + 8 + length * 2]
        pos += 8 + length * 2
        (kind,) = struct.unpack("<i", rec[:4])
        if kind not in (3, 5):
            continue
        n_parts, n_points = struct.unpack("<ii", rec[36:44])
        parts = list(struct.unpack(f"<{n_parts}i", rec[44 : 44 + 4 * n_parts]))
        base = 44 + 4 * n_parts
        pts = [struct.unpack("<dd", rec[base + 16 * i : base + 16 * i + 16]) for i in range(n_points)]
        parts.append(n_points)
        rings = [pts[parts[i] : parts[i + 1]] for i in range(n_parts)]
        out.append((kind, rings))
    return out


def flat(ring, step):
    """A ring as a flat list rounded to `step` degrees, without repeated points."""
    out = []
    last = None
    for lon, lat in ring:
        p = (round(lon / step) * step, round(lat / step) * step)
        if p != last:
            out.extend([round(p[0], 2), round(p[1], 2)])
            last = p
    return out


def lines(src, name, step=0.01):
    recs = read_shp(os.path.join(src, name, name + ".shp"))
    return [f for _, rings in recs for r in rings if len(f := flat(r, step)) >= 4]


def polygons(src, name, step=0.05):
    """Polygons as lists of rings (outer first)."""
    recs = read_shp(os.path.join(src, name, name + ".shp"))
    out = []
    for _, rings in recs:
        rs = [f for r in rings if len(f := flat(r, step)) >= 6]
        if rs:
            out.append(rs)
    return out


def main():
    src, dest = sys.argv[1], sys.argv[2]
    os.makedirs(dest, exist_ok=True)
    img = Image.open(os.path.join(src, "world.topo.bathy.200407.3x21600x10800.jpg"))
    img = img.resize((8192, 4096), Image.LANCZOS)
    img.save(os.path.join(dest, "earth.jpg"), quality=84, optimize=True, progressive=False)
    vec = {
        "borders": lines(src, "ne_50m_admin_0_boundary_lines_land"),
        "coast": lines(src, "ne_50m_coastline"),
    }
    with open(os.path.join(dest, "lines.json"), "w", encoding="utf-8") as f:
        json.dump(vec, f, separators=(",", ":"))
    flatmap = {
        "land": polygons(src, "ne_110m_land"),
        "borders": lines(src, "ne_110m_admin_0_boundary_lines_land", 0.05),
    }
    with open(os.path.join(dest, "flat.json"), "w", encoding="utf-8") as f:
        json.dump(flatmap, f, separators=(",", ":"))
    for n in ("earth.jpg", "lines.json", "flat.json"):
        print(n, os.path.getsize(os.path.join(dest, n)))


if __name__ == "__main__":
    main()
