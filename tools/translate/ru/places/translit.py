"""Latin -> Cyrillic (Russian) transcription of place names, by the language of the place.
Own rules, no external service. Used by translate_ru.py for the proper names that have no hand-made form.
"""
import re
import unicodedata

CV = "аеёиоуыэюя"
CONS_HARD = "жшчщцг"


def _c(pairs):
    return [(re.compile(p), r) for p, r in pairs]


def E(prev, m):
    """e: э at the start of a name or after a vowel, е after a consonant."""
    return "э" if (not prev or prev[-1] in CV or prev[-1] in "ьъ-") else "е"


def E_ru(prev, m):
    return "е"


def YA(prev, m):
    return "я"


V = "aeiouyáéíóúàèìòùâêîôûäëïöüåæøœāēīōūőű"
VL = f"[{V}]"


def _vowel_i(prev, m):
    return "й"


# ---- generic (English-like and any other Latin script) ----
GEN = _c([
    (r"yu", "ю"), (r"ya", "я"), (r"yo", "ё"), (r"ye", "е"), (r"sch", "ш"), (r"tch", "ч"), (r"ch", "ч"), (r"sh", "ш"), (r"th", "т"), (r"ph", "ф"), (r"kh", "х"), (r"zh", "ж"),
    (r"gh", "г"), (r"ts", "ц"), (r"dj", "дж"), (r"dz", "дз"), (r"ck", "к"), (r"qu", "кв"), (r"ng(?=[aeiou])", "нг"),
    (r"x", "кс"), (r"c(?=[eiy])", "с"), (r"c", "к"), (r"q", "к"), (r"j", "дж"), (r"w", "в"), (r"h", "х"),
    (r"(?<=[aeiouy])i(?![aeiouy])", "й"), (r"(?<=[aeiou])y(?![aeiouy])", "й"),
    (r"ee", "и"), (r"oo", "у"), (r"ou", "оу"), (r"(?<=[a-z][bcdfghklmnprstvwz])e$", ""),
    (r"y(?=[aeiou])", "й"), (r"a", "а"), (r"b", "б"), (r"d", "д"), (r"e", E), (r"f", "ф"), (r"g", "г"), (r"i", "и"),
    (r"k", "к"), (r"l", "л"), (r"m", "м"), (r"n", "н"), (r"o", "о"), (r"p", "п"), (r"r", "р"), (r"s", "с"), (r"t", "т"),
    (r"u", "у"), (r"v", "в"), (r"y", "и"), (r"z", "з"),
    (r"[áàâäåā]", "а"), (r"[éèêëē]", E), (r"[íìîïī]", "и"), (r"[óòôöōø]", "о"), (r"[úùûüū]", "у"), (r"æ", "э"), (r"œ", "ё"),
    (r"ç", "с"), (r"ñ", "нь"), (r"š", "ш"), (r"ž", "ж"), (r"č", "ч"), (r"ć", "ч"), (r"ł", "л"), (r"ß", "сс"),
])

# ---- Russian / Belarusian / Ukrainian written in Latin ----
RU = _c([
    (r"shch", "щ"), (r"sch", "щ"), (r"zh", "ж"), (r"kh", "х"), (r"ts", "ц"), (r"tch", "ч"), (r"ch", "ч"), (r"sh", "ш"),
    (r"yu", "ю"), (r"ya", "я"), (r"yo", "ё"), (r"ye", "е"), (r"yi", "ый"), (r"ju", "ю"), (r"ja", "я"),
    (r"(?<=[aeiouy])y(?![aeiouy])", "й"),
    (r"iy$", "ий"), (r"yy$", "ый"), (r"ii$", "ий"), (r"ey$", "ей"), (r"oy$", "ой"), (r"ay$", "ай"), (r"uy$", "уй"),
    (r"(?<=[aeiou])i", "й"),
    (r"(?<=[bcdfghjklmnpqrstvwxz])(?<!a[nrlt])y$", "ый"),
    (r"a", "а"), (r"b", "б"), (r"v", "в"), (r"g", "г"), (r"d", "д"), (r"e", E_ru), (r"z", "з"), (r"i", "и"),
    (r"j", "й"), (r"y", "ы"), (r"k", "к"), (r"l", "л"), (r"m", "м"), (r"n", "н"), (r"o", "о"), (r"p", "п"), (r"r", "р"),
    (r"s", "с"), (r"t", "т"), (r"u", "у"), (r"f", "ф"), (r"h", "х"), (r"c", "к"), (r"x", "кс"), (r"w", "в"), (r"q", "к"),
    (r"[’'`]", "ь"), (r"ė", "е"), (r"ë", "ё"), (r"ï", "и"), (r"ö", "о"), (r"ü", "у"), (r"ä", "я"), (r"š", "ш"), (r"č", "ч"),
    (r"ž", "ж"), (r"ı", "ы"),
])

# Ukrainian: h = г, y = и, i = и, -iv = -ов
UK = _c([
    (r"shch", "щ"), (r"zh", "ж"), (r"kh", "х"), (r"ts", "ц"), (r"ch", "ч"), (r"sh", "ш"),
    (r"yi", "ий"), (r"yu", "ю"), (r"ya", "я"), (r"ye", "е"), (r"yo", "ё"), (r"ia$", "ия"), (r"ia(?=[^aeiou])", "ия"),
    (r"iv$", "ов"), (r"iv(?=[ak])", "ов"), (r"ivka$", "овка"), (r"ky$", "кий"), (r"yy$", "ый"), (r"iy$", "ий"),
    (r"(?<=[aeiou])i", "й"), (r"(?<=[aeiou])y(?![aeiouy])", "й"),
    (r"h", "г"), (r"y", "и"), (r"i", "и"),
    (r"a", "а"), (r"b", "б"), (r"v", "в"), (r"g", "г"), (r"d", "д"), (r"e", E_ru), (r"z", "з"), (r"j", "й"), (r"k", "к"),
    (r"l", "л"), (r"m", "м"), (r"n", "н"), (r"o", "о"), (r"p", "п"), (r"r", "р"), (r"s", "с"), (r"t", "т"), (r"u", "у"),
    (r"f", "ф"), (r"c", "ц"), (r"w", "в"), (r"x", "кс"), (r"q", "к"),
    (r"[’'`]", "ь"), (r"[іï]", "и"), (r"ё", "ё"),
])

# Kazakh, Kyrgyz, Mongolian, Turkic of Central Asia (Latin romanisation)
KK = _c([
    (r"sh", "ш"), (r"ch", "ч"), (r"zh", "ж"), (r"kh", "х"), (r"ts", "ц"), (r"gh", "г"), (r"ng", "нг"),
    (r"yu", "ю"), (r"ya", "я"), (r"yo", "ё"),
    (r"(?<=[aeiouöüıäy])i(?![aeiouöüıäy])", "й"),
    (r"a", "а"), (r"b", "б"), (r"v", "в"), (r"g", "г"), (r"d", "д"), (r"e", E), (r"z", "з"), (r"i", "и"), (r"j", "ж"),
    (r"y", "й"), (r"k", "к"), (r"l", "л"), (r"m", "м"), (r"n", "н"), (r"o", "о"), (r"p", "п"), (r"r", "р"), (r"s", "с"),
    (r"t", "т"), (r"u", "у"), (r"f", "ф"), (r"h", "х"), (r"c", "к"), (r"x", "х"), (r"w", "в"), (r"q", "к"),
    (r"ö", "о"), (r"ü", "у"), (r"ı", "ы"), (r"ä", "а"), (r"ğ", "г"), (r"ñ", "н"), (r"ş", "ш"), (r"ç", "ч"), (r"ё", "ё"),
    (r"[’'`]", ""),
])

# Hungarian
HU = _c([
    (r"dzs", "дж"), (r"cs", "ч"), (r"sz", "с"), (r"zs", "ж"), (r"gy", "дь"), (r"ny", "нь"), (r"ty", "ть"), (r"ly", "й"),
    (r"tt", "тт"), (r"s", "ш"), (r"c", "ц"), (r"z", "з"), (r"j", "й"), (r"x", "кс"), (r"q", "к"), (r"w", "в"), (r"y", "и"),
    (r"[áa]", "а"), (r"[ée]", E), (r"[íi]", "и"), (r"[óo]", "о"), (r"[öő]", "ё"), (r"[úu]", "у"), (r"[üű]", "ю"),
    (r"b", "б"), (r"d", "д"), (r"f", "ф"), (r"g", "г"), (r"h", "х"), (r"k", "к"), (r"l", "л"), (r"m", "м"), (r"n", "н"),
    (r"p", "п"), (r"r", "р"), (r"t", "т"), (r"v", "в"),
])

# Polish
PL = _c([
    (r"szcz", "щ"), (r"sz", "ш"), (r"cz", "ч"), (r"rz", "ж"), (r"ch", "х"), (r"dż", "дж"), (r"dź", "дзь"), (r"dzi(?=[aeouąę])", "дзь"),
    (r"dz", "дз"), (r"ci(?=[aeouąę])", "ць"), (r"si(?=[aeouąę])", "сь"), (r"ni(?=[aeouąę])", "нь"), (r"zi(?=[aeouąę])", "зь"),
    (r"(?<=[bdfghjklmprtwv])i(?=[aeouąę])", "ь"),
    (r"ź", "зь"), (r"ż", "ж"), (r"ś", "сь"), (r"ć", "чь"), (r"ń", "нь"), (r"ł", "л"), (r"ó", "у"), (r"ą", "он"),
    (r"ę$", "е"), (r"ę", "ен"), (r"w", "в"), (r"j", "й"), (r"y", "ы"), (r"x", "кс"), (r"q", "к"),
    (r"a", "а"), (r"b", "б"), (r"c", "ц"), (r"d", "д"), (r"e", E), (r"f", "ф"), (r"g", "г"), (r"h", "х"), (r"i", "и"),
    (r"k", "к"), (r"l", "л"), (r"m", "м"), (r"n", "н"), (r"o", "о"), (r"p", "п"), (r"r", "р"), (r"s", "с"), (r"t", "т"),
    (r"u", "у"), (r"v", "в"), (r"z", "з"),
])

# Czech and Slovak
CS = _c([
    (r"ch", "х"), (r"dž", "дж"), (r"dz", "дз"), (r"ď", "дь"), (r"ť", "ть"), (r"ň", "нь"), (r"ľ", "ль"), (r"ĺ", "ль"), (r"ŕ", "р"),
    (r"ř", "рж"), (r"č", "ч"), (r"š", "ш"), (r"ž", "ж"), (r"ě", "е"), (r"ů", "у"), (r"ô", "уо"), (r"ä", "е"),
    (r"c", "ц"), (r"j", "й"), (r"h", "г"), (r"w", "в"), (r"x", "кс"), (r"q", "к"),
    (r"[áa]", "а"), (r"[ée]", E), (r"[íiýy]", "и"), (r"[óo]", "о"), (r"[úu]", "у"),
    (r"b", "б"), (r"d", "д"), (r"f", "ф"), (r"g", "г"), (r"k", "к"), (r"l", "л"), (r"m", "м"), (r"n", "н"), (r"p", "п"),
    (r"r", "р"), (r"s", "с"), (r"t", "т"), (r"v", "в"), (r"z", "з"),
])

# Croatian, Serbian, Slovene, Bosnian
HR = _c([
    (r"dž", "дж"), (r"lj", "ль"), (r"nj", "нь"), (r"đ", "дж"), (r"č", "ч"), (r"ć", "ч"), (r"š", "ш"), (r"ž", "ж"),
    (r"ije", "е"), (r"c", "ц"), (r"j", "й"), (r"h", "х"), (r"w", "в"), (r"x", "кс"), (r"q", "к"), (r"y", "и"),
    (r"a", "а"), (r"b", "б"), (r"d", "д"), (r"e", E), (r"f", "ф"), (r"g", "г"), (r"i", "и"), (r"k", "к"), (r"l", "л"),
    (r"m", "м"), (r"n", "н"), (r"o", "о"), (r"p", "п"), (r"r", "р"), (r"s", "с"), (r"t", "т"), (r"u", "у"), (r"v", "в"),
    (r"z", "з"),
])

# Romanian
RO = _c([
    (r"ce|ci", lambda p, m: "ч" + ("е" if m.group(0) == "ce" else "и")), (r"ch", "к"), (r"gh", "г"),
    (r"ge", "дже"), (r"gi", "джи"), (r"ă", "э"), (r"[âî]", "ы"), (r"[șş]", "ш"), (r"[țţ]", "ц"), (r"sch", "ск"),
    (r"c", "к"), (r"j", "ж"), (r"x", "кс"), (r"w", "в"), (r"y", "и"), (r"q", "к"),
    (r"a", "а"), (r"b", "б"), (r"d", "д"), (r"e", E), (r"f", "ф"), (r"g", "г"), (r"h", "х"), (r"i", "и"), (r"k", "к"),
    (r"l", "л"), (r"m", "м"), (r"n", "н"), (r"o", "о"), (r"p", "п"), (r"r", "р"), (r"s", "с"), (r"t", "т"), (r"u", "у"),
    (r"v", "в"), (r"z", "з"),
])

# German, Dutch, Austrian
DE = _c([
    (r"^sp", "шп"), (r"^st", "шт"), (r"sch", "ш"), (r"tsch", "ч"), (r"ch", "х"), (r"ck", "к"), (r"tz", "ц"), (r"pf", "пф"),
    (r"qu", "кв"), (r"ph", "ф"), (r"th", "т"), (r"ie", "и"), (r"ei", "ай"), (r"ey", "ай"), (r"eu", "ой"), (r"äu", "ой"),
    (r"au", "ау"), (r"ij", "ей"), (r"oe", "ё"), (r"ue", "ю"), (r"ae", "е"),
    (r"(?<=[aeiouäöü])h(?![aeiouäöü])", ""), (r"ß", "сс"), (r"ä", "е"), (r"ö", "ё"), (r"ü", "ю"),
    (r"s(?=[aeiouäöü])", "з"), (r"z", "ц"), (r"w", "в"), (r"v", "ф"), (r"j", "й"), (r"y", "и"), (r"x", "кс"), (r"c", "ц"),
    (r"a", "а"), (r"b", "б"), (r"d", "д"), (r"e", E), (r"f", "ф"), (r"g", "г"), (r"h", "х"), (r"i", "и"), (r"k", "к"),
    (r"l", "л"), (r"m", "м"), (r"n", "н"), (r"o", "о"), (r"p", "п"), (r"q", "к"), (r"r", "р"), (r"s", "с"), (r"t", "т"),
    (r"u", "у"),
])

# French
FR = _c([
    (r"eaux?", "о"), (r"eau", "о"), (r"ou", "у"), (r"oi", "уа"), (r"ai(?=[nm]\b|[nm][^aeiou])", "ен"), (r"ain", "ен"), (r"ein", "ен"),
    (r"au", "о"), (r"ai", "э"), (r"ei", "э"), (r"eu", "ё"), (r"œu", "ё"),
    (r"(?<=[aeiouy])ill", "ий"), (r"ill", "ий"), (r"gn", "нь"), (r"ch", "ш"), (r"qu", "к"), (r"ph", "ф"), (r"th", "т"),
    (r"gu(?=[eiéèê])", "г"), (r"g(?=[eiéèêy])", "ж"), (r"c(?=[eiéèêy])", "с"), (r"ç", "с"), (r"c", "к"),
    (r"(?<=[aeiou])s(?=[aeiou])", "з"), (r"on(?![aeiou])", "он"), (r"[ae]n(?![aeiou])", "ан"), (r"[ae]m(?=[bp])", "ан"), (r"in(?![aeiou])", "ен"),
    (r"un(?![aeiou])", "ен"), (r"(?<=[^aeiouy])e$", ""), (r"[st]$", ""), (r"x$", ""),
    (r"j", "ж"), (r"w", "в"), (r"y", "и"), (r"x", "кс"), (r"q", "к"), (r"h", ""),
    (r"[éèêë]", "е"), (r"[àâ]", "а"), (r"[îï]", "и"), (r"ô", "о"), (r"[ùû]", "у"), (r"ü", "ю"), (r"œ", "ё"), (r"æ", "э"),
    (r"a", "а"), (r"b", "б"), (r"d", "д"), (r"e", E), (r"f", "ф"), (r"g", "г"), (r"i", "и"), (r"k", "к"), (r"l", "л"),
    (r"m", "м"), (r"n", "н"), (r"o", "о"), (r"p", "п"), (r"r", "р"), (r"s", "с"), (r"t", "т"), (r"u", "у"), (r"v", "в"),
    (r"z", "з"),
])

# Spanish (and Catalan, Galician)
ES = _c([
    (r"ch", "ч"), (r"ll", "льй"), (r"(?<=[bcdfghjklmnpqrstvwxz])i(?=[aeou])", ""), (r"qu(?=[eiéí])", "к"), (r"gu(?=[eiéí])", "г"), (r"g(?=[eiéí])", "х"), (r"c(?=[eiéí])", "с"),
    (r"ñ", "нь"), (r"j", "х"), (r"h", ""), (r"z", "с"), (r"v", "в"), (r"w", "в"), (r"x", "кс"), (r"y(?![aeiou])", "и"), (r"y", "й"),
    (r"c", "к"), (r"q", "к"), (r"ü", "у"),
    (r"(?<=[aeo])i(?![aeiou])", "й"), (r"(?<=[aei])u(?![aeiou])", "у"),
    (r"[áa]", "а"), (r"[ée]", E), (r"[íi]", "и"), (r"[óo]", "о"), (r"[úu]", "у"), (r"à", "а"), (r"è", "е"), (r"ò", "о"),
    (r"b", "б"), (r"d", "д"), (r"f", "ф"), (r"g", "г"), (r"k", "к"), (r"l", "л"), (r"m", "м"), (r"n", "н"), (r"p", "п"),
    (r"r", "р"), (r"s", "с"), (r"t", "т"),
])

# Portuguese
PT = _c([
    (r"ão", "ан"), (r"ã", "ан"), (r"õ", "он"), (r"lh", "ль"), (r"nh", "нь"), (r"ch", "ш"), (r"(?<=[bcdfghjklmnpqrstvwxz])i(?=[aeou])", ""), (r"qu(?=[eiéíê])", "к"), (r"gu(?=[eiéíê])", "г"),
    (r"g(?=[eiéíê])", "ж"), (r"c(?=[eiéíê])", "с"), (r"ç", "с"), (r"c", "к"), (r"j", "ж"), (r"x", "ш"), (r"h", ""), (r"z", "з"),
    (r"(?<=[aeiouáéíóúâêô])s(?=[aeiouáéíóúâêô])", "з"), (r"ss", "сс"), (r"w", "в"), (r"y", "и"), (r"q", "к"),
    (r"(?<=[aeo])i(?![aeiou])", "й"),
    (r"[áâàa]", "а"), (r"[éêe]", E), (r"[íi]", "и"), (r"[óôo]", "о"), (r"[úu]", "у"),
    (r"b", "б"), (r"d", "д"), (r"f", "ф"), (r"g", "г"), (r"k", "к"), (r"l", "л"), (r"m", "м"), (r"n", "н"), (r"p", "п"),
    (r"r", "р"), (r"s", "с"), (r"t", "т"), (r"v", "в"),
])

# Italian
IT = _c([
    (r"sci(?=[aouàòù])", "ш"), (r"sc(?=[eiì])", "ш"), (r"ch", "к"), (r"gh", "г"), (r"gli", "ль"), (r"gn", "нь"),
    (r"ci(?=[aouàòù])", "ч"), (r"c(?=[eiì])", "ч"), (r"gi(?=[aouàòù])", "дж"), (r"g(?=[eiì])", "дж"), (r"qu", "кв"), (r"zz", "цц"),
    (r"z", "ц"), (r"c", "к"), (r"h", ""), (r"j", "й"), (r"w", "в"), (r"x", "кс"), (r"y", "и"), (r"q", "к"),
    (r"(?<=[aeo])i(?![aeiou])", "й"),
    (r"[àa]", "а"), (r"[èée]", E), (r"[ìi]", "и"), (r"[òóo]", "о"), (r"[ùu]", "у"),
    (r"b", "б"), (r"d", "д"), (r"f", "ф"), (r"g", "г"), (r"k", "к"), (r"l", "л"), (r"m", "м"), (r"n", "н"), (r"p", "п"),
    (r"r", "р"), (r"s", "с"), (r"t", "т"), (r"v", "в"),
])

# Turkish, Azeri, Uyghur-Latin
TR = _c([
    (r"ç", "ч"), (r"ş", "ш"), (r"ğ", "г"), (r"ı", "ы"), (r"ö", "ё"), (r"ü", "ю"), (r"sh", "ш"), (r"ch", "ч"), (r"kh", "х"),
    (r"zh", "ж"), (r"gh", "г"), (r"c", "дж"), (r"j", "ж"), (r"h", "х"), (r"y", "й"), (r"q", "к"), (r"x", "х"), (r"w", "в"),
    (r"a", "а"), (r"b", "б"), (r"d", "д"), (r"e", E), (r"f", "ф"), (r"g", "г"), (r"i", "и"), (r"k", "к"), (r"l", "л"),
    (r"m", "м"), (r"n", "н"), (r"o", "о"), (r"p", "п"), (r"r", "р"), (r"s", "с"), (r"t", "т"), (r"u", "у"), (r"v", "в"),
    (r"z", "з"), (r"â", "а"), (r"[’'`]", ""),
])

# Estonian, Finnish, Latvian, Lithuanian
ET = _c([
    (r"š", "ш"), (r"ž", "ж"), (r"č", "ч"), (r"õ", "ы"), (r"ä", "э"), (r"ö", "ё"), (r"ü", "ю"), (r"ė", "е"), (r"ę", "е"), (r"ą", "а"),
    (r"į", "и"), (r"ų", "у"), (r"ū", "у"), (r"ā", "а"), (r"ē", "е"), (r"ī", "и"), (r"ķ", "кь"), (r"ļ", "ль"), (r"ņ", "нь"),
    (r"ģ", "дь"), (r"ch", "х"), (r"sh", "ш"), (r"j", "й"), (r"y", "ю"), (r"c", "ц"), (r"w", "в"), (r"x", "кс"), (r"q", "к"),
    (r"a", "а"), (r"b", "б"), (r"d", "д"), (r"e", E), (r"f", "ф"), (r"g", "г"), (r"h", "х"), (r"i", "и"), (r"k", "к"),
    (r"l", "л"), (r"m", "м"), (r"n", "н"), (r"o", "о"), (r"p", "п"), (r"r", "р"), (r"s", "с"), (r"t", "т"), (r"u", "у"),
    (r"v", "в"), (r"z", "з"),
])

# Scandinavian
ND = _c([
    (r"sj", "ш"), (r"skj", "ш"), (r"kj", "х"), (r"hj", "й"), (r"gj", "й"), (r"lj", "льй"), (r"ch", "х"), (r"ck", "к"), (r"aa", "о"),
    (r"å", "о"), (r"æ", "э"), (r"ø", "ё"), (r"ö", "ё"), (r"ä", "э"), (r"ü", "ю"), (r"ð", "д"), (r"þ", "т"), (r"y", "ю"),
    (r"j", "й"), (r"w", "в"), (r"c", "к"), (r"x", "кс"), (r"q", "к"), (r"z", "с"),
    (r"a", "а"), (r"b", "б"), (r"d", "д"), (r"e", E), (r"f", "ф"), (r"g", "г"), (r"h", "х"), (r"i", "и"), (r"k", "к"),
    (r"l", "л"), (r"m", "м"), (r"n", "н"), (r"o", "о"), (r"p", "п"), (r"r", "р"), (r"s", "с"), (r"t", "т"), (r"u", "у"),
    (r"v", "в"), (r"á", "а"), (r"é", "е"), (r"í", "и"), (r"ó", "о"), (r"ú", "у"),
])

# Arabic / Persian / Armenian / Georgian romanisations
AR = _c([
    (r"yu", "ю"), (r"ya", "я"), (r"yo", "ё"), (r"ye", "е"), (r"sh", "ш"), (r"kh", "х"), (r"gh", "г"), (r"dh", "з"), (r"th", "с"), (r"ch", "ч"), (r"zh", "ж"), (r"ts", "ц"), (r"dz", "дз"),
    (r"aa", "а"), (r"ee", "и"), (r"oo", "у"), (r"ou", "у"), (r"ij", "иж"), (r"yu", "ю"), (r"ya", "я"), (r"yo", "ё"), (r"ye", "е"), (r"yu", "ю"), (r"ya", "я"), (r"yo", "ё"), (r"ye", "е"),
    (r"j", "дж"), (r"q", "к"), (r"w", "в"), (r"x", "кс"), (r"y(?=[aeiou])", "й"), (r"y", "и"), (r"h", "х"), (r"c", "к"),
    (r"(?<=[aeiou])i(?![aeiou])", "й"),
    (r"a", "а"), (r"b", "б"), (r"d", "д"), (r"e", E), (r"f", "ф"), (r"g", "г"), (r"i", "и"), (r"k", "к"), (r"l", "л"),
    (r"m", "м"), (r"n", "н"), (r"o", "о"), (r"p", "п"), (r"r", "р"), (r"s", "с"), (r"t", "т"), (r"u", "у"), (r"v", "в"),
    (r"z", "з"), (r"[āâ]", "а"), (r"[īî]", "и"), (r"[ūû]", "у"), (r"[éē]", "е"), (r"[öó]", "о"), (r"ü", "ю"), (r"ş", "ш"), (r"ç", "ч"),
    (r"[’'`ʻʿʾ]", ""), (r"ñ", "нь"), (r"š", "ш"), (r"ž", "ж"), (r"č", "ч"),
])

# Japanese (Hepburn, Polivanov-like)
JA = _c([
    (r"shi", "си"), (r"sha", "ся"), (r"shu", "сю"), (r"sho", "сё"), (r"chi", "ти"), (r"cha", "тя"), (r"chu", "тю"), (r"cho", "тё"),
    (r"tsu", "цу"), (r"fu", "фу"), (r"ji", "дзи"), (r"ja", "дзя"), (r"ju", "дзю"), (r"jo", "дзё"), (r"ky", "кь"), (r"ny", "нь"),
    (r"y", "й"), (r"a", "а"), (r"b", "б"), (r"d", "д"), (r"e", "э"), (r"f", "ф"), (r"g", "г"), (r"h", "х"), (r"i", "и"),
    (r"k", "к"), (r"m", "м"), (r"n", "н"), (r"o", "о"), (r"p", "п"), (r"r", "р"), (r"s", "с"), (r"t", "т"), (r"u", "у"),
    (r"w", "в"), (r"z", "дз"), (r"[ōô]", "о"), (r"[ūû]", "у"),
])

# Vietnamese
VI = _c([
    (r"ngh", "нг"), (r"ng", "нг"), (r"nh", "нь"), (r"th", "т"), (r"kh", "х"), (r"ph", "ф"), (r"tr", "ч"), (r"ch", "ч"), (r"gi", "з"),
    (r"gh", "г"), (r"qu", "куа"), (r"[đ]", "д"), (r"d", "з"), (r"x", "с"), (r"c", "к"), (r"y", "и"), (r"q", "к"), (r"j", "дж"),
    (r"[àáảãạăằắẳẵặâầấẩẫậ]|a", "а"), (r"[èéẻẽẹêềếểễệ]|e", "е"), (r"[ìíỉĩị]|i", "и"), (r"[òóỏõọôồốổỗộơờớởỡợ]|o", "о"),
    (r"[ùúủũụưừứửữự]|u", "у"), (r"[ỳýỷỹỵ]", "и"),
    (r"b", "б"), (r"f", "ф"), (r"g", "г"), (r"h", "х"), (r"k", "к"), (r"l", "л"), (r"m", "м"), (r"n", "н"), (r"p", "п"),
    (r"r", "р"), (r"s", "с"), (r"t", "т"), (r"v", "в"), (r"w", "в"), (r"z", "з"),
])

# Indonesian / Malay / Philippine
ID = _c([
    (r"yu", "ю"), (r"ya", "я"), (r"ny", "нь"), (r"ng", "нг"), (r"sy", "ш"), (r"kh", "х"), (r"ch", "ч"), (r"sh", "ш"), (r"th", "т"), (r"c", "ч"), (r"j", "дж"),
    (r"y", "й"), (r"q", "к"), (r"x", "кс"), (r"w", "в"),
    (r"a", "а"), (r"b", "б"), (r"d", "д"), (r"e", "е"), (r"f", "ф"), (r"g", "г"), (r"h", "х"), (r"i", "и"), (r"k", "к"),
    (r"l", "л"), (r"m", "м"), (r"n", "н"), (r"o", "о"), (r"p", "п"), (r"r", "р"), (r"s", "с"), (r"t", "т"), (r"u", "у"),
    (r"v", "в"), (r"z", "з"),
])

# ---- Chinese pinyin (Palladius) ----
PY_INIT = {"b": "б", "p": "п", "m": "м", "f": "ф", "d": "д", "t": "т", "n": "н", "l": "л", "g": "г", "k": "к", "h": "х",
           "j": "цз", "q": "ц", "x": "с", "zh": "чж", "ch": "ч", "sh": "ш", "r": "ж", "z": "цз", "c": "ц", "s": "с", "y": "", "w": ""}
PY_FIN = {
    "a": "а", "o": "о", "e": "э", "ai": "ай", "ei": "эй", "ao": "ао", "ou": "оу", "an": "ань", "en": "энь", "ang": "ан",
    "eng": "эн", "ong": "ун", "er": "эр", "i": "и", "ia": "я", "ie": "е", "iao": "яо", "iu": "ю", "ian": "янь", "in": "инь",
    "iang": "ян", "ing": "ин", "iong": "юн", "u": "у", "ua": "уа", "uo": "о", "uai": "уай", "ui": "уй", "uan": "уань",
    "un": "унь", "uang": "уан", "ü": "юй", "v": "юй", "üe": "юэ", "ue": "юэ", "üan": "юань", "ün": "юнь",
}
PY_FINALS = sorted(PY_FIN, key=lambda s: -len(s))
PY_INITS = sorted([i for i in PY_INIT if i], key=lambda s: -len(s))
PY_FULL = {"yi": "и", "ya": "я", "ye": "е", "yao": "яо", "you": "ю", "yan": "янь", "yin": "инь", "yang": "ян", "ying": "ин",
           "yong": "юн", "yu": "юй", "yue": "юэ", "yuan": "юань", "yun": "юнь", "wu": "у", "wa": "ва", "wo": "во", "wai": "вай",
           "wei": "вэй", "wan": "вань", "wen": "вэнь", "wang": "ван", "weng": "вэн", "zi": "цзы", "ci": "цы", "si": "сы",
           "zhi": "чжи", "chi": "чи", "shi": "ши", "ri": "жи", "ju": "цзюй", "qu": "цюй", "xu": "сюй", "jue": "цзюэ", "que": "цюэ",
           "xue": "сюэ", "juan": "цзюань", "quan": "цюань", "xuan": "сюань", "jun": "цзюнь", "qun": "цюнь", "xun": "сюнь",
           "ji": "цзи", "qi": "ци", "xi": "си", "jia": "цзя", "qia": "ця", "xia": "ся", "jie": "цзе", "qie": "це", "xie": "се",
           "jiao": "цзяо", "qiao": "цяо", "xiao": "сяо", "jiu": "цзю", "qiu": "цю", "xiu": "сю", "jian": "цзянь", "qian": "цянь",
           "xian": "сянь", "jin": "цзинь", "qin": "цинь", "xin": "синь", "jiang": "цзян", "qiang": "цян", "xiang": "сян",
           "jing": "цзин", "qing": "цин", "xing": "син", "jiong": "цзюн", "qiong": "цюн", "xiong": "сюн", "fo": "фо", "bo": "бо",
           "po": "по", "mo": "мо", "lu": "лу", "lü": "люй", "lv": "люй", "nü": "нюй", "nv": "нюй", "zhe": "чжэ", "che": "чэ",
           "she": "шэ", "re": "жэ", "ze": "цзэ", "ce": "цэ", "se": "сэ", "ou": "оу", "ao": "ао", "ai": "ай", "an": "ань",
           "en": "энь", "ang": "ан", "eng": "эн", "ei": "эй", "er": "эр", "e": "э", "o": "о", "a": "а", "dong": "дун", "tong": "тун",
           "nong": "нун", "long": "лун", "gong": "гун", "kong": "кун", "hong": "хун", "zhong": "чжун", "chong": "чун", "rong": "жун",
           "zong": "цзун", "cong": "цун", "song": "сун", "dui": "дуй", "tui": "туй", "gui": "гуй", "kui": "куй", "hui": "хуй",
           "zhui": "чжуй", "chui": "чуй", "shui": "шуй", "rui": "жуй", "zui": "цзуй", "cui": "цуй", "sui": "суй", "dun": "дунь",
           "tun": "тунь", "lun": "лунь", "gun": "гунь", "kun": "кунь", "hun": "хунь", "zhun": "чжунь", "chun": "чунь", "shun": "шунь",
           "run": "жунь", "zun": "цзунь", "cun": "цунь", "sun": "сунь", "nun": "нунь", "diu": "дю", "miu": "мю", "niu": "ню", "liu": "лю"}


def pinyin(word):
    """Palladius for a word made only of pinyin syllables; None if it does not split into syllables."""
    w = word.lower().replace("ü", "v").replace("ǖ", "v")
    out = []
    i = 0
    while i < len(w):
        found = None
        for ln in range(min(6, len(w) - i), 0, -1):
            syl = w[i:i + ln]
            r = _syl(syl)
            if r is not None:
                # prefer the longest syllable that leaves a parsable rest
                rest = w[i + ln:]
                if rest == "" or _splittable(rest):
                    found = (ln, r)
                    break
        if not found:
            return None
        out.append(found[1])
        i += found[0]
    return "".join(out)


_SPL = {}


def _splittable(rest):
    if rest in _SPL:
        return _SPL[rest]
    ok = False
    for ln in range(min(6, len(rest)), 0, -1):
        if _syl(rest[:ln]) is not None and (len(rest) == ln or _splittable(rest[ln:])):
            ok = True
            break
    _SPL[rest] = ok
    return ok


def _syl(s):
    if s in PY_FULL:
        return PY_FULL[s]
    if s in ("n", "ng", "m") :
        return None
    for ini in PY_INITS:
        if s.startswith(ini):
            fin = s[len(ini):]
            if fin in PY_FIN and fin:
                base = PY_INIT[ini]
                f = PY_FIN[fin]
                if fin == "e" and ini in ("j", "q", "x"):
                    return None
                if ini in "jqx" and fin.startswith("u") and fin in ("u", "uan", "un", "ue"):
                    f = {"u": "юй", "uan": "юань", "un": "юнь", "ue": "юэ"}[fin]
                if fin in ("i",) and ini in ("z", "c", "s"):
                    f = "ы"
                if fin == "i" and ini in ("zh", "ch", "sh", "r"):
                    f = "и"
                if fin == "uo" and ini in ("b", "p", "m", "f"):
                    return None
                if fin == "o" and ini not in ("b", "p", "m", "f"):
                    return None
                if fin == "e" and ini in ("b", "p", "m", "f"):
                    return None
                if fin in ("ong",) and ini in ("b", "p", "m", "f"):
                    return None
                return base + f
    return None


LANGS = {"gen": GEN, "ru": RU, "uk": UK, "kk": KK, "hu": HU, "pl": PL, "cs": CS, "hr": HR, "ro": RO, "de": DE, "fr": FR,
         "es": ES, "pt": PT, "it": IT, "tr": TR, "et": ET, "nd": ND, "ar": AR, "ja": JA, "vi": VI, "id": ID}


def _run(word, rules):
    out = []
    i = 0
    n = len(word)
    while i < n:
        for rx, rep in rules:
            m = rx.match(word, i)
            if m and m.end() > i:
                s = rep("".join(out), m) if callable(rep) else rep
                out.append(s)
                i = m.end()
                break
        else:
            out.append(word[i])
            i += 1
    return "".join(out)


def _post(s):
    s = re.sub(r"льй([аоуеи])", lambda m: {"а": "ля", "о": "лё", "у": "лю", "е": "ле", "и": "ли"}[m.group(1)], s)
    s = s.replace("льй", "ль")
    s = re.sub(r"^й([аую])", lambda m: {"а": "я", "у": "ю", "ю": "ю"}[m.group(1)], s)
    s = re.sub(r"^йе", "е", s)
    s = s.replace("а", "ья").replace("е", "ье").replace("о", "ьо").replace("у", "ью").replace("", "ь")
    s = s.replace("ьа", "я").replace("ьу", "ю").replace("ьо", "ё").replace("ьэ", "е").replace("ье", "е").replace("ьи", "и")
    s = s.replace("ьы", "и").replace("ьй", "й").replace("ььь", "ь").replace("ьь", "ь")
    s = re.sub(r"([жшчщцгкх])ы", lambda m: m.group(1) + ("ы" if m.group(1) in "цг" and False else "и"), s)
    s = re.sub(r"([жшчщ])ю", r"\1у", s)
    s = re.sub(r"([жшчщ])я", r"\1а", s)
    s = re.sub(r"([жшчщ])ё", r"\1о", s)
    s = re.sub(r"й([ьъ])", r"\1", s)
    s = s.replace("кс", "кс")
    s = re.sub(r"(.)\1\1+", r"\1\1", s)
    return s.replace("", "ь")


SKY = re.compile(r"(?<=[a-z])(sky|skiy|skii|ski|skoy|skoye|skaya|skie)$")


def one(word, lang):
    """One alphabetic word, lower case."""
    w = unicodedata.normalize("NFC", word.lower())
    if lang == "zh":
        r = pinyin(w)
        if r is not None:
            return r
        lang = "gen"
    if lang == "ru":
        w = SKY.sub(lambda m: {"sky": "ский", "skiy": "ский", "skii": "ский", "ski": "ский", "skoy": "ской", "skoye": "ское",
                              "skaya": "ская", "skie": "ские"}[m.group(1)], w)
        # the cyrillic tail is already done; transcribe only the rest
        m = re.search(r"[а-я]+$", w)
        if m:
            return _post(_run(w[:m.start()], RU)) + m.group(0)
    return _post(_run(w, LANGS[lang]))


def word(text, lang):
    """A name: words and separators, keeps capitals, digits and punctuation."""
    out = []
    text = unicodedata.normalize("NFC", text)
    toks = re.split(r"([^\W\d_]+)", text)
    for i, tok in enumerate(toks):
        if not tok:
            continue
        nxt = next((t for t in toks[i + 1:] if t), "")
        prv = out[-1] if out else ""
        if re.fullmatch(r"[IVXLC]+|[A-Z]{1,3}", tok) and tok not in ("The",):
            out.append(tok)
        elif len(tok) <= 2 and ((prv[-1:].isdigit()) or nxt[:1].isdigit()) and tok.isascii():
            out.append(tok)
        elif re.fullmatch(r"[^\W\d_]+", tok):
            r = one(tok, lang)
            if tok.isupper() and len(tok) > 1:
                r = r.upper()
            elif r and tok[0].isupper():
                r = r[0].upper() + r[1:]
            out.append(r)
        else:
            out.append(tok)
    return "".join(out)
