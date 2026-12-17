"""Translate the places of the AADR (the `locality` of each person) into Italian, for the
interface (ui/src/i18n/places/it.json, keyed by the exact English text of the AADR).

Adapted from tools/translate/aadr_places/translate.py (Spanish) for Italian: the same method, with the
tables of this folder (parts.tsv, names.tsv, countries.tsv, kinds.tsv, whole.tsv, keep.txt) and the
Italian prepositions with article («del fiume Don», «della Cina», «dell'isola di Man»).
The texts to translate are the keys of ui/src/i18n/places/es.json (the places of the AADR).

Usage: python -I -X utf8 tools/translate/it/aadr_places/translate_it.py

The AADR writes «site (region, district, …)». Each part between brackets and commas is
translated on its own and the punctuation stays where it is, so the interface splits the
translation as it splits the English. A part is, by order:
  1. a line of parts.tsv (English part, translation), written by hand;
  2. a name of names.tsv or countries.tsv (exonyms: England → Inghilterra);
  3. a kind of place from kinds.tsv (Hajdú-Bihar County → contea di Hajdú-Bihar);
  4. a cardinal point before a country or a known name (Northern China → nord della Cina), or a
     distance from a place (4 km southeast of X → a 4 km a sud-est di X);
  5. otherwise, the part as it comes (proper names: Berettyóújfalu).
"""
import json
import os
import re
import sys

here = os.path.dirname(os.path.abspath(__file__))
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
        f = line.split("\t")
        if len(f) != cols:
            sys.exit(f"{name}: bad line {line!r}")
        out[tuple(f[:-1]) if cols > 2 else f[0]] = f[-1]
    return out


PARTS = table("parts.tsv")
NAMES = table("names.tsv")
COUNTRIES = table("countries.tsv")
WHOLE = table("whole.tsv")
KINDS = table("kinds.tsv", 3)
KEEP = {l.strip() for l in open(os.path.join(here, "keep.txt"), encoding="utf-8") if l.strip() and not l.startswith("#")}
SUFFIX = sorted(((k[1], v) for k, v in KINDS.items() if k[0] == "suffix"), key=lambda x: -len(x[0]))
PREFIX = sorted(((k[1], v) for k, v in KINDS.items() if k[0] == "prefix"), key=lambda x: -len(x[0]))

FEM_SG = {"regione", "provincia", "città", "isola", "costa", "valle", "baia", "penisola", "pianura", "grotta", "caverna",
          "necropoli", "cava", "tomba", "fattoria", "chiesa", "abbazia", "steppa", "contea", "prefettura", "reggenza",
          "parrocchia", "collina", "cista", "riva", "foce", "striscia", "zona", "repubblica", "Repubblica", "Regione",
          "oasi", "cattedrale", "sottoprefettura", "sottoregione", "riserva", "diga", "fossa", "sepoltura", "tavola",
          "unità", "foresta", "baraccopoli", "casa", "barca", "trincea", "duna", "pista", "strada", "piazza", "torre"}
FEM_PL = {"isole", "colline", "grotte", "rapide", "dune", "tombe", "sepolture", "trincee"}
MASC_SG = {"distretto", "comune", "stato", "villaggio", "sito", "cimitero", "insediamento", "riparo", "fiume", "lago", "monte",
           "deserto", "bacino", "castello", "monastero", "forte", "kurgan", "tumulo", "cumulo", "capo", "golfo", "stretto",
           "palazzo", "campo", "oblast'", "territorio", "rajon", "dipartimento", "governatorato", "arrondissement", "ulus",
           "circondario", "parco", "altopiano", "canale", "mare", "mar", "delta", "pozzo", "cantone", "tahsil", "canyon",
           "complesso", "sentiero", "giardino", "cerchio", "stadio", "ritrovamento", "sottodistretto", "popolo", "castelliere",
           "passo", "ghiacciaio", "porto", "ponte", "confine", "bosco"}
MASC_PL = {"monti", "tumuli", "altopiani", "cairn", "popoli", "colli"}
MASC_A = {"Kenya", "Botswana", "Ghana", "Nepal", "Camerun", "Uganda", "Rwanda", "Burundi", "Malawi", "Mali", "Niger", "Ciad",
          "Mozambico", "Galles", "Perù", "Messico", "Brasile", "Venezuela masc"}
NO_ART = {"Cuba", "Taiwan", "Cipro", "Israele", "Malta", "Singapore", "Haiti", "Panama", "Andorra", "Monaco", "Hong Kong",
          "Macao", "Porto Rico", "Gibilterra", "San Marino", "Gibuti", "Guam", "Aruba", "Curaçao", "Bahrein", "Giamaica no"}
PLURAL_ART = {"Stati Uniti": "degli ", "Paesi Bassi": "dei ", "Emirati Arabi Uniti": "degli ", "Filippine": "delle ", "Seychelles": "delle ",
              "Maldive": "delle ", "Bahamas": "delle ", "Comore": "delle ", "Isole Canarie": "delle ", "Isole Baleari": "delle ",
              "Ebridi": "delle ", "Orcadi": "delle ", "Fiandre": "delle ", "Isole Caroline": "delle ", "Isole Ionie": "delle "}
FEM_COUNTRY_EXTRA = {"Inghilterra", "Scozia"}


def vowel(w):
    return w[:1].lower() in "aeiouàèéìòù" or w[:1] in "ÀÈÉÌÒÙ"


def spstart(w):
    wl = w.lower()
    return wl[:1] == "z" or wl[:1] == "x" or wl[:2] in {"gn", "ps", "pn"} or (wl[:1] == "s" and wl[1:2] not in "aeiouàèéìòù" and len(wl) > 1)


def cart(base, x):
    """The article of a country (or of a region that starts with one) by its name: «del Kenya», «della Norvegia»."""
    if base in NO_ART:
        return "di " + x
    if base in MASC_A:
        return ("dell'" if vowel(x) else "dello " if spstart(x) else "del ") + x
    if base.endswith("a"):
        return ("dell'" if vowel(x) else "della ") + x
    if base[-1] in "oeiuè":
        return ("dell'" if vowel(x) else "dello " if spstart(x) else "del ") + x
    return ("dell'" if vowel(x) else "del ") + x


def of(x):
    """«di» before a translated place, with the article of its kind: «del fiume Don», «della regione di X», «di X»."""
    w = x.split(" ", 1)[0]
    if x in PLURAL_ART:
        return PLURAL_ART[x] + x
    if w in FEM_PL:
        return "delle " + x
    if w in MASC_PL:
        return ("degli " if vowel(x) or spstart(x) else "dei ") + x
    if w in FEM_SG or (w[:1].isupper() and w.lower() in FEM_SG and w.lower() in {"repubblica", "regione"}):
        return ("dell'" if vowel(x) else "della ") + x
    if w in MASC_SG:
        if vowel(x):
            return "dell'" + x
        return ("dello " if spstart(x) else "del ") + x
    # a country or a known name
    if w in {"Grande", "Piccola", "Alta", "Bassa", "Nuova", "Media", "Gran"} and " " in x:
        return ("dell'" if vowel(x) else "della ") + x
    if w in {"Alto", "Basso", "Medio", "Nuovo", "Vecchio"} and " " in x:
        return ("dell'" if vowel(x) else "del ") + x
    if x in COUNTRY_VALUES or x in NAME_VALUES_ART:
        return cart(x, x)
    if w in COUNTRY_VALUES and " " in x and w not in NO_ART:
        return cart(w, x)
    return "di " + x


def name(n):
    """A proper name in the language when it has an established one."""
    n2 = n.strip()
    for t in (NAMES, COUNTRIES):
        if n2 in t:
            return t[n2]
    return n2


COUNTRY_VALUES = set(COUNTRIES.values())
# Only countries and a few big regions take an article after a cardinal point («nord della Norvegia»).
NAME_VALUES_ART = {v for k, v in NAMES.items() if k in {
    "England", "Scotland", "Wales", "Sicily", "Sardinia", "Corsica", "Tuscany", "Lombardy", "Catalonia", "Andalusia", "Aragon",
    "Bavaria", "Saxony", "Brittany", "Normandy", "Provence", "Crete", "Siberia", "Tibet", "Borneo", "Sumatra", "Sulawesi", "Luzon",
    "Jutland", "Lapland", "Galilee", "Attica", "Thrace", "Nubia", "Transylvania", "Banat", "Occitanie", "Nouvelle-Aquitaine",
    "Bretagne", "Normandie", "Alsace", "Burgundy", "Piedmont", "Apulia", "Puglia", "Tyrol", "Styria", "Carinthia", "Thuringia",
    "Brandenburg", "Hesse", "Zealand", "Funen", "Skåne", "Scania", "Bohemia", "Silesia", "Pomeranian", "Masovian", "Dalmatia",
    "Slavonia", "Vojvodina", "Wallachia", "Thessaly", "Epirus", "Peloponnese", "Navarre", "Flanders", "Wallonia", "Cornwall",
    "Orkney", "Hebrides", "Inner Mongolia", "Kalmykia", "Bashkortostan", "Tatarstan", "Khakassia", "Sakha", "Adygea", "Dagestan",
    "Ingushetia", "Chechnya", "Buryatia", "Tuva", "Karelia", "Caucasus", "Pannonia", "Nubia", "Kabylie", "Newfoundland",
    "Baja California", "British Columbia", "Hawaii", "Louisiana", "Pennsylvania", "Queensland", "Xinjiang", "Bahia", "Minas Gerais"}}

DIRS = {"north": "nord", "south": "sud", "east": "est", "west": "ovest", "northeast": "nord-est", "northwest": "nord-ovest",
        "southeast": "sud-est", "southwest": "sud-ovest", "north-east": "nord-est", "north-west": "nord-ovest", "south-east": "sud-est",
        "south-west": "sud-ovest", "central": "centro", "northern": "nord", "southern": "sud", "eastern": "est", "western": "ovest",
        "northeastern": "nord-est", "northwestern": "nord-ovest", "southeastern": "sud-est", "southwestern": "sud-ovest"}
DIR = "|".join(sorted(DIRS, key=len, reverse=True))


def known(x):
    """Whether a part is a known name or a kind of place (so a cardinal point before it is a
    direction and not part of a proper name such as «North Uist»)."""
    return x in NAMES or x in COUNTRIES or kind(x) is not None


def fill(template, n):
    """A kind of place with its name; «di» takes the article of a place said with its kind
    («valle del fiume Don»)."""
    n0 = n
    n = part(n) if n not in NAMES and n not in COUNTRIES and kind(n) is not None else name(n)
    if n == n0 and ENGLISH.search(n):
        FLAGGED.append(n0)
    return template.replace("di {n}", of(n)) if "di {n}" in template else template.replace("{n}", n)


def kind(s):
    # A number or a letter after the kind: «X Cave 2», «X Cave II».
    m = re.match(r"^(.*?)(\s+(?:\d+[a-z]?|[IVX]+|[A-Z]))?$", s)
    for core, num in ((s, ""), (m.group(1), m.group(2) or "")) if m and m.group(2) else ((s, ""),):
        for en, tr in SUFFIX:
            # «Denisova-Cave», «Kherlen-River»: the kind joined with a hyphen.
            for sep in (" ", "-"):
                if core.endswith(sep + en) and len(core) > len(en) + 1 and (sep == " " or en[0].isupper() or en in HYPHEN_LOWER):
                    n = core[: -len(en) - 1].strip()
                    if n.endswith("'s") or n.endswith("’s"):
                        n = n[:-2]
                    return fill(tr, n) + num
        for en, tr in PREFIX:
            if core.startswith(en + " ") and len(core) > len(en) + 1:
                return fill(tr, core[len(en) + 1 :]) + num
    return None


HYPHEN_LOWER = {"cave", "hillfort", "cemetery"}


def part(s):
    """One part between brackets and commas, without the spaces around it."""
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
            return f"{d_} {of(part(rest))}"
    m = re.match(rf"^(\d+(?:[.,]\d+)?)\s*km\s+({DIR})\s+(?:of\s+)?(.+)$", s, re.I)
    if m:
        return f"a {m.group(1)} km a {DIRS[m.group(2).lower()]} {of(part(m.group(3)))}"
    m = re.match(r"^near\s+(?:the\s+)?(.+)$", s, re.I)
    if m:
        return "vicino " + to(part(m.group(1)))
    if ENGLISH.search(s):
        FLAGGED.append(s)
    return s


def to(x):
    """«a» with the article, the same way as of(): «al villaggio di X», «a X»."""
    o = of(x)
    for a, b in (("dell'", "all'"), ("dello ", "allo "), ("della ", "alla "), ("delle ", "alle "), ("degli ", "agli "),
                 ("dei ", "ai "), ("del ", "al ")):
        if o.startswith(a):
            return b + o[len(a):]
    return "a " + x if o.startswith("di ") else o


def translate(text):
    if text in WHOLE:
        return WHOLE[text]
    pieces = re.split(r"([(),/])", text)
    out = []
    for p in pieces:
        if p in "(),/":
            out.append(p)
            continue
        if not p.strip():
            out.append(p)
            continue
        lead = p[: len(p) - len(p.lstrip())]
        trail = p[len(p.rstrip()) :]
        core = p.strip()
        out.append(lead + (part(core) if core else "") + trail)
    t = "".join(out)
    if t != text and t[:1].islower() and text[:1].isupper():
        t = t[0].upper() + t[1:]
    return t


FLAGGED = []
ENGLISH = re.compile(r"\b(of|and|the|near|km|north|south|east|west|northern|southern|eastern|western|central|northeast|northwest|southeast|southwest|"
                     r"site|bank|basin|cemetery|village|cave|district|region|county|province|municipality|town|city|island|islands|river|lake|"
                     r"valley|bay|hills?|mountains?|coast|shore|area|part|field|farm|settlement|burial|grave|tomb|church|modern|left|right|upper|"
                     r"lower|greater|lesser|new|great|middle|steppe|forest|sea|mouth|from|between|close|border|interior|road|street|park|"
                     r"rock|shelter|cemetery|necropolis|barrow|mound|quarry|hillfort|republic|krai|oblast|raion|department|arrondissement|"
                     r"prefecture|governorate|community|state|autonomous|parish|commune|island|reserve|valley|desert|plain|peninsula|cape|"
                     r"mount|point|well|shaft|garden|station|house|hall|castle|abbey|kurgan|ancestors|born|migrants|in|on|at|or|for|to)\b", re.I)


def split(t):
    """How many parts the interface shows between the brackets, as aadrPlace
    (ui/src/lib/aadrText.ts) splits them: the same for the translation as for the English."""
    m = re.match(r"^(.+?)\s*\(([^()]*)\)\s*$", t.strip().strip('"').strip())
    return len(m.group(2).split(",")) if m else None


es = json.load(open(os.path.join(root, "ui", "src", "i18n", "places", "es.json"), encoding="utf-8"))
out = {}
left = {}
shape = []
for loc in es:
    FLAGGED.clear()
    t = translate(loc)
    if split(t) != split(loc):
        shape.append(f"{loc} -> {t}")
    out[loc] = t
    if loc not in WHOLE:
        for p in FLAGGED:
            if p not in KEEP:
                left.setdefault(p, []).append(loc)

dest = os.path.join(root, "ui", "src", "i18n", "places", "it.json")
with open(dest, "w", encoding="utf-8", newline="\n") as f:
    json.dump(dict(sorted(out.items())), f, ensure_ascii=False, indent=0)
    f.write("\n")
with open(os.path.join(here, "changed_it.local.tsv"), "w", encoding="utf-8", newline="\n") as f:
    for k, v in sorted(out.items()):
        if k != v:
            f.write(f"{k}\t{v}\n")
with open(os.path.join(here, "left_it.local.tsv"), "w", encoding="utf-8", newline="\n") as f:
    for p, locs in sorted(left.items(), key=lambda x: (-len(x[1]), x[0])):
        f.write(f"{len(locs)}\t{p}\t{locs[0]}\n")
print(f"it: {len(out)} places ({sum(1 for k, v in out.items() if k != v)} change) -> {os.path.relpath(dest, root)}")
print(f"parts with English left: {len(left)} (left_it.local.tsv)")
print(f"split differently: {len(shape)} {shape[:10]}")
