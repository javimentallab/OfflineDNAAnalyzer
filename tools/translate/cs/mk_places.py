"""Czech names of the AADR places: generic words translated by rule, well-known names by exonym table.
The proper names that have no entry stay as the AADR writes them (Latin script)."""
import json, re, os
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(here, '..', '..', '..'))
es = json.load(open(os.path.join(root, 'ui/src/i18n/places/es.json'), encoding='utf8'))

EXO = {
    'England': 'Anglie', 'Scotland': 'Skotsko', 'Wales': 'Wales', 'Ireland': 'Irsko', 'Northern Ireland': 'Severní Irsko',
    'Zealand': 'Sjælland', 'Zealand Region': 'region Sjælland', 'Jutland': 'Jutsko', 'Jutland Region': 'region Jutsko', 'Funen': 'Fyn',
    'Funen Region': 'region Fyn', 'Langeland Region': 'region Langeland', 'Andalusia': 'Andalusie', 'Sardinia': 'Sardinie',
    'South Sardinia': 'Jižní Sardinie', 'Sicily': 'Sicílie', 'Catalonia': 'Katalánsko', 'Rome': 'Řím', 'Lazio': 'Lazio',
    'Tuscany': 'Toskánsko', 'Marche': 'Marche', 'Bayern': 'Bavorsko', 'Niederbayern': 'Dolní Bavorsko', 'Schwaben': 'Švábsko',
    'Niedersachsen': 'Dolní Sasko', 'Saxony-Anhalt': 'Sasko-Anhaltsko', 'Prague': 'Praha', 'Prague Region': 'hlavní město Praha',
    'Prague District': 'okres Praha', 'Central Bohemian Region': 'Středočeský kraj', 'Ústecký Region': 'Ústecký kraj',
    'Valencian Community': 'Valencijské společenství', 'Balearic Islands': 'Baleárské ostrovy', 'Canary Islands': 'Kanárské ostrovy',
    'Canary Islands Islands': 'Kanárské ostrovy', 'Basque Country': 'Baskicko', 'Tierra del Fuego': 'Ohňová země',
    'Inner Mongolia': 'Vnitřní Mongolsko', 'Tibet': 'Tibet', 'Xinjiang': 'Sin-ťiang', 'Guangxi': 'Kuang-si', 'Henan': 'Che-nan',
    'China': 'Čína', 'Pakistan': 'Pákistán', 'Russia': 'Rusko', 'Poland': 'Polsko', 'Norway': 'Norsko', 'Sweden': 'Švédsko',
    'Denmark': 'Dánsko', 'Germany': 'Německo', 'France': 'Francie', 'Italy': 'Itálie', 'Spain': 'Španělsko', 'Portugal': 'Portugalsko',
    'Hungary': 'Maďarsko', 'Croatia': 'Chorvatsko', 'Serbia': 'Srbsko', 'Bulgaria': 'Bulharsko', 'Romania': 'Rumunsko',
    'Ukraine': 'Ukrajina', 'Kazakhstan': 'Kazachstán', 'Mongolia': 'Mongolsko', 'Greece': 'Řecko', 'Turkey': 'Turecko',
    'Egypt': 'Egypt', 'Iran': 'Írán', 'Israel': 'Izrael', 'Lebanon': 'Libanon', 'Jordan': 'Jordánsko', 'Georgia': 'Gruzie',
    'Armenia': 'Arménie', 'Estonia': 'Estonsko', 'Latvia': 'Lotyšsko', 'Lithuania': 'Litva', 'Finland': 'Finsko',
    'Netherlands': 'Nizozemsko', 'Belgium': 'Belgie', 'Switzerland': 'Švýcarsko', 'Austria': 'Rakousko', 'Slovakia': 'Slovensko',
    'Slovenia': 'Slovinsko', 'Czechia': 'Česko', 'Czech Republic': 'Česko', 'Unknown': 'neznámé', 'modern': 'dnešní',
    'Forest-steppe': 'Lesostep', 'Orkney': 'Orkneje', 'Sussex': 'Sussex', 'Greater Poland Province': 'Velkopolské vojvodství',
    'Lesser Poland Province': 'Malopolské vojvodství', 'Lower Silesian Province': 'Dolnoslezské vojvodství',
    'Kuyavian-Pomeranian Province': 'Kujavsko-pomořanské vojvodství', 'Lublin Province': 'Lublinské vojvodství',
    'Świętokrzyskie Province': 'Svatokřížské vojvodství', 'Siversky Donets basin': 'povodí Severního Donce',
    'Doggerland': 'Doggerland', 'Hauts-de-France Region': 'region Hauts-de-France', 'Grand Est Region': 'region Grand Est',
    'Occitanie Region': 'region Occitanie', 'Central Norway/ Trøndelag': 'Střední Norsko / Trøndelag',
    'Khakassia Republic of': 'Republika Chakasie', 'Kalmykia Republic of': 'Republika Kalmykie', 'Tatarstan Republic of': 'Republika Tatarstán',
    'Adygea Republic of': 'Republika Adygejsko', 'Altai Republic': 'Altajská republika', 'Sakha Republic': 'Republika Sacha',
    'Altai Krai': 'Altajský kraj', 'Stavropol Krai': 'Stavropolský kraj', 'Krasnoyarsk Krai': 'Krasnojarský kraj',
    'Krasnodar Krai': 'Krasnodarský kraj', 'Zabaykalsky Krai': 'Zabajkalský kraj', 'Primorsky Krai': 'Přímořský kraj',
    'Irkutsk Oblast': 'Irkutská oblast', 'Samara Oblast': 'Samarská oblast', 'Rostov Oblast': 'Rostovská oblast',
    'Omsk Oblast': 'Omská oblast', 'Orenburg Oblast': 'Orenburská oblast', 'Chelyabinsk Oblast': 'Čeljabinská oblast',
    'Zaporizhia Oblast': 'Záporožská oblast', 'Odesa Oblast': 'Oděská oblast', 'Kharkiv': 'Charkov',
    'Swat Valley': 'údolí Swat', 'Unknown Site - Bahamas': 'neznámé místo – Bahamy', 'Panama City': 'Panama',
    'Metropolitan City of Rome': 'metropolitní město Řím', 'Northern': 'severní', 'North': 'sever', 'South': 'jih',
}
for _i in range(1, 23):
    EXO['Prague-%d' % _i] = 'Praha %d' % _i
GEN = [  # (suffix, template)
    (' District', 'okres {}'), (' County', 'kraj {}'), (' Region', 'region {}'), (' Province', 'provincie {}'),
    (' Municipality', 'obec {}'), (' Oblast', 'oblast {}'), (' Krai', 'kraj {}'), (' Village', 'obec {}'),
    (' Department', 'departement {}'), (' Dpto.', 'dep. {}'), (' Arrondissement', 'arrondissement {}'),
    (' Republic', 'republika {}'), (' City', 'město {}'), (' Town', 'město {}'), (' Cave', 'jeskyně {}'),
    (' site', 'lokalita {}'), (' Island', 'ostrov {}'), (' Islands', 'ostrovy {}'), (' Valley', 'údolí {}'),
    (' River', 'řeka {}'), (' Mose', 'rašeliniště {}'), (' Governorate', 'guvernorát {}'), (' Prefecture', 'prefektura {}'),
    (' Canton', 'kanton {}'), (' State', 'stát {}'), (' Territory', 'území {}'), (' Settlement', 'osada {}'),
    (' Necropolis', 'nekropole {}'), (' necropolis', 'nekropole {}'), (' Governorate', 'guvernorát {}'),
]
PRE = [('Grad ', 'město {}'), ('Općina ', 'obec {}'), ('Cave of ', 'jeskyně {}'), ('Cave ', 'jeskyně {}'), ('site ', 'lokalita {}')]
WORDS = {'(Eastern Settlement)': ''}
ORD = {'Eastern Settlement': 'Východní osada', 'Western Settlement': 'Západní osada'}


def seg(s):
    t = s.strip()
    if not t:
        return s
    if t in EXO:
        out = EXO[t]
    elif t in ORD:
        out = ORD[t]
    else:
        out = None
        for suf, tpl in GEN:
            if t.endswith(suf) and len(t) > len(suf):
                out = tpl.format(t[:-len(suf)].strip()); break
        if out is None:
            for pre, tpl in PRE:
                if t.startswith(pre) and len(t) > len(pre):
                    out = tpl.format(t[len(pre):].strip()); break
        if out is None:
            out = t
    # keep the original surrounding spaces
    lead = s[:len(s) - len(s.lstrip())]
    trail = s[len(s.rstrip()):]
    return lead + out + trail


res = {}
for k in es:
    parts = re.split(r'([(),])', k)
    out = ''.join(p if p in '(),' and len(p) == 1 else seg(p) for p in parts)
    res[k] = out
changed = sum(1 for k, v in res.items() if k != v)
print(len(res), 'changed', changed)
with open(os.path.join(root, 'ui/src/i18n/places/cs.json'), 'w', encoding='utf8', newline=chr(10)) as f:
    f.write(json.dumps(res, ensure_ascii=False, indent=2) + chr(10))
