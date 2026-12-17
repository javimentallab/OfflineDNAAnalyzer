"""Chinese places of the AADR (ui/src/i18n/places/zh.json), adapted from aadr_places/de/translate_de.py.
Usage: python -I -X utf8 tools/translate/zh-CN/translate_places.py"""
import json, os, re, sys

here = os.path.join(os.path.dirname(os.path.abspath(__file__)), "places")
root = os.path.normpath(os.path.join(here, "..", "..", "..", ".."))


def table(name, cols=2):
    out = {}
    for line in open(os.path.join(here, name), encoding="utf-8"):
        line = line.rstrip("\n")
        if not line.strip() or line.startswith("#"):
            continue
        f = line.split("\t")
        if len(f) != cols:
            sys.exit(f"{name}: bad line {line!r}")
        out[tuple(f[:-1]) if cols > 2 else f[0]] = f[-1]
    return out


PARTS = table("parts.tsv")
NAMES = table("names.tsv")
EXTRA = os.path.join(here, "names_extra.tsv")
if os.path.exists(EXTRA):
    NAMES.update(table("names_extra.tsv"))
COUNTRIES = table("countries.tsv")
WHOLE = table("whole.tsv")
KINDS = table("kinds.tsv", 3)
KEEP = {l.strip() for l in open(os.path.join(here, "keep.txt"), encoding="utf-8") if l.strip() and not l.startswith("#")}
KOMITAT = table("komitat.txt")
SUFFIX = sorted(((k[1], v) for k, v in KINDS.items() if k[0] == "suffix"), key=lambda x: -len(x[0]))
PREFIX = sorted(((k[1], v) for k, v in KINDS.items() if k[0] == "prefix"), key=lambda x: -len(x[0]))
# Region / District by country (the last part of the text)
CTX = {}
CTX["Mongolia"] = {"District": "{n}苏木"}
country = [""]
CAPITAL_REGION = {"Zealand", "Jutland Region", "Funen", "Langeland", "Falster", "Møn", "Mön", "Grand Est", "Occitanie", "Hauts-de-France",
                  "Nouvelle-Aquitaine", "Provence-Alpes-Côte d'Azur", "Provence-Alpes-Cote d'Azur", "Wallonia", "Bretagne",
                  "Bourgogne-Franche-Comté", "Pays de la Loire", "Normandie", "Auvergne-Rhône-Alpes", "Île-de-France", "New Aquitaine",
                  "Centro", "Antofagasta", "Ayacucho", "Arequipa", "Ica", "Ancash", "Apurímac", "Huánuco", "Capital"}
STATE_REGION = {"Central Bohemian", "Ústecký", "South Moravian", "Hradec Králové", "Pardubice", "Olomouc", "Plzeň", "Prague", "Nitra", "Bratislava",
                "Žilina", "Košice", "Trenčín", "Prešov", "Karaganda", "Almaty", "Aqtöbe", "Pavlodar", "East Kazakhstan", "West Kazakhstan",
                "South Kazakhstan", "Turkistan", "Kostanay", "Jetisu", "Abay", "Akmola", "Mangystau", "Atyrau", "Jambyl", "Surxondaryo",
                "Bukhara", "Ferghana", "Issyk-Kul", "Naryn", "Chüy", "Sughd", "Khatlon", "Krasnodar", "Rostov", "Samara", "Ivanovo",
                "Kharkiv", "Belogorsk", "Buchach", "Manyara", "Mary"}
ISLAND_REGION = {"Gran Canaria", "Tenerife", "La Gomera", "La Palma", "Lanzarote", "El Hierra"}


def name(n):
    n2 = n.strip()
    for t in (NAMES, COUNTRIES):
        if n2 in t:
            return t[n2]
    return n2


DIRS = {"north": "北部", "south": "南部", "east": "东部", "west": "西部", "northeast": "东北部", "northwest": "西北部",
        "southeast": "东南部", "southwest": "西南部", "north-east": "东北部", "north-west": "西北部", "south-east": "东南部",
        "south-west": "西南部", "central": "中部", "northern": "北部", "southern": "南部", "eastern": "东部", "western": "西部",
        "northeastern": "东北部", "northwestern": "西北部", "southeastern": "东南部", "southwestern": "西南部", "middle": "中部"}
OF = {k: v.replace("部", "") for k, v in DIRS.items()}
DIR = "|".join(sorted(DIRS, key=len, reverse=True))


def known(x):
    return x in NAMES or x in COUNTRIES or x in PARTS or kind(x) is not None


def fill(template, n):
    n0 = n
    n = part(n) if n not in NAMES and n not in COUNTRIES and kind(n) is not None else name(n)
    if n == n0 and ENGLISH.search(n):
        FLAGGED.append(n0)
    return template.replace("{n}", n)


HYPHEN_LOWER = {"cave", "hillfort", "cemetery"}


def kind(s):
    m = re.match(r"^(.*?)(\s+(?:\d+[a-z]?|[IVX]+|[A-Z]))?$", s)
    for core, num in ((s, ""), (m.group(1), m.group(2) or "")) if m and m.group(2) else ((s, ""),):
        for en, tr in SUFFIX:
            for sep in (" ", "-"):
                if core.endswith(sep + en) and len(core) > len(en) + 1 and (sep == " " or en[0].isupper() or en in HYPHEN_LOWER):
                    n = core[: -len(en) - 1].strip()
                    if n.endswith("'s") or n.endswith("’s"):
                        n = n[:-2]
                    if en == "County" and n in KOMITAT:
                        tr = "{n}" + KOMITAT[n]
                    if en in ("Region", "region"):
                        if n in CAPITAL_REGION:
                            tr = "{n}大区"
                        elif n in STATE_REGION:
                            tr = "{n}州"
                        elif n in ISLAND_REGION:
                            tr = "{n}"
                    tr = CTX.get(country[0], {}).get(en[0].upper() + en[1:], tr)
                    return fill(tr, n) + num
        for en, tr in PREFIX:
            if core.startswith(en + " ") and len(core) > len(en) + 1:
                return fill(tr, core[len(en) + 1 :]) + num
    return None


def part(s):
    if s in PARTS:
        return PARTS[s]
    if s in NAMES or s in COUNTRIES:
        return name(s)
    k = kind(s)
    if k is not None:
        return k
    m = re.match(rf"^(?:({DIR})\s+part\s+of|({DIR})\s+of)\s+(.+)$", s, re.I)
    if m and known(m.group(3)):
        return f"{part(m.group(3))}以{OF[(m.group(1) or m.group(2)).lower()]}"
    m = re.match(rf"^({DIR})\s+(.+)$", s, re.I)
    if m and known(m.group(2)):
        return f"{part(m.group(2))}{DIRS[m.group(1).lower()]}"
    m = re.match(rf"^(\d+(?:[.,]\d+)?)\s*km\s+({DIR})\s+(?:of\s+)?(.+)$", s, re.I)
    if m:
        return f"{part(m.group(3))}{OF[m.group(2).lower()]}{m.group(1)}公里"
    m = re.match(r"^near\s+(?:the\s+)?(.+)$", s, re.I)
    if m:
        return f"{part(m.group(1))}附近"
    if ENGLISH.search(s):
        FLAGGED.append(s)
    return s


def translate(text):
    if text in WHOLE:
        return WHOLE[text]
    pieces = re.split(r"([(),/])", text)
    last = [p.strip() for p in pieces if p.strip() and p not in "(),/"]
    country[0] = last[-1] if last else ""
    out = []
    for p in pieces:
        if p in "(),/" or not p.strip():
            out.append(p)
            continue
        lead = p[: len(p) - len(p.lstrip())]
        trail = p[len(p.rstrip()) :]
        out.append(lead + part(p.strip()) + trail)
    return "".join(out)


FLAGGED = []
ENGLISH = re.compile(r"\b(of|and|the|near|km|north|south|east|west|northern|southern|eastern|western|central|northeast|northwest|southeast|southwest|"
                     r"site|bank|basin|cemetery|village|cave|district|region|county|province|municipality|town|city|island|islands|river|lake|"
                     r"valley|bay|hills?|mountains?|coast|shore|area|part|field|farm|settlement|burial|grave|tomb|church|modern|left|right|upper|"
                     r"lower|greater|lesser|new|great|middle|steppe|forest|sea|mouth|from|between|close|border|interior|road|street|park|"
                     r"rock|shelter|necropolis|barrow|mound|quarry|hillfort|republic|krai|oblast|raion|department|arrondissement|"
                     r"prefecture|governorate|community|state|autonomous|parish|commune|reserve|desert|plain|peninsula|cape|"
                     r"mount|point|well|shaft|garden|station|house|hall|castle|abbey|kurgan|ancestors|born|migrants|in|on|at|or|for|to)\b", re.I)


def split(t):
    m = re.match(r"^(.+?)\s*\(([^()]*)\)\s*$", t.strip().strip('"').strip())
    return len(m.group(2).split(",")) if m else None


if __name__ == "__main__":
    keys = list(json.load(open(os.path.join(root, "ui", "src", "i18n", "places", "es.json"), encoding="utf-8")).keys())
    out, left, shape = {}, {}, []
    for loc in keys:
        FLAGGED.clear()
        t = translate(loc)
        if split(t) != split(loc):
            shape.append(f"{loc} -> {t}")
        out[loc] = t
        if loc not in WHOLE:
            for p in FLAGGED:
                if p not in KEEP:
                    left.setdefault(p, []).append(loc)
    with open(os.path.join(here, "auto_zh.json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump(out, f, ensure_ascii=False, indent=0)
    with open(os.path.join(here, "left.local.tsv"), "w", encoding="utf-8", newline="\n") as f:
        for p, locs in sorted(left.items(), key=lambda x: (-len(x[1]), x[0])):
            f.write(f"{len(locs)}\t{p}\t{locs[0]}\n")
    open(os.path.join(here, "shape.local.txt"), "w", encoding="utf-8", newline="\n").write("\n".join(shape))
    print(len(out), "left parts:", len(left), "shape:", len(shape))
