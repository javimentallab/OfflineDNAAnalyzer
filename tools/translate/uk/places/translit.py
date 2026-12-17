# -*- coding: utf-8 -*-
"""Latin -> Ukrainian transliteration of place names, by language mode."""
import re, unicodedata

VOW = set("aeiouyàáâãäåæèéêëìíîïòóôõöøùúûüýąęőűœ")

FALLBACK = {"ü": "ю", "ö": "е", "ä": "е", "ð": "д", "þ": "т", "ç": "с", "ø": "е", "å": "о", "æ": "е", "ß": "сс", "ı": "и", "ł": "л", "œ": "е", "đ": "дж", "ʻ": "’", "ʼ": "’"}

def cap(s):
    return s[:1].upper() + s[1:] if s else s

def _apply(w, rules, default=None):
    """longest-match scan with context rules: rules = list of (pattern_regex, repl or func)"""
    out = []
    i = 0
    n = len(w)
    while i < n:
        for pat, rep in rules:
            m = pat.match(w, i)
            if m:
                out.append(rep(m, w, i) if callable(rep) else rep)
                i = m.end()
                break
        else:
            ch = w[i]
            if re.match(r"[A-Za-zÀ-ÿĀ-ſƀ-ɏ]", ch):
                rep = FALLBACK.get(ch)
                if rep is None:
                    base = unicodedata.normalize("NFD", ch)[0]
                    rep = base if base != ch else None
                if rep is not None:
                    w = w[:i] + rep + w[i + 1:]
                    n = len(w)
                    continue
            out.append(ch)
            i += 1
    return "".join(out)

def R(p, r):
    return (re.compile(p), r)

# ---- vowel-iotation helper: after a consonant, "ya" -> "я"; elsewhere "ya" -> "я" too (same), so simple.

def is_vowel_uk(c):
    return c in "аеєиіїоуюя"

# ---- generic / English-Russian mode -------------------------------------------------
EN = [
    R(r"shch", "щ"), R(r"sch", "ш"), R(r"tsch", "ч"), R(r"sh", "ш"), R(r"zh", "ж"), R(r"kh", "х"),
    R(r"ch", "ч"), R(r"ts", "ц"), R(r"th", "т"), R(r"ph", "ф"), R(r"gh", "г"), R(r"ck", "к"),
    R(r"yo", "йо"), R(r"ya", "я"), R(r"yu", "ю"), R(r"ye", "є"), R(r"yi", "ї"),
    R(r"ja", "я"), R(r"ju", "ю"), R(r"jo", "йо"), R(r"je", "є"),
    R(r"qu", "кв"), R(r"ee", "і"), R(r"oo", "у"), R(r"ou", "оу"),
    R(r"ay", "ай"), R(r"ey", "ей"), R(r"oy", "ой"), R(r"uy", "уй"), R(r"ai", "ай"), R(r"ei", "ей"), R(r"au", "ау"),
    R(r"ia", "іа"),  R(r"ii", "ій"),
    R(r"iy\b", "ій"), R(r"yy\b", "ий"), R(r"y\b", "й"),
    R(r"c(?=[eiy])", "с"), R(r"c", "к"),
    R(r"x", "кс"), R(r"w", "в"), R(r"h", "х"), R(r"j", "ж"),
    R(r"a", "а"), R(r"b", "б"), R(r"d", "д"), R(r"e", "е"), R(r"f", "ф"), R(r"g", "г"), R(r"i", "і"),
    R(r"k", "к"), R(r"l", "л"), R(r"m", "м"), R(r"n", "н"), R(r"o", "о"), R(r"p", "п"), R(r"q", "к"),
    R(r"r", "р"), R(r"s", "с"), R(r"t", "т"), R(r"u", "у"), R(r"v", "в"), R(r"y", "и"), R(r"z", "з"),
]
# diacritic pre-normalisation for EN (Turkic/Mongolian/Kazakh etc.)
EN_PRE = {"ö": "e", "ü": "u", "ı": "и", "ä": "а", "ə": "а", "ğ": "г", "ş": "ш", "ç": "ч", "ñ": "нь", "á": "а", "à": "а", "â": "а",
          "é": "е", "è": "е", "ê": "е", "í": "і", "ó": "о", "ú": "у", "å": "о", "ø": "е", "æ": "е", "ë": "е", "ï": "ї", "ō": "о", "ū": "у",
          "ā": "а", "ī": "і", "ē": "е", "ô": "о", "û": "у", "î": "і", "ž": "ж", "š": "ш", "č": "ч", "ć": "ч", "đ": "дж", "ń": "нь",
          "ł": "л", "ś": "сь", "ź": "зь", "ż": "ж", "ą": "он", "ę": "ен", "ř": "рж", "ě": "е", "ů": "у", "ý": "и", "ő": "е", "ű": "ю",
          "ß": "сс", "ã": "ан", "õ": "он", "ç": "с", "ș": "ш", "ț": "ц", "ă": "е", "ȋ": "і"}

def fix_uk(s):
    # soft sign / apostrophe cleanups and some endings
    s = re.sub(r"([аеєиіїоуюя])йй", r"\1й", s)
    s = s.replace("ийй", "ий").replace("ііі", "ії")
    s = re.sub(r"(?<![аеєиіїоуюя])йо", "ьо", s) if False else s
    # ending -ськ, -цьк  (sk after vowel at end) in EN mode
    return s

EN_SUF = [("shire", "шир"), ("minster", "мінстер"), ("borough", "бро"), ("worth", "ворт"), ("field", "філд"), ("mouth", "маут"), ("castle", "касл"),
          ("combe", "кумб"), ("thorpe", "торп"), ("stead", "стед"), ("ford", "форд"), ("bury", "бері"), ("wick", "вік"), ("wich", "віч"), ("wood", "вуд"),
          ("ham", "гем"), ("ton", "тон"), ("ley", "лі"), ("bridge", "бридж"), ("land", "ленд"), ("hurst", "герст"), ("well", "велл"), ("by", "бі")]
EN_SUF_MIN = {"ham": 6, "ton": 6, "ley": 6, "land": 6, "well": 6, "by": 7, "wood": 6, "ford": 6}

def en(w):
    w = w.lower()
    for suf, rep in EN_SUF:
        if w.endswith(suf) and len(w) >= max(len(suf) + 3, EN_SUF_MIN.get(suf, 0)) and re.fullmatch(r"[a-z]+", w):
            return en(w[: -len(suf)]) + rep
    # words ending skiy/sky/skoy/skaya
    w = re.sub(r"skiy$|skij$|sky$|skyi$", "ський", w)
    w = re.sub(r"skaya$|skaja$", "ська", w)
    w = re.sub(r"skoye$|skoe$", "ське", w)
    w = re.sub(r"tskiy$|tsky$", "цький", w)
    w = re.sub(r"(?<=[bcdfghklmnprstvz])y$", "ий", w)
    w = re.sub(r"([aeiou])sk$", r"\1ськ", w)
    w = re.sub(r"([aeiou])tsk$", r"\1цьк", w)
    w = re.sub(r"sk$", "ськ", w) if False else w
    pre = "".join(EN_PRE.get(c, c) for c in w)
    out = _apply(pre, EN)
    out = fix_uk(out)
    out = re.sub(r"(?<=[бвгґджзклмнпрстфхцчшщ])й(?=[аеєиіїоуюя])", "й", out)
    return out

# ---- Hungarian ------------------------------------------------------------------------
HU = [
    R(r"dzs", "дж"), R(r"ccs", "чч"), R(r"ssz", "сс"), R(r"zzs", "жж"),
    R(r"cs", "ч"), R(r"sz", "с"), R(r"zs", "ж"), R(r"gy", "дь"), R(r"ny", "нь"), R(r"ty", "ть"), R(r"ly", "й"),
    R(r"dz", "дз"), R(r"ts", "ц"),
    R(r"[áÁ]", "а"), R(r"[éÉ]", "е"), R(r"[íÍ]", "і"), R(r"[óÓ]", "о"), R(r"[öőÖŐ]", "е"), R(r"[úÚ]", "у"), R(r"[üűÜŰ]", "ю"),
    R(r"j", "й"), R(r"c", "ц"), R(r"s", "ш"), R(r"y", "і"),
    R(r"a", "а"), R(r"b", "б"), R(r"d", "д"), R(r"e", "е"), R(r"f", "ф"), R(r"g", "ґ"), R(r"h", "г"), R(r"i", "і"),
    R(r"k", "к"), R(r"l", "л"), R(r"m", "м"), R(r"n", "н"), R(r"o", "о"), R(r"p", "п"), R(r"q", "к"),
    R(r"r", "р"), R(r"t", "т"), R(r"u", "у"), R(r"v", "в"), R(r"w", "в"), R(r"x", "кс"), R(r"z", "з"),
]
def hu(w):
    out = _apply(w.lower(), HU)
    return out

# ---- Polish ---------------------------------------------------------------------------
PL = [
    R(r"szcz", "щ"), R(r"cz", "ч"), R(r"sz", "ш"), R(r"rz", "ж"), R(r"dż", "дж"), R(r"dz", "дз"), R(r"dź", "дзь"),
    R(r"ch", "х"), R(r"ci(?=[aeiouąęó])", "ц"), R(r"si(?=[aeiouąęó])", "сь"), R(r"ni(?=[aeiouąęó])", "нь"), R(r"zi(?=[aeiouąęó])", "зь"),
    R(r"ć", "ць"), R(r"ś", "сь"), R(r"ź", "зь"), R(r"ń", "нь"), R(r"ż", "ж"), R(r"ł", "л"), R(r"ó", "у"), R(r"ą", "он"), R(r"ę", "ен"),
    R(r"ie", "є"), R(r"ia", "я"), R(r"io", "йо"), R(r"iu", "ю"),
    R(r"j", "й"), R(r"c", "ц"), R(r"y", "и"), R(r"w", "в"),
    R(r"a", "а"), R(r"b", "б"), R(r"d", "д"), R(r"e", "е"), R(r"f", "ф"), R(r"g", "ґ"), R(r"h", "г"), R(r"i", "і"),
    R(r"k", "к"), R(r"l", "л"), R(r"m", "м"), R(r"n", "н"), R(r"o", "о"), R(r"p", "п"), R(r"q", "к"),
    R(r"r", "р"), R(r"s", "с"), R(r"t", "т"), R(r"u", "у"), R(r"v", "в"), R(r"x", "кс"), R(r"z", "з"),
]
def pl(w):
    out = _apply(w.lower(), PL)
    out = re.sub(r"([цсзнь])ь?(?=[іє])", lambda m: m.group(0), out)
    return out

# ---- Slavic Latin (Czech/Slovak/Croatian/Serbian/Slovene) ------------------------------
SL = [
    R(r"dž", "дж"), R(r"lj", "ль"), R(r"nj", "нь"), R(r"ch", "х"), R(r"dz", "дз"),
    R(r"č", "ч"), R(r"ć", "ч"), R(r"š", "ш"), R(r"ž", "ж"), R(r"đ", "дж"), R(r"ř", "рж"), R(r"ě", "е"), R(r"ů", "у"), R(r"ň", "нь"), R(r"ť", "ть"), R(r"ď", "дь"),
    R(r"[áÁ]", "а"), R(r"[éÉ]", "е"), R(r"[íÍ]", "і"), R(r"[óÓ]", "о"), R(r"[úÚ]", "у"), R(r"[ýÝ]", "и"), R(r"ä", "е"), R(r"ô", "уо"), R(r"ľ", "ль"), R(r"ĺ", "л"), R(r"ŕ", "р"),
    R(r"j", "й"), R(r"c", "ц"), R(r"y", "и"), R(r"w", "в"),
    R(r"a", "а"), R(r"b", "б"), R(r"d", "д"), R(r"e", "е"), R(r"f", "ф"), R(r"g", "г"), R(r"h", "г"), R(r"i", "і"),
    R(r"k", "к"), R(r"l", "л"), R(r"m", "м"), R(r"n", "н"), R(r"o", "о"), R(r"p", "п"), R(r"q", "к"),
    R(r"r", "р"), R(r"s", "с"), R(r"t", "т"), R(r"u", "у"), R(r"v", "в"), R(r"x", "кс"), R(r"z", "з"),
]
def sl(w):
    out = _apply(w.lower(), SL)
    return out

# ---- German ----------------------------------------------------------------------------
DE = [
    R(r"tsch", "ч"), R(r"sch", "ш"), R(r"ch(?<=[aouAOU]ch)", "х"), R(r"ch", "х"), R(r"ck", "к"), R(r"tz", "ц"), R(r"pf", "пф"), R(r"ph", "ф"),
    R(r"ei", "ай"), R(r"ie", "і"), R(r"eu", "ой"), R(r"äu", "ой"), R(r"au", "ау"), R(r"ee", "е"), R(r"aa", "а"), R(r"oo", "о"),
    R(r"^st", "шт"), R(r"^sp", "шп"), R(r"s(?=[aeiouäöüy])", "з"), R(r"ß", "сс"), R(r"ä", "е"), R(r"ö", "е"), R(r"ü", "ю"),
    R(r"th", "т"), R(r"qu", "кв"), R(r"dt", "т"),
    R(r"j", "й"), R(r"w", "в"), R(r"v", "ф"), R(r"z", "ц"), R(r"y", "і"), R(r"c", "ц"),
    R(r"a", "а"), R(r"b", "б"), R(r"d", "д"), R(r"e", "е"), R(r"f", "ф"), R(r"g", "ґ"), R(r"h", "г"), R(r"i", "і"),
    R(r"k", "к"), R(r"l", "л"), R(r"m", "м"), R(r"n", "н"), R(r"o", "о"), R(r"p", "п"), R(r"q", "к"),
    R(r"r", "р"), R(r"s", "с"), R(r"t", "т"), R(r"u", "у"), R(r"x", "кс"),
]
def de(w):
    w = w.lower()
    return _apply(w, DE)

# ---- Scandinavian ------------------------------------------------------------------------
SC = [
    R(r"skj", "ш"), R(r"sj", "ш"), R(r"kj", "ч"), R(r"hj", "й"), R(r"gj", "й"), R(r"lj", "льй"), R(r"ch", "х"), R(r"ck", "к"), R(r"th", "т"), R(r"ph", "ф"),
    R(r"å", "о"), R(r"æ", "е"), R(r"ø", "е"), R(r"ö", "е"), R(r"ä", "е"), R(r"ü", "ю"), R(r"ð", "д"), R(r"þ", "т"), R(r"é", "е"), R(r"á", "а"),R(r"í","і"),R(r"ó","о"),R(r"ú","у"),R(r"ý","и"),
    R(r"j", "й"), R(r"w", "в"), R(r"c", "к"), R(r"y", "ю"), R(r"z", "с"), R(r"x", "кс"), R(r"qu", "кв"),
    R(r"a", "а"), R(r"b", "б"), R(r"d", "д"), R(r"e", "е"), R(r"f", "ф"), R(r"g", "г"), R(r"h", "г"), R(r"i", "і"),
    R(r"k", "к"), R(r"l", "л"), R(r"m", "м"), R(r"n", "н"), R(r"o", "о"), R(r"p", "п"), R(r"q", "к"),
    R(r"r", "р"), R(r"s", "с"), R(r"t", "т"), R(r"u", "у"), R(r"v", "в"),
]
def sc(w):
    return _apply(w.lower(), SC)

# ---- Spanish / Portuguese ----------------------------------------------------------------
ES = [
    R(r"ll", "§"),
    R(r"ch", "ч"), R(r"qu(?=[ei])", "к"), R(r"gu(?=[ei])", "ґ"), R(r"gü", "гу"), R(r"g(?=[ei])", "х"), R(r"ñ", "нь"),
    R(r"c(?=[ei])", "с"), R(r"ci(?=[aou])", "сі"), R(r"cc", "кс"), R(r"c", "к"), R(r"j", "х"), R(r"z", "с"), R(r"h", ""), R(r"x", "кс"), R(r"qu", "ку"),
    R(r"[áÁ]", "а"), R(r"[éÉ]", "е"), R(r"[íÍ]", "і"), R(r"[óÓ]", "о"), R(r"[úÚ]", "у"), R(r"ü", "у"),
    R(r"y(?=[aeiou])", "й"), R(r"y", "і"), R(r"v", "в"), R(r"w", "в"),
    R(r"a", "а"), R(r"b", "б"), R(r"d", "д"), R(r"e", "е"), R(r"f", "ф"), R(r"g", "г"), R(r"i", "і"),
    R(r"k", "к"), R(r"l", "л"), R(r"m", "м"), R(r"n", "н"), R(r"o", "о"), R(r"p", "п"), R(r"q", "к"),
    R(r"r", "р"), R(r"s", "с"), R(r"t", "т"), R(r"u", "у"),
]
def es(w):
    r = _apply(w.lower(), ES)
    for a, b in (("§а", "лья"), ("§е", "льє"), ("§о", "льйо"), ("§у", "лью"), ("§і", "лі"), ("§", "ль")):
        r = r.replace(a, b)
    return r

# ---- Italian ------------------------------------------------------------------------------
IT = [
    R(r"sci(?=[aou])", "ш"), R(r"sc(?=[ei])", "ш"), R(r"cci(?=[aou])", "чч"), R(r"cc(?=[ei])", "чч"), R(r"ci(?=[aou])", "ч"), R(r"c(?=[ei])", "ч"),
    R(r"ch", "к"), R(r"ggi(?=[aou])", "джд"), R(r"gg(?=[ei])", "дж"), R(r"gi(?=[aou])", "дж"), R(r"g(?=[ei])", "дж"), R(r"gh", "ґ"),
    R(r"gli", "ллі"), R(r"gn", "нь"), R(r"qu", "кв"), R(r"zz", "цц"), R(r"z", "ц"), R(r"c", "к"), R(r"h", ""), R(r"j", "й"), R(r"x", "кс"),
    R(r"[àÀ]", "а"), R(r"[èéÈÉ]", "е"), R(r"[ìíÌ]", "і"), R(r"[òóÒ]", "о"), R(r"[ùúÙ]", "у"), R(r"y", "і"), R(r"w", "в"),
    R(r"a", "а"), R(r"b", "б"), R(r"d", "д"), R(r"e", "е"), R(r"f", "ф"), R(r"g", "ґ"), R(r"i", "і"),
    R(r"k", "к"), R(r"l", "л"), R(r"m", "м"), R(r"n", "н"), R(r"o", "о"), R(r"p", "п"), R(r"q", "к"),
    R(r"r", "р"), R(r"s", "с"), R(r"t", "т"), R(r"u", "у"), R(r"v", "в"),
]
def it(w):
    return _apply(w.lower(), IT)

# ---- French ----------------------------------------------------------------------------------
FR = [
    R(r"eaux?\b", "о"), R(r"eau", "о"), R(r"ou", "у"), R(r"oi", "уа"), R(r"ai(?=[nm]\b)", "е"), R(r"ain\b", "ен"), R(r"ain", "ен"), R(r"ai", "е"), R(r"au", "о"), R(r"eu", "е"),
    R(r"ch", "ш"), R(r"ph", "ф"), R(r"qu", "к"), R(r"gn", "нь"), R(r"gu(?=[ei])", "г"), R(r"g(?=[eiy])", "ж"), R(r"ç", "с"), R(r"c(?=[eiy])", "с"), R(r"c", "к"),
    R(r"ill", "ій"), R(r"ill", "ій"), R(r"j", "ж"), R(r"h", ""), R(r"w", "в"), R(r"x", "кс"), R(r"y", "і"),
    R(r"[àâÀ]", "а"), R(r"[éèêëÉ]", "е"), R(r"[îï]", "і"), R(r"[ôÔ]", "о"), R(r"[ùûü]", "ю"), R(r"œ", "е"), R(r"æ", "е"),
    R(r"on\b", "он"), R(r"an\b", "ан"), R(r"en\b", "ан"),
    R(r"a", "а"), R(r"b", "б"), R(r"d", "д"), R(r"e", "е"), R(r"f", "ф"), R(r"g", "г"), R(r"i", "і"),
    R(r"k", "к"), R(r"l", "л"), R(r"m", "м"), R(r"n", "н"), R(r"o", "о"), R(r"p", "п"), R(r"q", "к"),
    R(r"r", "р"), R(r"s", "с"), R(r"t", "т"), R(r"u", "ю"), R(r"v", "в"), R(r"z", "з"),
]
def fr(w):
    return _apply(w.lower(), FR)

# ---- Pinyin ------------------------------------------------------------------------------------
PY_INIT = ["zh", "ch", "sh", "b", "p", "m", "f", "d", "t", "n", "l", "g", "k", "h", "j", "q", "x", "r", "z", "c", "s", "y", "w"]
PY_UK_INIT = {"zh": "чж", "ch": "ч", "sh": "ш", "b": "б", "p": "п", "m": "м", "f": "ф", "d": "д", "t": "т", "n": "н", "l": "л", "g": "г", "k": "к",
              "h": "х", "j": "цз", "q": "ц", "x": "с", "r": "ж", "z": "цз", "c": "ц", "s": "с", "y": "", "w": "", "": ""}
PY_FIN = ["iang", "iong", "uang", "ueng", "ang", "eng", "ing", "ong", "uan", "ian", "iao", "uai", "ai", "ei", "ao", "ou", "an", "en", "in", "un",
          "ia", "ie", "iu", "ua", "uo", "ue", "ui", "ve", "van", "vn", "er", "a", "o", "e", "i", "u", "v"]
def pinyin_syllables(w):
    w = w.lower().replace("ü", "v")
    def parse(i):
        if i == len(w):
            return []
        cands = []
        for ini in PY_INIT + [""]:
            if w.startswith(ini, i):
                j = i + len(ini)
                for f in PY_FIN:
                    if ini == "" and f[0] not in "aoe":
                        continue
                    if w.startswith(f, j):
                        cands.append((ini, f, j + len(f)))
        for ini, f, k in cands:
            r = parse(k)
            if r is not None:
                return [(ini, f)] + r
        return None
    return parse(0)
PY_FIN_UK = {"a": "а", "o": "о", "e": "е", "i": "і", "u": "у", "v": "ю", "ai": "ай", "ei": "ей", "ao": "ао", "ou": "оу", "an": "ань", "en": "ень", "ang": "ан", "eng": "ен",
             "ong": "ун", "er": "ер", "ia": "я", "ie": "є", "iu": "ю", "ua": "уа", "uo": "о", "ue": "ує", "ui": "уй", "ve": "ює", "van": "юань", "vn": "юнь",
             "in": "інь", "ing": "ін", "un": "унь", "ian": "янь", "iao": "яо", "iang": "ян", "iong": "юн", "uan": "уань", "uang": "уан", "uai": "уай", "ueng": "уен"}
def pinyin(w):
    syl = pinyin_syllables(w)
    if not syl:
        return None
    out = ""
    for init, fin in syl:
        ui = PY_UK_INIT[init]
        # after sibilant-ish initials the vowel i is written "ий"/"и": Chinese zi/ci/si -> цзи/цзи..., zhi/chi/shi/ri -> чжи, чи, ші, жи
        if fin == "i":
            if init in ("zh", "ch", "sh", "r"):
                f = "и" if init != "sh" else "и"
            elif init in ("z", "c", "s"):
                f = "ы" if False else "и"
            else:
                f = "і"
        elif fin == "i" and init in ("j", "q", "x"):
            f = "і"
        else:
            f = PY_FIN_UK[fin]
            if init in ("", "y", "w"):
                # y/w initial: yi->і, ya->я ..
                pass
        if init == "y":
            f = {"a": "я", "o": "йо", "e": "є", "i": "і", "u": "ю", "ao": "яо", "an": "янь", "ang": "ян", "ou": "ю", "ong": "юн", "in": "інь", "ing": "ін", "ian": "янь", "ue": "юе", "uan": "юань", "un": "юнь", "ve": "юе", "v": "ю", "van": "юань", "vn": "юнь", "iang": "ян", "iong": "юн", "en": "ень", "eng":"ен"}.get(fin, PY_FIN_UK[fin])
            ui = ""
        if init == "w":
            f = {"a": "ва", "o": "во", "u": "у", "ei": "вей", "ai": "вай", "an": "вань", "ang": "ван", "en": "вень", "eng": "вен"}.get(fin, "в" + PY_FIN_UK.get(fin, ""))
            ui = ""
        if init in ("j", "q", "x") and fin in ("v", "ve", "van", "vn"):
            f = {"v": "ю", "ve": "юе", "van": "юань", "vn": "юнь"}[fin]
        if init in ("j", "q", "x") and fin in ("u", "ue", "uan", "un"):
            f = {"u": "ю", "ue": "юе", "uan": "юань", "un": "юнь"}[fin]
        if init in ("j", "q", "x") and fin in ("ia", "ie", "iu", "ian", "iao", "iang", "iong", "in", "ing"):
            f = PY_FIN_UK[fin]
            # after ц/с the iotated letters: цзя
        if init in ("j", "q", "x", "zh", "ch", "sh", "z", "c", "s", "r") and f.startswith("я"):
            pass
        out += ui + f
    out = out.replace("ньн", "нь").replace("цзі", "цзі")
    # final nasal fix: 'ань' as final syllable ('an' -> ань) keep; but 'ang'->'ан'
    return out

# ---- dispatcher ----------------------------------------------------------------------------------
MODES = {"en": en, "hu": hu, "pl": pl, "sl": sl, "de": de, "sc": sc, "es": es, "it": it, "fr": fr}

def translit_word(w, mode):
    """Transliterate one word (may contain hyphens/apostrophes/digits)"""
    # split on hyphens and apostrophes and digits, keep separators
    parts = re.split(r"(['’`\-–—_.])", w)
    out = []
    for p in parts:
        if not p or re.fullmatch(r"['’`\-–—_.]", p):
            out.append("’" if p in ("'", "’", "`") else p)
            continue
        if re.search(r"\d", p):
            segs = re.split(r"(\d+)", p)
            out.append("".join(s if s.isdigit() else translit_core(s, mode) for s in segs))
            continue
        out.append(translit_core(p, mode))
    r = "".join(out)
    return r

ROMAN = re.compile(r"^(?=[IVXLC]+$)(I|II|III|IV|V|VI|VII|VIII|IX|X|XI|XII|XIII|XIV|XV)$")

def translit_core(p, mode):
    if not p:
        return p
    if ROMAN.match(p):
        return p
    if not re.search(r"[A-Za-zÀ-ÿĀ-ſ]", p):
        return p
    if mode == "zh":
        r = pinyin(p)
        if r:
            return cap(r) if p[0].isupper() else r
        mode = "en"
    f = MODES.get(mode, en)
    r = f(p)
    if p.isupper() and len(p) > 1 and len(p) <= 4:
        return r.upper()
    return cap(r) if p[0].isupper() else r
