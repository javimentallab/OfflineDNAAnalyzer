"""Countries of Natural Earth (public domain) reduced for the offline globe: geometry only,
coordinates rounded to 0.01 degrees.
Usage: python -I tools/history/world_map.py <ne_50m_admin_0_countries.geojson> <out.json>"""
import json
import sys

src, out = sys.argv[1:]
d = json.load(open(src, encoding="utf8"))


def r(c):
    if isinstance(c[0], (int, float)):
        return [round(c[0], 2), round(c[1], 2)]
    return [r(x) for x in c]


def dedup(ring):
    o = []
    for p in ring:
        if not o or o[-1] != p:
            o.append(p)
    return o


feats = []
for f in d["features"]:
    g = f["geometry"]
    if g["type"] == "Polygon":
        coords = [dedup(x) for x in r(g["coordinates"])]
    else:
        coords = [[dedup(x) for x in p] for p in r(g["coordinates"])]
    feats.append({"type": "Feature", "properties": {}, "geometry": {"type": g["type"], "coordinates": coords}})
json.dump({"type": "FeatureCollection", "features": feats}, open(out, "w", encoding="utf8"), separators=(",", ":"))
