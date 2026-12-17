"""Russian places of the AADR (ui/src/i18n/places/ru.json), adapted from aadr_places/de/translate_de.py:
same split of the text in parts, Russian words and word order, proper names written in Cyrillic (hand-made
forms in names.tsv/parts.tsv/whole.tsv, the rest transcribed by translit.py according to the language of the place).
Usage: python -I -X utf8 tools/translate/ru/places/translate_ru.py   (writes auto_ru.json and left_ru.local.tsv)"""
import json, os, re, sys

here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, here)
import translit  # noqa: E402
import data_ru as D  # noqa: E402

root = os.path.normpath(os.path.join(here, "..", "..", "..", ".."))


def table(name, cols=2):
    out = {}
    path = os.path.join(here, name)
    if not os.path.exists(path):
        return out
    for line in open(path, encoding="utf-8"):
        line = line.rstrip("\n")
        if not line.strip() or line.startswith("#"):
            continue
        f = [x.strip() for x in (line.split("\t") if "\t" in line else line.split(" | "))]
        if len(f) != cols:
            sys.exit(f"{name}: bad line {line!r}")
        out[f[0]] = f[1]
    return out


NAMES = dict(D.COUNTRIES)
NAMES.update(table("names.tsv"))
PARTS = table("parts.tsv")
WHOLE = table("whole.tsv")
KEEP = {l.strip() for l in open(os.path.join(here, "keep.txt"), encoding="utf-8") if l.strip() and not l.startswith("#")} \
    if os.path.exists(os.path.join(here, "keep.txt")) else set()
SUFFIX = sorted(((k, v) for k, v in D.SUFFIX.items()), key=lambda x: -len(x[0]))
PREFIX = sorted(((k, v) for k, v in D.PREFIX.items()), key=lambda x: -len(x[0]))

LANG = ["gen"]


LANGRX = {lang: re.compile(r"(?<![\w])(?:" + "|".join(re.escape(w.lower()) for w in words) + r")(?![\w])") for lang, words in D.LANGWORDS.items()}


def detect(key):
    low = key.lower().replace("new zealand", "")
    votes = {}
    for lang, rx in LANGRX.items():
        n = len(rx.findall(low))
        if n:
            votes[lang] = n
    if votes:
        return max(votes.items(), key=lambda kv: kv[1])[0]
    for lang, chars in D.LANGCHARS:
        if any(c in low for c in chars):
            return lang
    return "gen"


def trans(n):
    n2 = n.strip()
    if n2 in NAMES:
        return NAMES[n2]
    lang = LANG[0]
    small = D.SMALLWORDS.get(lang, {})
    if lang in ("ru", "uk"):
        n2 = re.sub(r"(?<=[A-Za-z])[’'](?=[A-Za-z])", "ь", n2) if False else n2
    words = re.split(r"(\s+)", n2)
    out = []
    for w in words:
        if not w.strip():
            out.append(w)
            continue
        lw = w.lower()
        if lw in small:
            v = small[lw]
            out.append(v[0].upper() + v[1:] if v and not out and w[0].isupper() else v)
        elif lw in D.WORDS.get(lang, {}) :
            out.append(D.WORDS[lang][lw])
        elif w in NAMES:
            out.append(NAMES[w])
        else:
            out.append(translit.word(w, "ru" if lang in ("kk",) and False else lang))
    return "".join(out)


def known(x):
    return x in NAMES or x in PARTS or kind(x) is not None


def gender(r):
    last = re.split(r"[\s-]+", r.strip())[-1]
    if last.endswith(("а", "я")):
        return "f"
    if last.endswith(("о", "е", "ё", "э")):
        return "n"
    return "m"


ADJ_END = re.compile(r"^(.*?)(ский|ской|ская|ское|ские|цкий|цкой|цкая|цкое|ный|ной|ная|ное|ий|ый|ой)$")
ADJ_OK = re.compile(r"(ск(ий|ой|ая|ое)|цк(ий|ой|ая|ое)|н(ый|ой|ая|ое))$")


def adjectivise(r, g):
    """r in masculine/feminine/neuter adjective form -> form in gender g, or None if r is not an adjective."""
    if " " in r or not ADJ_OK.search(r):
        return None
    m = ADJ_END.match(r)
    if not m:
        return None
    stem, end = m.group(1), m.group(2)
    base = end
    if end in ("ская", "ское", "ские"):
        base = "ский"
    elif end in ("цкая", "цкое"):
        base = "цкий"
    elif end in ("ная", "ное"):
        base = "ный"
    if g == "m":
        return stem + base
    last = base[:-2]
    return stem + last + ("ая" if g == "f" else "ое")


def kindword(en, n, w):
    """w = (word, gender or '') ; pick county/province/region word by name."""
    return w


def kind(s):
    m = re.match(r"^(.*?)(\s+(?:\d+[a-z]?|[IVX]+|[A-Z]))?$", s)
    for core, num in ((s, ""), (m.group(1), m.group(2) or "")) if m and m.group(2) else ((s, ""),):
        for en, tr in SUFFIX:
            for sep in (" ", "-"):
                if core.endswith(sep + en) and len(core) > len(en) + 1 and (sep == " " or en[0].isupper() or en in D.HYPHEN_LOWER):
                    n = core[: -len(en) - 1].strip()
                    if n.endswith("'s") or n.endswith("’s"):
                        n = n[:-2]
                    return render(en, tr, n) + num
        for en, tr in PREFIX:
            if core.startswith(en + " ") and len(core) > len(en) + 1:
                return render(en, tr, core[len(en) + 1:]) + num
    return None


def inner(n):
    return part(n) if n not in NAMES and kind(n) is not None else trans(n)


def render(en, tr, n):
    """tr: 'слово|g' (word and gender for the adjective form), or a template with {n}."""
    if en in ("County", "county"):
        word = D.COUNTY.get(n, D.COUNTY_DEFAULT.get(LANG[0], "округ"))
        tr = word
    elif en in ("Province", "province"):
        word = D.PROVINCE.get(n, D.PROVINCE_DEFAULT.get(LANG[0], "провинция"))
        tr = word
    elif en in ("Region", "region"):
        word = D.REGION.get(n, D.REGION_DEFAULT.get(LANG[0], "регион"))
        tr = word
    r = inner(n)
    if tr == "@muni":
        a = adjectivise(r, "m") if LANG[0] in ("ru", "uk", "kk") else None
        if a:
            return f"{a} муниципальный район"
        return ("муниципальное образование " if LANG[0] in ("ru", "uk") else "община ") + r
    if "{n}" not in tr and "|" not in tr and ":" not in tr:
        tr = tr + "|" + D.GENDER_OF.get(tr, "m")
    if "{n}" in tr:
        return tr.replace("{n}", r)
    word, _, g = tr.partition("|")
    if "|" not in tr and ":" in word:
        word, g = word.split(":")
    if g:
        a = adjectivise(r, g)
        if a:
            return f"{a} {word}"
    return f"{word} {r}"


def dirword(d, g):
    forms = D.DIRS[d]
    return forms[{"m": 0, "f": 1, "n": 2}[g]]


DIR = "|".join(sorted(D.DIRS, key=len, reverse=True))


def genitive(r):
    if " " in r or "-" in r:
        w = re.split(r"([\s-])", r)
        return "".join(w[:-1]) + genitive(w[-1])
    if r.endswith("ия"):
        return r[:-2] + "ии"
    if r.endswith("а"):
        return r[:-1] + ("и" if r[-2] in "гкхжчшщ" else "ы")
    if r.endswith("я"):
        return r[:-1] + "и"
    if r.endswith("ь"):
        return r[:-1] + "я"
    if r.endswith("й"):
        return r[:-1] + "я"
    if r.endswith(("о", "е", "и", "ы", "у", "э", "ю")):
        return r
    return r + "а"


def part(s):
    if s in PARTS:
        return PARTS[s]
    if s in NAMES:
        return NAMES[s]
    k = kind(s)
    if k is not None:
        return k
    m = re.match(rf"^(?:({DIR})\s+part\s+of|({DIR})\s+of)\s+(.+)$", s, re.I)
    if m and known(m.group(3)):
        return f"{D.ADV[(m.group(1) or m.group(2)).lower()]} {genitive(part(m.group(3)))}"
    m = re.match(rf"^({DIR})\s+(.+)$", s, re.I)
    if m and known(m.group(2)):
        r = part(m.group(2))
        return dirword(m.group(1).lower(), gender(r)) + " " + r
    m = re.match(rf"^(\d+(?:[.,]\d+)?)\s*km\s+({DIR})\s+(?:of\s+)?(.+)$", s, re.I)
    if m:
        return f"{m.group(1)} км {D.ADV[m.group(2).lower()]} {genitive(inner(m.group(3)))}"
    m = re.match(r"^near\s+(?:the\s+)?(.+)$", s, re.I)
    if m:
        return f"вблизи {genitive(inner(m.group(1)))}"
    m = re.match(rf"^({DIR})\s+(.+)$", s, re.I)
    if m:
        r = trans(m.group(2))
        return dirword(m.group(1).lower(), gender(r)) + " " + r
    if ENGLISH.search(s) and s not in KEEP:
        FLAGGED.append(s)
    return trans(s)


def translate(text):
    if text in WHOLE:
        return WHOLE[text]
    LANG[0] = detect(text)
    pieces = re.split(r"([(),/])", text)
    out = []
    for p in pieces:
        if p in "(),/" or not p.strip():
            out.append(p)
            continue
        lead = p[: len(p) - len(p.lstrip())]
        trail = p[len(p.rstrip()):]
        out.append(lead + part(p.strip()) + trail)
    t = "".join(out)
    if t != text and t[:1].islower():
        t = t[0].upper() + t[1:]
    return t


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
                left.setdefault(p, []).append(loc)
    json.dump(out, open(os.path.join(here, "auto_ru.json"), "w", encoding="utf-8", newline="\n"), ensure_ascii=False, indent=0)
    with open(os.path.join(here, "left_ru.local.tsv"), "w", encoding="utf-8", newline="\n") as f:
        for p, locs in sorted(left.items(), key=lambda x: (-len(x[1]), x[0])):
            f.write(f"{len(locs)}\t{p}\t{locs[0]}\n")
    with open(os.path.join(here, "shape_ru.local.txt"), "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(shape))
    print(len(out), "left parts:", len(left), "shape:", len(shape))
