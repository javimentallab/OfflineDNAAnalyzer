"""Hand-made Russian data for translate_ru.py: generic words, language hints of the places, countries."""

HYPHEN_LOWER = {"cave", "hillfort", "cemetery"}

# English generic word -> Russian. 'слово|g' = the word and its gender (m/f/n): with a name that is an adjective
# the order is «Иркутская область»; otherwise «область Иркутск». A text with {n} is used as it is.
SUFFIX = {
    "Autonomous Region": "автономный район {n}", "Autonomous Prefecture": "автономная префектура {n}",
    "Autonomous County": "автономный уезд {n}", "Autonomous Okrug": "автономный округ {n}",
    "Autonomous Oblast": "автономная область {n}", "Autonomous Republic": "автономная республика {n}",
    "Republic of": "Республика {n}", "Republic": "Республика {n}", "Regional Unit": "периферийная единица {n}",
    "Municipal District": "муниципальный район {n}", "City Municipality": "городской муниципалитет {n}",
    "city Municipality": "городской муниципалитет {n}", "district District": "район {n}",
    "County": "округ", "county": "округ", "Region": "регион", "region": "регион", "District": "район|m", "district": "район|m",
    "Province": "провинция", "province": "провинция", "Municipality": "@muni", "Muncipality": "@muni",
    "municipality": "@muni", "Regency": "округ {n}", "Oblast": "область|f", "oblast": "область|f", "Krai": "край|m",
    "Raion": "район|m", "Rayon": "район|m", "Department": "департамент {n}", "Dpto.": "департамент {n}",
    "Arrondissement": "округ {n}", "Prefecture": "префектура {n}", "Governorate": "мухафаза {n}", "Ulus": "улус|m",
    "Village": "село {n}", "village": "деревня {n}", "town": "город {n}", "Town": "город {n}", "City": "город {n}",
    "city": "город {n}", "commune": "коммуна {n}", "Commune": "коммуна {n}", "parish": "приход {n}", "Parish": "приход {n}",
    "State": "штат {n}", "Islands": "острова {n}", "Island": "остров {n}", "island": "остров {n}",
    "Rock Shelter": "скальный навес {n}", "Rockshelter": "скальный навес {n}", "rock shelter": "скальный навес {n}",
    "rockshelter": "скальный навес {n}", "Shell Midden": "раковинная куча {n}", "shell midden": "раковинная куча {n}",
    "Midden": "кухонная куча {n}", "Caves": "пещеры {n}", "Cave": "пещера {n}", "cave": "пещера {n}", "Cavern": "пещера {n}",
    "River": "река {n}", "river": "река {n}", "Lake": "озеро {n}", "Valley": "долина {n}", "valley": "долина {n}",
    "Bay": "залив {n}", "Hills": "холмы {n}", "Hill": "холм {n}", "Mountains": "горы {n}", "Mountain": "гора {n}",
    "mountain": "гора {n}", "Peninsula": "полуостров {n}", "peninsula": "полуостров {n}", "Plain": "равнина {n}",
    "Plateau": "плато {n}", "Desert": "пустыня {n}", "Coast": "побережье {n}", "coast": "побережье {n}",
    "Basin": "бассейн {n}", "basin": "бассейн {n}", "Site": "памятник {n}", "site": "памятник {n}",
    "Cemetery": "могильник {n}", "cemetery": "могильник {n}", "Necropolis": "некрополь {n}", "necropolis": "некрополь {n}",
    "Quarry": "карьер {n}", "quarry": "карьер {n}", "Settlement": "поселение {n}", "settlement": "поселение {n}",
    "Hillfort": "городище {n}", "hillfort": "городище {n}", "Reservoir": "водохранилище {n}",
    "National Park": "национальный парк {n}", "Nature Reserve": "природный заповедник {n}",
    "Burial Ground": "могильник {n}", "Tomb": "гробница {n}", "tomb": "гробница {n}", "Barrow": "курганный могильник {n}",
    "Shell Mound": "раковинный холм {n}", "Mounds": "курганы {n}", "Cairns": "каирны {n}", "Cairn": "каирн {n}",
    "Cist": "каменный ящик {n}", "Mound": "курган {n}", "Kurgan": "курган {n}", "kurgan": "курган {n}", "Farm": "ферма {n}",
    "farm": "ферма {n}", "Church": "церковь {n}", "Abbey": "аббатство {n}", "Castle": "замок {n}",
    "Monastery": "монастырь {n}", "Fort": "форт {n}", "Steppe": "степь {n}",
}
PREFIX = {
    "Republic of": "Республика {n}", "Isle of": "остров {n}", "Island of": "остров {n}", "Province of": "провинция {n}",
    "Region of": "регион {n}", "Lake": "озеро {n}", "Mount": "гора {n}", "Cape": "мыс {n}", "village of": "деревня {n}",
    "village": "деревня {n}", "Village": "деревня {n}", "Vale of": "долина {n}", "Valley of": "долина {n}",
    "Cave of": "пещера {n}", "Necropolis of": "некрополь {n}", "Gulf of": "залив {n}", "Strait of": "пролив {n}",
    "Bay of": "залив {n}", "Abbey of": "аббатство {n}", "Palace of": "дворец {n}", "Church of": "церковь {n}",
    "cemetery": "могильник {n}", "Cemetery": "могильник {n}", "site": "памятник {n}", "field": "поле {n}",
    "church": "церковь {n}", "modern": "современный {n}", "Grad": "город {n}", "Općina": "община {n}",
    "Gmina": "гмина {n}", "Provincia de": "провинция {n}", "Ptdo. de": "партидо {n}", "Ptdo.": "партидо {n}",
    "Bashkia": "муниципалитет {n}", "Kreis": "район {n}",
}

# County: word by name (default by language of the place)
COUNTY_DEFAULT = {"hu": "комитат", "ro": "жудец", "hr": "жупания", "et": "уезд", "pl": "повят", "zh": "уезд", "gen": "графство",
                  "ar": "округ", "es": "округ", "de": "район"}
COUNTY = {}
for _n in ("Antrim Carlow Cavan Clare Down Dublin Durham Galway Kilkenny Leitrim Limerick Mayo Meath Roscommon Sligo Tipperary "
           "Cavan Louth Kerry Cork Offaly Laois Wexford Wicklow Kildare Donegal Monaghan Longford Waterford").split():
    COUNTY[_n] = "графство"
for _n in ("Calaveras", "Los Angeles", "Santa Barbara"):
    COUNTY[_n] = "округ"
for _n in ("Busia", "Homa Bay", "Kilifi", "Kisumu", "Laikipia", "Marsabit", "Nakuru", "Narok", "Nyandarua"):
    COUNTY[_n] = "округ"
for _n in ("Durrës", "Elbasan", "Korçë", "Kukës", "Shkodër", "Vlorë"):
    COUNTY[_n] = "область"
for _n in ("Gotland", "Skåne", "Västra Götaland"):
    COUNTY[_n] = "лен"
for _n in ("Amlash", "Kangavar", "Naqadeh", "Pol-e Dokhtar", "Sari", "Semirom"):
    COUNTY[_n] = "шахрестан"
for _n in ("Kaunas", "Marijampole", "Panevezys", "Vilnius"):
    COUNTY[_n] = "уезд"
for _n in ("Rebun",):
    COUNTY[_n] = "уезд"
COUNTY["Somogy County"] = "комитат"

PROVINCE_DEFAULT = {"gen": "провинция", "kk": "аймак", "pl": "воеводство", "ru": "область", "uk": "область", "es": "провинция",
                    "ar": "провинция"}
PROVINCE = {}
for _n in ("Arkhangai Bayan-Ölgii Bayankhongor Bulgan Darkhan-Uul Dornod Dundgovi Khentii Khovd Khövsgöl Selenge Sükhbaatar Töv "
           "Ulaanbaatar Uvs Zavkhan Ömnögovi Övörkhangai").split():
    PROVINCE[_n] = "аймак"
for _n in ("Dobrich", "Haskovo", "Kardzhali", "Lovech", "Pazardzhik", "Shumen", "Silistra", "Sliven", "Stara Zagora", "Varna",
           "Veliko Tarnovo", "Vratsa", "Yambol", "Tarnopil", "Aragatsotn", "Ararat", "Armavir", "Gegharkunik", "Kotayk", "Lori",
           "Shirak", "Syunik", "Tavush", "Vayots Dzor"):
    PROVINCE[_n] = "область"
for _n in ("Isfahan", "Gilan", "Golestan", "Hamadan", "Kermanshah", "Lurestan", "Mazandaran", "Semnan", "West Azerbaijan",
           "Sistan and Baluchestan"):
    PROVINCE[_n] = "остан"

REGION_DEFAULT = {"gen": "регион", "kk": "область", "cs": "край", "fr": "регион"}
REGION = {}
for _n in ("Abay Akmola Almaty Aqtöbe Atyrau Jambyl Jetisu Karaganda Kostanay Mangystau Pavlodar Turkistan Mary Bukhara Ferghana "
           "Surxondaryo Issyk-Kul Naryn Sughd Khatlon Chüy Balkan").split():
    REGION[_n] = "область"
for _n in ("Central Bohemian", "Ústecký", "South Moravian", "Hradec Králové", "Pardubice", "Plzeň", "Olomouc", "Bratislava",
           "Nitra", "Trenčín", "Žilina", "Košice", "Prešov"):
    REGION[_n] = "край"

DIRS = {  # masculine, feminine, neuter
    "north": ("Северный", "Северная", "Северное"), "south": ("Южный", "Южная", "Южное"),
    "east": ("Восточный", "Восточная", "Восточное"), "west": ("Западный", "Западная", "Западное"),
    "northeast": ("Северо-Восточный", "Северо-Восточная", "Северо-Восточное"),
    "northwest": ("Северо-Западный", "Северо-Западная", "Северо-Западное"),
    "southeast": ("Юго-Восточный", "Юго-Восточная", "Юго-Восточное"),
    "southwest": ("Юго-Западный", "Юго-Западная", "Юго-Западное"),
    "north-east": ("Северо-Восточный", "Северо-Восточная", "Северо-Восточное"),
    "north-west": ("Северо-Западный", "Северо-Западная", "Северо-Западное"),
    "south-east": ("Юго-Восточный", "Юго-Восточная", "Юго-Восточное"),
    "south-west": ("Юго-Западный", "Юго-Западная", "Юго-Западное"),
    "central": ("Центральный", "Центральная", "Центральное"),
    "northern": ("Северный", "Северная", "Северное"), "southern": ("Южный", "Южная", "Южное"),
    "eastern": ("Восточный", "Восточная", "Восточное"), "western": ("Западный", "Западная", "Западное"),
    "northeastern": ("Северо-Восточный", "Северо-Восточная", "Северо-Восточное"),
    "northwestern": ("Северо-Западный", "Северо-Западная", "Северо-Западное"),
    "southeastern": ("Юго-Восточный", "Юго-Восточная", "Юго-Восточное"),
    "southwestern": ("Юго-Западный", "Юго-Западная", "Юго-Западное"),
    "upper": ("Верхний", "Верхняя", "Верхнее"), "lower": ("Нижний", "Нижняя", "Нижнее"),
    "greater": ("Большой", "Большая", "Большое"), "lesser": ("Малый", "Малая", "Малое"),
    "middle": ("Средний", "Средняя", "Среднее"), "new": ("Новый", "Новая", "Новое"), "old": ("Старый", "Старая", "Старое"),
}
ADV = {"north": "к северу от", "south": "к югу от", "east": "к востоку от", "west": "к западу от",
       "northeast": "к северо-востоку от", "northwest": "к северо-западу от", "southeast": "к юго-востоку от",
       "southwest": "к юго-западу от", "north-east": "к северо-востоку от", "north-west": "к северо-западу от",
       "south-east": "к юго-востоку от", "south-west": "к юго-западу от", "central": "в центре",
       "northern": "к северу от", "southern": "к югу от", "eastern": "к востоку от", "western": "к западу от",
       "northeastern": "к северо-востоку от", "northwestern": "к северо-западу от", "southeastern": "к юго-востоку от",
       "southwestern": "к юго-западу от", "upper": "верхняя часть", "lower": "нижняя часть", "greater": "большая часть",
       "lesser": "малая часть", "middle": "средняя часть", "new": "новая часть", "old": "старая часть"}

# Words that tell the language of the place (matched as whole words, case-insensitive, anywhere in the text)
LANGWORDS = {
    "hu": "Hajdú-Bihar;Csongrád-Csanád;Borsod-Abaúj-Zemplén;Bács-Kiskun;Békés;Fejér;Győr-Moson-Sopron;Jász-Nagykun-Szolnok;"
          "Komárom-Esztergom;Heves;Nógrád;Pest;Somogy;Szabolcs-Szatmár-Bereg;Tolna;Vas;Veszprém;Zala;Baranya;Budapest;Szeged;"
          "Hungary;Great Plain;Transdanubian;kerület;út;Hajdúnánás;Szentes;Makó",
    "pl": "Lublin;Lower Silesian;Greater Poland;Lesser Poland;Kuyavian-Pomeranian;Świętokrzyskie;Subcarpathian;Masovian;Pomeranian;"
          "West Pomeranian;Silesian;Opole;Lubusz;Warmian-Masurian;Podlaskie;Łódź;Poland;Gmina;Kolonia;Wrocław;Kraków;Krakow",
    "cs": "Ústecký;Central Bohemian;South Bohemian;South Moravian;Moravian-Silesian;Prague;Prague-West;Prague-East;Hradec Králové;"
          "Pardubice;Plzeň;Olomouc;Zlín;Vysočina;Karlovy Vary;Liberec;Czechia;Czech Republic;Bratislava;Nitra;Trenčín;Žilina;"
          "Košice;Prešov;Slovakia;Litoměřice;Kolín;Mělník;Teplice",
    "hr": "Split-Dalmatia;Zadar;Osijek-Baranja;Vukovar-Syrmia;Vukovar-Srijem;Sisak-Moslavina;Šibenik-Knin;Zagreb;Istria;Lika-Senj;"
          "Karlovac;Varaždin;Požega-Slavonia;Primorje-Gorski Kotar;Brod-Posavina;Dubrovnik-Neretva;Srem;Sremska Mitrovica;"
          "Požarevac;Banat;Bačka;Vojvodina;Braničevo;Općina;Grad;Croatia;Serbia;Slovenia;Montenegro;Bosnia;Una-Sana",
    "ro": "Alba;Bacău;Botoșani;Buzău;Caraș-Severin;Cluj;Călărași;Dolj;Giurgiu;Gorj;Mehedinți;Mureș;Olt;Prahova;Satu Mare;Teleorman;"
          "Tulcea;Vaslui;Vâlcea;Romania;Transylvania;Wallachia;Moldova",
    "et": "Harju;Ida-Viru;Jõgeva;Lääne-Viru;Pärnu;Saare;Tartu;Valga;Viljandi;Võru;Tallinn;Estonia;Latvia;Lithuania;Vidzeme;Kaunas;"
          "Marijampole;Panevezys;Vilnius;Finland;Åland",
    "de": "Bayern;Schwaben;Niederbayern;Oberbayern;Oberpfalz;Niedersachsen;Sachsen-Anhalt;Sachsen;Thüringen;Brandenburg;"
          "Mecklenburg-Vorpommern;Weser-Ems;Kreisfreie Stadt;Augsburg-Kreisfreie Stadt;Landkreis;Saalekreis;Kyffhäuserkreis;Bern;"
          "Germany;Austria;Niederösterreich;Oberösterreich;Lower Austria;Upper Austria;Switzerland;Stadt;Noord-Holland;"
          "Zuid-Holland;Gelderland;Netherlands;Utrecht;Overijssel;Flevoland;Drenthe;Friesland;Groningen;Zeeland;Noord-Brabant;"
          "Limburg;Vlaams Gewest;Flemish Region;Hesse;Saarland;Berlin;Hamburg;Bremen;Baden-Württemberg;Rheinland-Pfalz",
    "fr": "Department;Arrondissement;Grand Est;Occitanie;Hauts-de-France;Nouvelle-Aquitaine;New Aquitaine;Bretagne;Normandie;"
          "Bourgogne-Franche-Comté;Auvergne-Rhône-Alpes;Pays de la Loire;Provence-Alpes-Côte d'Azur;Provence-Alpes-Cote d'Azur;"
          "Île-de-France;Centre-Val de Loire;Corse;France;Wallonne Gewest;Wallonia;Luxembourg;Namur;Liège;Hainaut;Brabant wallon;"
          "Walloon;Wallonie",
    "es": "Dpto.;Dpto;Argentina;Spain;Mexico;Peru;Chile;Bolivia;Cuba;Colombia;Venezuela;Ecuador;Uruguay;Paraguay;Panama;Costa Rica;"
          "Guatemala;Honduras;Nicaragua;El Salvador;Dominican Republic;Puerto Rico;Córdoba;Buenos Aires;Catamarca;Chaco;Entre Ríos;"
          "Formosa;Jujuy;Mendoza;Salta;San Luis;Santa Fe;Santiago del Estero;Tucumán;La Paz;Oruro;Ayacucho;Ancash;Apurímac;Arequipa;"
          "Cusco;Huánuco;Ica;Antofagasta;Andalusia;Catalonia;Granada;Cádiz;Málaga;Álava;Valencia;Alicante;Castellón;Girona;Barcelona;"
          "Canary Islands;Balearic Islands;Basque Country;Valencian Community;Aragon;Navarre;Madrid;Castilla;Castile;Seville;Murcia;"
          "Asturias;Cantabria;Galicia;Extremadura;La Rioja;Tierra del Fuego;Patagonia;Puerto Plata;Matanzas;Villena;Eivissa;"
          "Tenerife;Gran Canaria;La Gomera;La Palma;Lanzarote;El Hierra;Canary;Lara;Oaxaca;Yucatán;Chiapas",
    "pt": "Portugal;Brazil;Santa Catarina;São Paulo;Sao Paulo;Minas Gerais;Espírito Santo;Piauí;Bahia;Paraná;Lisbon;Alentejo;Algarve;"
          "Porto;Braga;Idanha-a-Nova;Torres Vedras;Rio Grande do Sul;Pernambuco;Ceará;Goiás;Maranhão;Pará",
    "it": "Lazio;Sardinia;Sicily;Tuscany;Marche;Rome;Trapani;Sassari;Palermo;Siena;Grosseto;Oristano;Seulo;Marsala;Lombardy;"
          "Piedmont;Veneto;Abruzzo;Apulia;Puglia;Campania;Calabria;Liguria;Umbria;Emilia-Romagna;Friuli-Venezia Giulia;Molise;"
          "Basilicata;Trentino-Alto Adige;Aosta Valley;Italy;Naples;Florence;Venice;Milan;Genoa;Syracuse;Sardegna;Bolzano;Trento",
    "tr": "Muğla;Yatağan;Şanlıurfa;Turkey;Türkiye;Anatolia;Istanbul;Ankara;Izmir;Antalya;Konya;Aydın;Denizli;Manisa;Aksaray;Mardin",
    "nd": "Trøndelag;Viken;Innlandet;Nordland;Oppland;Hedmark;Central Norway;Northern Norway;Southern Norway;Western Norway;Norway;"
          "Denmark;Zealand;Zealand Region;Jutland;Funen;Langeland;Falster;Sjælland;Aalborg;Randers;Bårse;Smørum;Sweden;Iceland;"
          "Westfjords;Skåne;Gotland;Västra Götaland;Hovedstaden;Møn;Mön;Vestland;Rogaland;Agder;Telemark;Troms;Finnmark;Oslo",
    "ru": "Oblast;Krai;Republic of;Raion;Rayon;Okrug;Ulus;Russia;Bashkortostan;Tatarstan;Altai Republic;Sakha;Khakassia;Kalmykia;"
          "Udmurtia;Dagestan;Chechen;Kabardino-Balkarian;Kabardino-Balkaria;Adygea;Tuva;Buryatia;Karelia;Ingushetia;Mordovia;"
          "Moscow;Saint Petersburg;Siberia;Belarus;Minsk;Vitebsk;Grodno;Brest;Gomel;Mogilev",
    "uk": "Ukraine;Kharkiv;Kyiv;Dnipro;Odesa;Odessa;Zaporizhia;Cherkasy;Chernihiv;Chernivtsi;Donetsk;Ivano-Frankivsk;Khmelnytskyi;"
          "Kirovohrad;Luhansk;Mykolaiv;Poltava;Ternopil;Tarnopil;Volyn;Volyns'ka;Dnieperpetrovsk;Dnipropetrovsk;Transnistria;"
          "Siversky Donets;Crimea;Kherson;Lviv;Rivne;Sumy;Vinnytsia;Zhytomyr;Zakarpattia",
    "kk": "Kazakhstan;Mongolia;Kyrgyzstan;Uzbekistan;Tajikistan;Turkmenistan;Khövsgöl;Arkhangai;Khovd;Bayan-Ölgii;Bayankhongor;"
          "Bulgan;Darkhan-Uul;Dornod;Dundgovi;Khentii;Selenge;Sükhbaatar;Töv;Ulaanbaatar;Uvs;Zavkhan;Ömnögovi;Övörkhangai;Arbulag;"
          "Abay;Akmola;Almaty;Aqtöbe;Atyrau;Jambyl;Jetisu;Karaganda;Kostanay;Mangystau;Pavlodar;Turkistan;Qarqaralı;Aqtoğay;Otyrar;"
          "Enbekshikazakh;Issyk-Kul;Naryn;Chüy;Sughd;Khatlon;Surxondaryo;Bukhara;Ferghana;Mary;Balkan;Mönkhkhairkhan;Delgerkhaan;"
          "Ekibastuz;East Kazakhstan;West Kazakhstan;South Kazakhstan;North Kazakhstan;Altai",
    "zh": "Xinjiang;Tibet;Guangxi;Qinghai;Henan;Shandong;Hechi;Baise;Yili;Aletai;Tacheng;Changji;Bayinguoleng;Kashi;Hetian;Ngari;"
          "Nyingchi;Shigatse;Nagqu;Shannan;Inner Mongolia;China;Gansu;Shaanxi;Shannxi;Hebei;Heilongjiang;Fukien;Fujian;Yunnan;"
          "Sichuan;Guizhou;Hunan;Hubei;Jiangsu;Zhejiang;Anhui;Jiangxi;Guangdong;Hainan;Liaoning;Jilin;Ningxia;Beijing;Shanxi;"
          "Lienchiang;Taiwan;Hong Kong",
    "ar": "Syria;Iraq;Iran;Jordan;Yemen;Egypt;Israel;Lebanon;Saudi Arabia;Oman;Kuwait;Qatar;Libya;Tunisia;Algeria;Morocco;Sudan;"
          "Armenia;Georgia;Azerbaijan;Pakistan;Afghanistan;India;Bangladesh;Nepal;Sri Lanka;Khyber;Swat;Himachal Pradesh;"
          "Al-Hasakah;Erbil;Duhok;Sulaimaniyah;Idlib;Beni Suef;Minya;Akhuryan;Gyulagarak;Lori;Shirak;Syunik;Kabylie;Mustang;"
          "Uttarakhand;Kenya;Uganda;Tanzania;Ethiopia;Nigeria;Senegal;Sierra Leone;Mali;Niger",
    "ja": "Japan;Chiba;Ehime;Fukuoka;Ishikawa;Okinawa;Honshu;Hokkaido;Kyushu;Shikoku;Aichi;Hokkaidō",
    "vi": "Vietnam;Thanh Hoa;Ninh Binh;Quang Ninh;Lai Châu;Thanh Hóa;Laos;Bolikhamsay;Cambodia;Thailand;Mae Hong Son",
    "id": "Indonesia;Sulawesi;Borneo;Java;Sumatra;Aceh;Nusa Tenggara;Moluccas;Malaysia;Perak;Kelantan;Philippines;Cagayan",
}
LANGWORDS = {k: [w for w in v.split(";") if w] for k, v in LANGWORDS.items()}

# Characters that give the language away when no word did
LANGCHARS = [("hu", "őű"), ("pl", "łąęśżźćń"), ("cs", "řěůďťňľĺŕ"), ("ro", "șțăâî"), ("tr", "ğşı"), ("et", "õ"),
             ("nd", "åæø"), ("de", "ß"), ("es", "ñ"), ("pt", "ãõ"), ("fr", "çèêôùûœ"), ("hr", "đ"), ("cs", "čšž"),
             ("de", "äöü"), ("es", "áéíóú")]

# small words inside names, by language
SMALLWORDS = {
    "es": {"de": "де", "del": "дель", "la": "ла", "las": "лас", "los": "лос", "el": "эль", "y": "и", "san": "Сан", "santa": "Санта",
           "santo": "Санто", "río": "Рио", "rio": "Рио", "villa": "Вилья", "puerto": "Пуэрто", "cerro": "Серро", "cueva": "Куэва",
           "arroyo": "Арройо", "punta": "Пунта", "isla": "Исла", "monte": "Монте", "playa": "Плая", "campo": "Кампо"},
    "pt": {"de": "ди", "do": "ду", "da": "да", "dos": "душ", "das": "даш", "e": "и", "são": "Сан", "sao": "Сан", "santa": "Санта",
           "santo": "Санту", "rio": "Риу", "serra": "Серра"},
    "fr": {"de": "де", "du": "дю", "des": "де", "la": "ла", "le": "ле", "les": "ле", "sur": "сюр", "sous": "су", "en": "ан",
           "et": "э", "saint": "Сен", "sainte": "Сент", "mont": "Мон", "la": "Ла", "l": "ль", "d": "д"},
    "it": {"di": "ди", "del": "дель", "della": "делла", "dei": "дей", "delle": "делле", "e": "э", "san": "Сан", "santa": "Санта",
           "sant": "Сант", "santo": "Санто", "monte": "Монте", "la": "ла", "il": "иль", "lo": "ло", "le": "ле"},
    "de": {"von": "фон", "vom": "фом", "der": "дер", "die": "ди", "das": "дас", "und": "унд", "am": "ам", "im": "им", "an": "ан",
           "bei": "бай", "st": "Санкт", "sankt": "Санкт", "van": "ван", "den": "ден", "de": "де", "het": "хет"},
    "gen": {"of": "оф", "the": "", "on": "он", "upon": "апон", "in": "ин", "and": "энд", "saint": "Сент", "st": "Сент",
            "street": "стрит", "road": "роуд", "park": "парк", "way": "уэй", "lane": "лейн", "hall": "холл", "green": "Грин",
            "close": "клоуз", "field": "Филд", "hill": "Хилл", "wood": "Вуд", "farm": "ферма", "new": "Нью", "old": "Олд"},
    "ru": {}, "uk": {}, "kk": {}, "hu": {}, "pl": {}, "cs": {}, "hr": {}, "ro": {}, "tr": {}, "et": {}, "nd": {}, "ar": {},
    "ja": {}, "vi": {}, "id": {}, "zh": {},
}
WORDS = {}

COUNTRIES = {
    "Abkhazia": "Абхазия", "Algeria": "Алжир", "Angola": "Ангола", "Australia": "Австралия", "Bangladesh": "Бангладеш",
    "Barbados": "Барбадос", "Brazil": "Бразилия", "Cambodia": "Камбоджа", "Canada": "Канада", "Canary Islands": "Канарские острова",
    "Central African Republic": "Центральноафриканская Республика", "China": "Китай", "Colombia": "Колумбия",
    "Czechia": "Чехия", "Finland": "Финляндия", "France": "Франция", "Germany": "Германия", "Greece": "Греция", "Guam": "Гуам",
    "Guernsey": "Гернси", "Hungary": "Венгрия", "Iceland": "Исландия", "India": "Индия", "Iran": "Иран", "Iraq": "Ирак",
    "Isle of Man": "остров Мэн", "Israel": "Израиль", "Italy": "Италия", "Japan": "Япония", "Jordan": "Иордания", "Kenya": "Кения",
    "Kyrgyzstan": "Киргизия", "Lesotho": "Лесото", "Mexico": "Мексика", "Morocco": "Марокко", "Namibia": "Намибия",
    "New Zealand": "Новая Зеландия", "Nigeria": "Нигерия", "Northern Mariana Islands": "Северные Марианские острова",
    "Norway": "Норвегия", "Pakistan": "Пакистан", "Peru": "Перу", "Poland": "Польша", "Puerto Rico": "Пуэрто-Рико",
    "Russia": "Россия", "Senegal": "Сенегал", "Sierra Leone": "Сьерра-Леоне", "South Africa": "Южная Африка",
    "South Korea": "Южная Корея", "Spain": "Испания", "Taiwan": "Тайвань", "Tajikistan": "Таджикистан", "Thailand": "Таиланд",
    "Turkmenistan": "Туркмения", "USA": "США", "United Kingdom": "Великобритания", "Uzbekistan": "Узбекистан",
    "Vietnam": "Вьетнам", "Western Sahara": "Западная Сахара", "Yemen": "Йемен",
    # a few more that the AADR writes alone or that other countries lists carry
    "Turkey": "Турция", "Ukraine": "Украина", "Belarus": "Беларусь", "Kazakhstan": "Казахстан", "Mongolia": "Монголия",
    "Georgia": "Грузия", "Armenia": "Армения", "Azerbaijan": "Азербайджан", "Egypt": "Египет", "Syria": "Сирия",
    "Lebanon": "Ливан", "Sweden": "Швеция", "Denmark": "Дания", "Ireland": "Ирландия", "Portugal": "Португалия",
    "Austria": "Австрия", "Switzerland": "Швейцария", "Netherlands": "Нидерланды", "Belgium": "Бельгия", "Romania": "Румыния",
    "Bulgaria": "Болгария", "Serbia": "Сербия", "Croatia": "Хорватия", "Slovenia": "Словения", "Slovakia": "Словакия",
    "Estonia": "Эстония", "Latvia": "Латвия", "Lithuania": "Литва", "Argentina": "Аргентина", "Chile": "Чили", "Bolivia": "Боливия",
    "Cuba": "Куба", "Congo": "Конго", "Ethiopia": "Эфиопия", "Tanzania": "Танзания", "Uganda": "Уганда", "Botswana": "Ботсвана",
    "Afghanistan": "Афганистан", "Nepal": "Непал", "Sri Lanka": "Шри-Ланка", "Indonesia": "Индонезия", "Philippines": "Филиппины",
    "Malaysia": "Малайзия", "Laos": "Лаос", "Myanmar": "Мьянма", "North Korea": "Северная Корея", "Albania": "Албания",
    "Cyprus": "Кипр", "Malta": "Мальта", "Luxembourg": "Люксембург", "Moldova": "Молдавия", "Kosovo": "Косово",
    "North Macedonia": "Северная Македония", "Montenegro": "Черногория", "Bosnia-Herzegovina": "Босния и Герцеговина",
    "Czech Republic": "Чехия", "Venezuela": "Венесуэла", "Ecuador": "Эквадор", "Paraguay": "Парагвай", "Uruguay": "Уругвай",
    "Panama": "Панама", "Costa Rica": "Коста-Рика", "Guatemala": "Гватемала", "Honduras": "Гондурас", "Nicaragua": "Никарагуа",
    "El Salvador": "Сальвадор", "Dominican Republic": "Доминиканская Республика", "Haiti": "Гаити", "Jamaica": "Ямайка",
    "Bahamas": "Багамские острова", "Fiji": "Фиджи", "Papua New Guinea": "Папуа — Новая Гвинея", "Samoa": "Самоа",
    "Tonga": "Тонга", "Vanuatu": "Вануату", "Libya": "Ливия", "Tunisia": "Тунис", "Sudan": "Судан", "Ghana": "Гана",
    "Mali": "Мали", "Niger": "Нигер", "Chad": "Чад", "Cameroon": "Камерун", "Gabon": "Габон", "Zambia": "Замбия",
    "Zimbabwe": "Зимбабве", "Mozambique": "Мозамбик", "Madagascar": "Мадагаскар", "Malawi": "Малави", "Rwanda": "Руанда",
    "Saudi Arabia": "Саудовская Аравия", "Oman": "Оман", "Kuwait": "Кувейт", "Qatar": "Катар", "Bahrain": "Бахрейн",
    "United Arab Emirates": "Объединённые Арабские Эмираты", "Singapore": "Сингапур", "Mauritius": "Маврикий",
}

GENDER_OF = {"край": "m", "область": "f", "воеводство": "n", "регион": "m", "провинция": "f", "аймак": "m", "округ": "m", "уезд": "m",
             "комитат": "m", "повят": "m", "жупания": "f", "жудец": "m", "графство": "n", "остан": "m", "лен": "m", "шахрестан": "m"}
