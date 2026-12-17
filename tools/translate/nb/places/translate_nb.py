"""AADR places -> norsk bokmål. Adapted from tools/translate/aadr_places/translate.py.
Keys come from ui/src/i18n/places/es.json (same keys). Usage: python -I -X utf8 translate_nb.py
"""
import json
import os
import re

here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, "..", "..", "..", ".."))

SUFFIX, PREFIX, NAMES, PARTS = [], [], {}, {}
sec = None
for line in open(os.path.join(here, "res_nb.txt"), encoding="utf-8").read().split("\n"):
    if not line.strip():
        continue
    if line.startswith("#"):
        sec = line[1:]
        continue
    f = line.split("||")
    if sec == "K":
        (SUFFIX if f[0] == "suffix" else PREFIX).append((f[1], f[2]))
    elif sec == "N":
        f = line.split("||")
        NAMES[f[0]] = f[1]
    elif sec == "P":
        PARTS[f[0]] = f[1]
COUNTRIES = {}
for line in open(os.path.join(here, "countries.tsv"), encoding="utf-8"):
    if line.startswith("#") or "\t" not in line:
        continue
    a, b = line.rstrip("\n").split("\t")
    COUNTRIES[a] = b
SUFFIX.sort(key=lambda x: -len(x[0]))
PREFIX.sort(key=lambda x: -len(x[0]))

WHOLE = {
    "Alai / Nura I, II, Tuyuk II Mounds (Osh Province, Alai Valley)": "Alai / Nura I og II og Tuyuk II-haugene (Osh-provinsen, Alai-dalen)",
}

DIRS = {"north": "nord", "south": "sør", "east": "øst", "west": "vest", "northeast": "nordøst", "northwest": "nordvest",
        "southeast": "sørøst", "southwest": "sørvest", "north-east": "nordøst", "north-west": "nordvest", "south-east": "sørøst",
        "south-west": "sørvest", "central": "sentral", "northern": "nord", "southern": "sør", "eastern": "øst", "western": "vest",
        "northeastern": "nordøst", "northwestern": "nordvest", "southeastern": "sørøst", "southwestern": "sørvest"}
DIR = "|".join(sorted(DIRS, key=len, reverse=True))
FLAGGED = []
ENGLISH = re.compile(r"\b(of|and|the|near|km|north|south|east|west|northern|southern|eastern|western|central|northeast|northwest|southeast|southwest|"
                     r"site|bank|basin|cemetery|village|cave|district|region|county|province|municipality|town|city|island|islands|river|lake|"
                     r"valley|bay|hills?|mountains?|coast|shore|area|part|field|farm|settlement|burial|grave|tomb|church|modern|upper|"
                     r"lower|greater|lesser|new|great|middle|steppe|forest|sea|mouth|from|between|close|border|interior|road|street|park|"
                     r"rock|shelter|necropolis|barrow|mound|quarry|hillfort|republic|krai|oblast|raion|department|arrondissement|"
                     r"prefecture|governorate|community|state|autonomous|parish|commune|reserve|desert|plain|peninsula|cape|"
                     r"mount|point|well|shaft|garden|station|house|hall|castle|abbey|kurgan|ancestors|born|migrants)\b", re.I)


def name(n):
    n2 = n.strip()
    for t in (NAMES, COUNTRIES):
        if n2 in t:
            return t[n2]
    return n2


def known(x):
    return x in NAMES or x in COUNTRIES or kind(x) is not None


def fill(template, n):
    n0 = n
    n = part(n) if n not in NAMES and n not in COUNTRIES and kind(n) is not None else name(n)
    if n == n0 and ENGLISH.search(n):
        FLAGGED.append(n0)
    return template.replace("{n}", n)


def kind(s):
    m = re.match(r"^(.*?)(\s+(?:\d+[a-z]?|[IVX]+|[A-Z]))?$", s)
    for core, num in ((s, ""), (m.group(1), m.group(2) or "")) if m and m.group(2) else ((s, ""),):
        for en, tr in SUFFIX:
            for sep in (" ", "-"):
                if core.endswith(sep + en) and len(core) > len(en) + 1 and (sep == " " or en[0].isupper() or en in {"cave", "hillfort", "cemetery"}):
                    n = core[: -len(en) - 1].strip()
                    if n.endswith("'s") or n.endswith("’s"):
                        n = n[:-2]
                    return fill(tr, n) + num
        for en, tr in PREFIX:
            if core.startswith(en + " ") and len(core) > len(en) + 1:
                return fill(tr, core[len(en) + 1:]) + num
    return None


def part(s):
    if s in PARTS:
        return PARTS[s]
    if s in NAMES or s in COUNTRIES:
        return name(s)
    k = kind(s)
    if k is not None:
        return k
    m = re.match(rf"^(?:({DIR})\s+(?:part\s+)?of|({DIR}))\s+(.+)$", s, re.I)
    if m:
        rest = m.group(3)
        if known(rest):
            d_ = DIRS[(m.group(1) or m.group(2)).lower()]
            if m.group(1):
                return f"{d_} for {part(rest)}"
            return f"{d_.capitalize()}-{part(rest)}"
    m = re.match(rf"^(\d+(?:[.,]\d+)?)\s*km\s+({DIR})\s+(?:of\s+)?(.+)$", s, re.I)
    if m:
        return f"{m.group(1)} km {DIRS[m.group(2).lower()]} for {part(m.group(3))}"
    m = re.match(r"^near\s+(?:the\s+)?(.+)$", s, re.I)
    if m:
        return f"nær {part(m.group(1))}"
    if ENGLISH.search(s):
        FLAGGED.append(s)
    return s


def translate(text):
    if text in WHOLE:
        return WHOLE[text]
    out = []
    for p in re.split(r"([(),/])", text):
        if p in "(),/" or not p.strip():
            out.append(p)
            continue
        lead = p[: len(p) - len(p.lstrip())]
        trail = p[len(p.rstrip()):]
        out.append(lead + part(p.strip()) + trail)
    t = "".join(out)
    if t != text and t[:1].islower() and text[:1].isupper():
        t = t[0].upper() + t[1:]
    return t


def split(t):
    m = re.match(r"^(.+?)\s*\(([^()]*)\)\s*$", t.strip().strip('"').strip())
    return len(m.group(2).split(",")) if m else None


keys = list(json.load(open(os.path.join(root, "ui/src/i18n/places/es.json"), encoding="utf-8")))
out = {}
shape = []
left = {}
for k in keys:
    FLAGGED.clear()
    t = translate(k)
    if split(t) != split(k):
        shape.append(f"{k} -> {t}")
        t = k if False else t
    out[k] = t
    for p in FLAGGED:
        left.setdefault(p, []).append(k)
dest = os.path.join(root, "ui/src/i18n/places/nb.json")
with open(dest, "w", encoding="utf-8", newline="\n") as f:
    json.dump(out, f, ensure_ascii=False, indent=0)
    f.write("\n")
with open(os.path.join(here, "left_nb.tsv"), "w", encoding="utf-8", newline="\n") as f:
    for p, ks in sorted(left.items(), key=lambda x: (-len(x[1]), x[0])):
        f.write(f"{len(ks)}\t{p}\t{ks[0]}\n")
print(len(out), "keys; changed", sum(1 for k, v in out.items() if k != v), "; English left parts", len(left), "; shape differs", len(shape))
for s in shape[:8]:
    print(s)
