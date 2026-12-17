# -*- coding: utf-8 -*-
"""Build ui/src/i18n/places/uk.json from es.json keys.
python -I -X utf8 build.py [--write]
Inputs (this folder): countries.tsv names.tsv parts.tsv whole.tsv words.tsv kinds.tsv (all English TAB Ukrainian).
"""
import json, os, re, sys, collections, unicodedata
here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, here)
import translit as T
root = os.path.normpath(os.path.join(here, "..", "..", "..", ".."))

def table(name, cols=2):
    out = {}
    p = os.path.join(here, name)
    if not os.path.exists(p):
        return out
    for line in open(p, encoding="utf-8"):
        line = line.rstrip("\n")
        if not line.strip() or line.startswith("#"):
            continue
        f = line.split("\t")
        if len(f) != cols:
            sys.exit(f"{name}: bad line {line!r}")
        out[f[0]] = f[1]
    return out

COUNTRIES = table("countries.tsv")
NAMES = table("names.tsv")
PARTS = table("parts.tsv")
WHOLE = table("whole.tsv")
WORDS = table("words.tsv")
EXO = {}
EXO.update(NAMES); EXO.update(COUNTRIES)
WORDS_L = {k.lower(): v for k, v in WORDS.items()}

keys = list(json.load(open(os.path.join(root, "ui/src/i18n/places/es.json"), encoding="utf-8")))

HU_MARK = set("Hajdú-Bihar Csongrád-Csanád Pest Békés Borsod-Abaúj-Zemplén Bács-Kiskun Jász-Nagykun-Szolnok Fejér Tolna Somogy Heves Komárom-Esztergom Győr-Moson-Sopron Zala Vas Veszprém Baranya Nógrád Szabolcs-Szatmár-Bereg Hungary Szeged".split())
PL_MARK = set("Silesian Masovian Lublin Podlaskie Świętokrzyskie Subcarpathian Lubusz Łódź Opole Pomeranian Poland Wrocław Lesser Greater".split())
ES_MARK = set("Dpto. Ptdo. Córdoba Santiago Catamarca Punilla Ischilín Antofagasta Argentina Chile Peru Mexico Cueva Cova Granada Girona Alicante Castellón Andalusia Catalonia Valencian Balearic Canary Tierra Fuego Aires Buenos Primero Paz Laguna Rio Río Estero Justo".split())
IT_MARK = set("Lazio Sardinia Sicily Tuscany Rome Trapani Sassari Marche Lombardy Piedmont Veneto Abruzzo Apulia Italy Marsala Sardegna Campania Calabria Umbria Liguria Molise Basilicata Friuli".split())
FR_MARK = set("Grand Est Occitanie Hauts-de-France Haut-Rhin Bas-Rhin Aisne Aude Aube Moselle Normandie Bretagne Départment Department Arrondissement Hérault Gard Doubs Jura Loire Seine Marne Somme Oise Eure Orne Manche Calvados Vendée Yonne Allier France".split())
DE_MARK = set("Bayern Niedersachsen Thüringen Sachsen Sachsen-Anhalt Schwaben Niederbayern Oberbayern Oberpfalz Stadt Kreisfreie Brandenburg Hessen Rheinland-Pfalz Nordrhein-Westfalen Baden-Württemberg Mecklenburg-Vorpommern Saarland Germany Austria Niederösterreich Oberösterreich Kreis Landkreis".split())
SC_MARK = set("Zealand Jutland Funen Norway Sweden Denmark Skåne Trøndelag Hedmark Nor Södermanland Uppland Västergötland Östergötland Småland Halland Bohuslän Seeland Sjælland Fyn Lolland Falster Langeland Møn Bornholm Iceland Troms Rogaland Vestfold Østfold Akershus Oppland Hordaland Finnmark Nordland".split())
ZH_MARK = set("Xinjiang Henan Guangxi Heilongjiang Gansu Qinghai Shaanxi Shanxi Shandong Yunnan Sichuan Hebei Liaoning Jilin Hubei Hunan Fujian Guangdong Anhui Jiangsu Zhejiang Jiangxi Guizhou Hainan Ningxia Chongqing Tianjin Shanghai Tibet Beijing China".split())
SL_MARK = set("Croatia Serbia Slovenia Slovakia Czech Bohemian Moravian Bratislava Nitra Ústecký Osijek-Baranja Split-Dalmatia Vukovar-Syrmia Zadar Prešov Žilina Trnava Košice Liberec Plzeň Olomouc Zlín Vysočina Pardubice Hradec".split())
MN_MARK = set("Khövsgöl Arkhangai Bulgan Khovd Khentii Ömnögovi Sükhbaatar Töv Selenge Uvs Bayan-Ölgii Dornod Dornogovi Govi-Altai Övörkhangai Zavkhan Bayankhongor Orkhon Dundgovi Govisümber Darkhan-Uul Mongolia".split())

def words_of(k):
    return set(re.findall(r"[^\s(),;/]+", k))

def guess(key):
    w = words_of(key)
    if re.search(r"[őű]", key) or w & HU_MARK: return "hu"
    if re.search(r"[łąęśćźżń]", key) or (w & PL_MARK and not w & SL_MARK): return "pl"
    if w & ZH_MARK: return "zh"
    if w & MN_MARK: return "mn"
    if re.search(r"[řěůňťď]", key) or w & SL_MARK or re.search(r"[čšž]", key): return "sl"
    if w & DE_MARK or re.search(r"[ß]", key): return "de"
    if re.search(r"[øåæ]", key) or w & SC_MARK: return "sc"
    if re.search(r"[ñ]", key) or w & ES_MARK: return "es"
    if w & IT_MARK: return "it"
    if w & FR_MARK or re.search(r"[çœèêàâîôû]", key): return "fr"
    if re.search(r"[öü]", key): return "de"
    return "en"

CARD = {"Northern": "Північн", "Southern": "Південн", "Eastern": "Східн", "Western": "Західн", "Central": "Центральн",
        "North": "Північн", "South": "Південн", "East": "Східн", "West": "Західн", "Northeast": "Північно-східн", "Northwest": "Північно-західн",
        "Southeast": "Південно-східн", "Southwest": "Південно-західн", "Northeastern": "Північно-східн", "Northwestern": "Північно-західн",
        "Southeastern": "Південно-східн", "Southwestern": "Південно-західн", "Upper": "Верхн", "Lower": "Нижн", "Middle": "Середн", "Inner": "Внутрішн",
        "Outer": "Зовнішн", "Greater": "Велик", "Lesser": "Мал", "Great": "Велик", "Little": "Мал", "Old": "Стар", "New": "Нов"}

def gender(n):
    last = n.split()[-1] if n else n
    l = last.lower()
    if re.search(r"(а|я)$", l): return "f"
    if re.search(r"(о|е|є)$", l) and not re.search(r"(ськ|цьк)", l): return "n"
    if l.endswith("ия") or l.endswith("ії"): return "f"
    return "m"

def card_adj(c, n):
    stem = CARD[c]
    if stem in ("Центральн",):
        pass
    g = gender(n)
    end = {"m": "ий", "f": "а", "n": "е"}[g]
    if stem in ("Велик", "Мал", "Стар", "Нов", "Верхн", "Нижн", "Середн", "Внутрішн", "Зовнішн"):
        end = {"m": "ій" if stem in ("Верхн", "Нижн", "Середн", "Внутрішн", "Зовнішн") else "ий", "f": "я" if stem in ("Верхн", "Нижн", "Середн", "Внутрішн", "Зовнішн") else "а",
               "n": "є" if stem in ("Верхн", "Нижн", "Середн", "Внутрішн", "Зовнішн") else "е"}[g]
    return stem + end

def adj_from(n, g):
    """Adjective of a place name in uk: Харків -> Харківськ(ий/а/е); None when not derivable."""
    if not n or " " in n.strip():
        return None
    if re.search(r"(ський|цький|зький)$", n):
        return {"m": n, "f": n[:-2] + "а", "n": n[:-2] + "е"}[g]
    if re.search(r"(ська|цька|зька)$", n):
        return {"m": n[:-1] + "ий", "f": n, "n": n[:-1] + "е"}[g]
    base = None
    if re.search(r"(ськ|цьк)$", n):
        base = n
    elif re.search(r"ів$|їв$", n):
        base = n + "ськ"
    elif re.search(r"[аяіиеоєу]$", n) and not n.endswith("ий"):
        base = n[:-1] + "ськ"
        if re.search(r"[кгх]$", n[:-1]):
            base = n[:-2] + {"к": "ц", "г": "з", "х": "с"}[n[-2]] + "ьк"
    elif n.endswith("ь"):
        base = n[:-1] + "ськ"
    elif re.search(r"[кгх]$", n):
        base = n[:-1] + {"к": "ц", "г": "з", "х": "с"}[n[-1]] + "ьк"
    elif re.search(r"[бвджзйлмнпрстфцчшщ]$", n):
        base = n + "ськ"
    if base is None:
        return None
    return base + {"m": "ий", "f": "а", "n": "е"}[g]

# kinds: (English suffix, kind id)
SUFFIX_KINDS = [
    ("Autonomous Region", "autreg"), ("Autonomous Prefecture", "автономна префектура {n}"), ("Autonomous County", "автономний повіт {n}"),
    ("Autonomous Okrug", "автономний округ {n}"), ("Autonomous Oblast", "автономна область {n}"), ("Autonomous Republic", "Автономна Республіка {n}"),
    ("Republic of", "Республіка {n}"), ("Republic", "Республіка {n}"), ("Regional Unit", "периферійна одиниця {n}"), ("Municipal District", "муніципальний район {n}"),
    ("City Municipality", "міський муніципалітет {n}"), ("city Municipality", "міський муніципалітет {n}"), ("district District", "район {n}"),
    ("County", "county"), ("county", "county"), ("Region", "region"), ("region", "region"), ("District", "district"), ("district", "district"),
    ("Province", "province"), ("province", "province"), ("Municipality", "муніципалітет {n}"), ("Muncipality", "муніципалітет {n}"), ("municipality", "муніципалітет {n}"),
    ("Regency", "округ {n}"), ("Oblast", "oblast"), ("oblast", "oblast"), ("Krai", "krai"), ("Raion", "district"), ("Rayon", "district"),
    ("Department", "департамент {n}"), ("Dpto.", "департамент {n}"), ("Ptdo.", "партідо {n}"), ("Arrondissement", "округ {n}"), ("Prefecture", "префектура {n}"),
    ("Governorate", "мухафаза {n}"), ("Ulus", "улус {n}"), ("Village", "село {n}"), ("village", "село {n}"), ("town", "місто {n}"), ("Town", "місто {n}"),
    ("City", "місто {n}"), ("city", "місто {n}"), ("commune", "комуна {n}"), ("Commune", "комуна {n}"), ("parish", "парафія {n}"), ("Parish", "парафія {n}"),
    ("State", "штат {n}"), ("Islands", "острови {n}"), ("Island", "острів {n}"), ("island", "острів {n}"), ("Rock Shelter", "навіс {n}"), ("Rockshelter", "навіс {n}"),
    ("rock shelter", "навіс {n}"), ("rockshelter", "навіс {n}"), ("Shell Midden", "раковинна купа {n}"), ("shell midden", "раковинна купа {n}"), ("Midden", "купа {n}"),
    ("Caves", "печери {n}"), ("Cave", "печера {n}"), ("cave", "печера {n}"), ("Cavern", "печера {n}"), ("River", "річка {n}"), ("river", "річка {n}"), ("Lake", "озеро {n}"),
    ("Valley", "долина {n}"), ("valley", "долина {n}"), ("Bay", "затока {n}"), ("Hills", "пагорби {n}"), ("Hill", "пагорб {n}"), ("Mountains", "гори {n}"),
    ("Mountain", "гора {n}"), ("mountain", "гора {n}"), ("Peninsula", "півострів {n}"), ("peninsula", "півострів {n}"), ("Plain", "рівнина {n}"), ("Plateau", "плато {n}"),
    ("Desert", "пустеля {n}"), ("Coast", "узбережжя {n}"), ("coast", "узбережжя {n}"), ("Basin", "басейн {n}"), ("basin", "басейн {n}"), ("Site", "пам’ятка {n}"),
    ("site", "пам’ятка {n}"), ("Cemetery", "кладовище {n}"), ("cemetery", "кладовище {n}"), ("Necropolis", "некрополь {n}"), ("necropolis", "некрополь {n}"),
    ("Quarry", "кар’єр {n}"), ("quarry", "кар’єр {n}"), ("Settlement", "поселення {n}"), ("settlement", "поселення {n}"), ("Hillfort", "городище {n}"),
    ("hillfort", "городище {n}"), ("Reservoir", "водосховище {n}"), ("National Park", "національний парк {n}"), ("Nature Reserve", "природний заповідник {n}"),
    ("Burial Ground", "могильник {n}"), ("Tomb", "гробниця {n}"), ("tomb", "гробниця {n}"), ("Barrow", "курган {n}"), ("Shell Mound", "раковинний насип {n}"),
    ("Mounds", "кургани {n}"), ("Cairns", "кернові кургани {n}"), ("Cairn", "керн {n}"), ("Cist", "цист {n}"), ("Mound", "насип {n}"), ("Kurgan", "курган {n}"),
    ("kurgan", "курган {n}"), ("Farm", "ферма {n}"), ("farm", "ферма {n}"), ("Church", "церква {n}"), ("Abbey", "абатство {n}"), ("Castle", "замок {n}"),
    ("Monastery", "монастир {n}"), ("Fort", "форт {n}"), ("Steppe", "степ {n}"),
]
SUFFIX_KINDS.sort(key=lambda x: -len(x[0]))
PREFIX_KINDS = [
    ("Republic of", "Республіка {n}"), ("Isle of", "острів {n}"), ("Island of", "острів {n}"), ("Province of", "провінція {n}"), ("Region of", "регіон {n}"),
    ("Lake", "озеро {n}"), ("Mount", "гора {n}"), ("Cape", "мис {n}"), ("village of", "село {n}"), ("village", "село {n}"), ("Village", "село {n}"),
    ("Vale of", "долина {n}"), ("Valley of", "долина {n}"), ("Cave of", "печера {n}"), ("Necropolis of", "некрополь {n}"), ("Gulf of", "затока {n}"),
    ("Strait of", "протока {n}"), ("Bay of", "затока {n}"), ("Abbey of", "абатство {n}"), ("Palace of", "палац {n}"), ("Church of", "церква {n}"),
    ("Ptdo.", "партідо {n}"), ("Dpto.", "департамент {n}"),
    ("cemetery", "кладовище {n}"), ("Cemetery", "кладовище {n}"), ("site", "пам’ятка {n}"), ("field", "поле {n}"), ("church", "церква {n}"), ("modern", "сучасний {n}"),
]
PREFIX_KINDS.sort(key=lambda x: -len(x[0]))

KG = set("Osh Naryn Issyk-Kul Talas Jalal-Abad Batken Chuy".split())
KZ_RU_HINT = None

STOP = {"of": "", "the": "", "and": "і", "near": "поблизу", "in": "в", "on": "на", "at": "в", "from": "з"}

state = {"mode": "en", "key": ""}

def tr_word(w):
    """one word without spaces"""
    if w in WORDS: return WORDS[w]
    if w.lower() in WORDS_L:
        v = WORDS_L[w.lower()]
        return T.cap(v) if w[:1].isupper() and not v[:1].isupper() else v
    if re.fullmatch(r"[\d\W_]+", w): return w
    mode = state["mode"]
    if "-" in w and not re.fullmatch(r"[\W\d]*", w):
        pieces = re.split(r"(-)", w)
        HY = {"of": "оф", "the": "зе", "on": "он", "upon": "апон", "sur": "сюр", "en": "ан", "et": "е", "in": "ін", "le": "ле", "la": "ла", "de": "де", "les": "ле", "aux": "о", "sous": "су", "lès": "ле", "an": "ан", "am": "ам", "der": "дер", "im": "ім", "ob": "об", "bei": "бай", "y": "і", "e": "е", "do": "ду", "da": "да", "del": "дель", "dos": "душ"}
        return "".join((HY.get(x.lower()) or tr_word(x)) if x != "-" and x else x for x in pieces)
    # words from exonym table
    if w in EXO: return EXO[w]
    wmode = mode
    if mode == "mn":
        wmode = "en"
    # per-word language override by characters
    if re.search(r"[őű]", w): wmode = "hu"
    elif re.search(r"[łąęśćźżń]", w): wmode = "pl"
    elif re.search(r"[řěůňťď]", w): wmode = "sl"
    elif re.search(r"[čšž]", w) and wmode in ("en", "mn"): wmode = "sl"
    elif re.search(r"[øåæ]", w): wmode = "sc"
    elif re.search(r"ñ", w) and wmode == "en": wmode = "es"
    elif re.search(r"[çœ]", w) and wmode == "en": wmode = "fr"
    r = T.translit_word(w, "en" if mode == "mn" else wmode)
    if mode == "mn":
        r = T.translit_word(w.replace("ö", "e").replace("ü", "u"), "en")
    return r

def tr_words(s):
    """sequence of words"""
    toks = s.split()
    out = []
    for t in toks:
        v = tr_word(t)
        if v != "": out.append(v)
    return " ".join(out)

def name_tr(n):
    n = n.strip()
    if not n: return n
    if n in PARTS: return PARTS[n]
    if n in EXO: return EXO[n]
    mk = re.match(r"^(.+)-Kreisfreie Stadt$", n)
    if mk: return "міський округ " + name_tr(mk.group(1))
    ml2 = re.match(r"^(.+)-Landkreis$", n)
    if ml2: return "земельний округ " + name_tr(ml2.group(1))
    ml = re.match(r"^(northern|southern|eastern|western|northeastern|northwestern|southeastern|southwestern|north|south|east|west|central)\s+(.+)$", n)
    if ml and ml.group(2) in EXO:
        r = EXO[ml.group(2)]
        a = card_adj(ml.group(1).capitalize(), r)
        return a.lower() + " " + r
    # cardinal + name
    m = re.match(r"^(Northern|Southern|Eastern|Western|Central|Northeast|Northwest|Southeast|Southwest|Northeastern|Northwestern|Southeastern|Southwestern|North|South|East|West|Upper|Lower|Middle|Inner|Outer|Greater|Lesser|Great|Little|Old|New)\s+(.+)$", n)
    if m and m.group(2) in EXO:
        r = EXO[m.group(2)]
        return card_adj(m.group(1), r) + " " + r
    if m and m.group(1) in ("Northern", "Southern", "Eastern", "Western", "Central", "North", "South", "East", "West", "Upper", "Lower", "Middle") and len(m.group(2).split()) <= 2 and m.group(2)[0].isupper():
        r = name_tr(m.group(2))
        return card_adj(m.group(1), r) + " " + r
    return tr_words(n)

def S(x): return set(x.split("|"))
CNT_UK = S("Antrim|Carlow|Cavan|Clare|Down|Dublin|Durham|Galway|Kilkenny|Leitrim|Limerick|Mayo|Meath|Roscommon|Kerry|Cork|Donegal|Kildare|Laois|Longford|Louth|Monaghan|Offaly|Sligo|Tipperary|Waterford|Westmeath|Wexford|Wicklow|Armagh|Fermanagh|Londonderry|Tyrone")
CNT_HR = S("Brod-Posavina|Dubrovnik-Neretva|Karlovac|Lika-Senj|Osijek-Baranja|Primorje-Gorski Kotar|Požega-Slavonia|Split-Dalmatia|Varaždin|Vukovar-Srijem|Vukovar-Syrmia|Zadar|Zagreb|Šibenik-Knin|Istria|Sisak-Moslavina|Bjelovar-Bilogora|Koprivnica-Križevci|Krapina-Zagorje|Međimurje|Virovitica-Podravina")
CNT_POVIT = S("Harju|Ida-Viru|Jõgeva|Lääne-Viru|Pärnu|Saare|Tartu|Viljandi|Võru|Valga|Rapla|Põlva|Hiiu|Järva|Lääne|Kaunas|Marijampole|Panevezys|Vilnius|Alytus|Klaipeda|Šiauliai|Alba|Bacău|Botoșani|Buzău|Caraș-Severin|Cluj|Călărași|Dolj|Giurgiu|Gorj|Mehedinți|Mureș|Olt|Prahova|Vâlcea|Mogilno|Aleksandrów|Pisz")
CNT_OBL = S("Durrës|Elbasan|Kukës|Korçë")
CNT_OKRUG = S("Busia|Homa Bay|Kilifi|Kisumu|Laikipia|Marsabit|Nakuru|Narok|Nyandarua|Calaveras|Los Angeles")
CNT_IR = S("Amlash|Kangavar|Naqadeh|Pol-e Dokhtar")
CNT_LEN = S("Gotland|Skåne|Västra Götaland")
REG_OBL = S("Abay|Akmola|Almaty|Atyrau|East Kazakhstan|Jambyl|Jetisu|Karaganda|Kostanay|Pavlodar|South Kazakhstan|Turkistan|Aqtöbe|Mangystau|Ivanovo|Kharkiv|Rostov|Samara|Belogorsk|Buchach|Issyk-Kul|Naryn|Chüy|Sughd|Khatlon|Bukhara|Ferghana|Surxondaryo|Mary|Vidzeme|Kvemo Kartli")
REG_KRAI = S("Krasnodar|Ústecký|Central Bohemian|South Moravian|Hradec Králové|Pardubice|Plzeň|Olomouc|Košice|Nitra|Prešov|Trenčín|Žilina|Bratislava")
REG_OKRUG = S("Aletai|Bayinguoleng|Changji|Hetian|Tacheng|Yili")

ADJ_STEM = {"Запоріжжя": "Запорізьк", "Москва": "Московськ", "Вологда": "Вологодськ", "Тула": "Тульськ", "Кемерово": "Кемеровськ", "Дніпро": "Дніпровськ",
            "Одеса": "Одеськ", "Київ": "Київськ", "Рязань": "Рязанськ", "Нижній Новгород": "Нижньогородськ", "Чернігів": "Чернігівськ", "Прага": "Празьк",
            "Вінниця": "Вінницьк", "Полтава": "Полтавськ", "Самара": "Самарськ", "Іваново": "Іванівськ", "Пенза": "Пензенськ", "Курган": "Курганськ",
            "Білгород": "Білгородськ", "Бєлгород": "Білгородськ", "Калуга": "Калузьк", "Тверь": "Тверськ", "Твер": "Тверськ", "Липецьк": "Липецьк"}
CARD_ONLY = {"Northern": "Північн", "Southern": "Південн", "Eastern": "Східн", "Western": "Західн", "Central": "Центральн", "Northeastern": "Північно-східн",
             "Northwestern": "Північно-західн", "Southeastern": "Південно-східн", "Southwestern": "Південно-західн", "Capital": "Столичн", "Flemish": "Фламандськ",
             "Middle": "Середн"}
NOUN_GENDER = {"регіон": "m", "район": "m", "провінція": "f", "округ": "m", "поселення": "n", "узбережжя": "n", "мухафаза": "f", "департамент": "m", "муніципалітет": "m", "графство": "n"}
JP_COUNTY = S("Rebun")

def card_only_form(adjstem, noun):
    g = NOUN_GENDER.get(noun, "m")
    return adjstem + {"m": "ий", "f": "а", "n": "е"}[g] + " " + noun

def apply_kind(kind, n_en, key_mode):
    n = name_tr(n_en)
    ne = n_en.strip()
    if ne in CARD_ONLY:
        noun = {"county": "графство", "region": "регіон", "district": "район", "province": "провінція", "oblast": "область", "krai": "край"}.get(kind)
        if noun is None and "{n}" in kind:
            noun = kind.replace("{n}", "").strip()
        if noun in ("область",): return card_only_form(CARD_ONLY[ne], noun) if False else CARD_ONLY[ne] + "а область"
        if noun == "край": return CARD_ONLY[ne] + "ий край"
        if noun and " " not in noun:
            return card_only_form(CARD_ONLY[ne], noun)
        if noun: 
            return CARD_ONLY[ne] + "ий " + noun if False else card_only_form(CARD_ONLY[ne], noun.split()[-1]) if False else CARD_ONLY[ne] + "ий " + noun
    if kind in ("district", "oblast", "krai") and n in ADJ_STEM:
        st = ADJ_STEM[n]
        if kind == "district": return st + "ий район"
        if kind == "oblast": return st + "а область"
        if kind == "krai": return st + "ий край"
    if kind == "county" and ne in JP_COUNTY: return "повіт " + n
    if kind == "county":
        if ne in CNT_HR: return "жупанія " + n
        if ne in CNT_POVIT or key_mode in ("pl", "zh"): return "повіт " + n
        if ne in CNT_OBL: return "область " + n
        if ne in CNT_OKRUG: return "округ " + n
        if ne in CNT_IR: return "шахрестан " + n
        if ne in CNT_LEN: return "лен " + n
        if key_mode == "hu": return "комітат " + n
        return "графство " + n
    if kind == "region":
        if ne in REG_OBL:
            a = adj_from(n, "f")
            if a: return a + " область"
        if ne in REG_KRAI:
            a = adj_from(n, "m")
            if a: return a + " край"
        if ne in REG_OKRUG: return "округ " + n
        return "регіон " + n
    if kind == "district":
        a = adj_from(n, "m") if re.search(r"(ський|цький|ськ|цьк|ів|їв|ий)$", n) else None
        if a: return a + " район"
        if key_mode == "mn": return "район " + n
        return "район " + n
    if kind == "province":
        if key_mode == "mn": return "аймак " + n
        if n_en.strip() in KG:
            a = adj_from(n, "f"); 
            if a: return a + " область"
        return "провінція " + n
    if kind == "oblast":
        a = adj_from(n, "f")
        return a + " область" if a else "область " + n
    if kind == "krai":
        a = adj_from(n, "m")
        return a + " край" if a else "край " + n
    if kind.startswith(("муніципалітет ", "улус ", "мухафаза ")) and re.search(r"(ський|цький|ний|вий|ий)$", n):
        noun = kind.split(" ")[0]
        if noun == "мухафаза": return kind.replace("{n}", n)
        return n + " " + noun
    return kind.replace("{n}", n)

def tr_part(p, key_mode):
    s = p.strip()
    if not s: return p
    lead = p[:len(p) - len(p.lstrip())]
    trail = p[len(p.rstrip()):]
    r = tr_part_core(s, key_mode)
    return lead + r + trail

def tr_part_core(s, key_mode):
    if s in PARTS: return PARTS[s]
    if s in EXO: return EXO[s]
    # slash-joined parts
    if "/" in s and " / " not in s:
        segs = s.split("/")
        return "/".join(tr_part(x, key_mode) if x.strip() else x for x in segs)
    if " / " in s:
        return " / ".join(tr_part(x, key_mode) for x in s.split(" / "))
    for suf, kind in SUFFIX_KINDS:
        if s.endswith(" " + suf) and len(s) > len(suf) + 1 and not re.search(r" (near|of|on|in|at|from|to|and|or) |^\d", s[: -len(suf)]):
            return apply_kind(kind, s[: -len(suf) - 1], key_mode)
    for pre, kind in PREFIX_KINDS:
        if s.startswith(pre + " ") and len(s) > len(pre) + 1:
            return kind.replace("{n}", name_tr(s[len(pre) + 1:]))
    return name_tr(s)

def tr_key(key):
    if key in WHOLE: return WHOLE[key]
    key = unicodedata.normalize("NFC", key)
    state["mode"] = guess(key)
    mode = state["mode"]
    pieces = re.split(r"([(),;])", key)
    out = []
    for i, p in enumerate(pieces):
        if p in ("(", ")", ",", ";") or not p.strip():
            out.append(p)
        else:
            if p.strip().lower() == "unknown":
                out.append(p)  # stays; interface leaves it out
            else:
                out.append(tr_part(p, mode))
    r = "".join(out)
    return r[:1].upper() + r[1:] if re.match(r"[а-яіїєґ]", r[:1]) else r

def main():
    res = {}
    for k in keys:
        res[k] = tr_key(k)
    if "--write" in sys.argv:
        with open(os.path.join(root, "ui/src/i18n/places/uk.json"), "w", encoding="utf-8", newline="\n") as f:
            f.write("{\n" + ",\n".join(json.dumps(k, ensure_ascii=False) + ": " + json.dumps(v, ensure_ascii=False) for k, v in res.items()) + "\n}\n")
    json.dump(res, open(os.path.join(here, "draft.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=0)
    return res

if __name__ == "__main__":
    r = main()
    print(len(r))
