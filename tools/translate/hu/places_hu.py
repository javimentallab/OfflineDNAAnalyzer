import json,os,re,sys,collections
here=os.path.dirname(os.path.abspath(__file__)); root=os.path.abspath(os.path.join(here,'..','..','..'))
es=json.load(open(root+'/ui/src/i18n/places/es.json',encoding='utf8'))
CO={}
for l in open(here+'/countries_hu.tsv',encoding='utf8'):
    p=l.rstrip('\n').split('\t')
    if len(p)==2: CO[p[0]]=p[1]
CO.update({'USA':'Egyesült Államok','United States':'Egyesült Államok','Turkey':'Törökország','Bosnia-Herzegovina':'Bosznia-Hercegovina','Czech Republic':'Csehország','Republic of Korea':'Dél-Korea','Democratic Republic of the Congo':'Kongói Demokratikus Köztársaság','Abkhazia':'Abházia','Curacao':'Curaçao','Federated States of Micronesia':'Mikronéziai Szövetségi Államok','Kosovo':'Koszovó','Russia':'Oroszország','England':'Anglia','Scotland':'Skócia','Wales':'Wales','Northern Ireland':'Észak-Írország','Georgia':'Grúzia','Palestine':'Palesztina','Taiwan':'Tajvan','Macedonia':'Macedónia','North Macedonia':'Észak-Macedónia','Ivory Coast':'Elefántcsontpart',"Cote d'Ivoire":'Elefántcsontpart','Slovak Republic':'Szlovákia','Vietnam':'Vietnam','Myanmar':'Mianmar','Burma':'Mianmar'})
N='''Orkney=Orkney-szigetek|Cornwall=Cornwall|London=London|Greater London=Nagy-London|North Yorkshire=Észak-Yorkshire|South Yorkshire=Dél-Yorkshire|West Yorkshire=Nyugat-Yorkshire|East Yorkshire=Kelet-Yorkshire|East Sussex=Kelet-Sussex|West Sussex=Nyugat-Sussex|West Midlands=West Midlands|East Midlands=East Midlands|Outer Hebrides=Külső-Hebridák|Inner Hebrides=Belső-Hebridák|Hebrides=Hebridák|Edinburgh=Edinburgh|Channel Islands=Csatorna-szigetek|Dublin=Dublin|Zealand=Zéland|Sjælland=Zéland|Jutland=Jütland|Funen=Fyn|North Jutland=Észak-Jütland|Central Jutland=Közép-Jütland|South Jutland=Dél-Jütland|Copenhagen=Koppenhága|Skåne=Skåne|Scania=Skåne|Gothenburg=Göteborg|Lapland=Lappföld|Westfjords=Nyugati-fjordok|Bavaria=Bajorország|Bayern=Bajorország|Upper Bavaria=Felső-Bajorország|Oberbayern=Felső-Bajorország|Lower Bavaria=Alsó-Bajorország|Niederbayern=Alsó-Bajorország|Upper Palatinate=Felső-Pfalz|Oberpfalz=Felső-Pfalz|Swabia=Svábföld|Schwaben=Svábföld|Saxony=Szászország|Sachsen=Szászország|Saxony-Anhalt=Szász-Anhalt|Sachsen-Anhalt=Szász-Anhalt|Lower Saxony=Alsó-Szászország|Niedersachsen=Alsó-Szászország|Thuringia=Türingia|Thüringen=Türingia|Brandenburg=Brandenburg|North Rhine-Westphalia=Észak-Rajna-Vesztfália|Nordrhein-Westfalen=Észak-Rajna-Vesztfália|Rhineland-Palatinate=Rajna-vidék-Pfalz|Rheinland-Pfalz=Rajna-vidék-Pfalz|Mecklenburg-Western Pomerania=Mecklenburg-Elő-Pomeránia|Mecklenburg-Vorpommern=Mecklenburg-Elő-Pomeránia|Hessen=Hessen|Saarland=Saar-vidék|Berlin=Berlin|Hamburg=Hamburg|Munich=München|Cologne=Köln|Lower Austria=Alsó-Ausztria|Niederösterreich=Alsó-Ausztria|Upper Austria=Felső-Ausztria|Oberösterreich=Felső-Ausztria|Styria=Stájerország|Carinthia=Karintia|Tyrol=Tirol|Vienna=Bécs|Salzburg=Salzburg|Bern=Bern|Geneva=Genf|Zurich=Zürich|Basel=Bázel|Lucerne=Luzern|Grisons=Graubünden|Luzern=Luzern|Aargau=Aargau|St  Gallen=St. Gallen|Sankt Gallen=St. Gallen|West Flanders=Nyugat-Flandria|East Flanders=Kelet-Flandria|Wallonia=Vallónia|Flanders=Flandria|Antwerp=Antwerpen|Brussels=Brüsszel|Ghent=Gent|Bruges=Brugge|Liège=Liège|Limburg=Limburg|North Holland=Észak-Holland|Noord-Holland=Észak-Holland|South Holland=Dél-Holland|Zuid-Holland=Dél-Holland|Friesland=Frízföld|Zeeland=Zeeland|North Brabant=Észak-Brabant|Noord-Brabant=Észak-Brabant|The Hague=Hága|Île-de-France=Île-de-France|Brittany=Bretagne|Bretagne=Bretagne|Normandy=Normandia|Normandie=Normandia|Provence=Provence|Burgundy=Burgundia|Corsica=Korzika|Corse=Korzika|Alsace=Elzász|Paris=Párizs|Marseille=Marseille|Strasbourg=Strasbourg|Nice=Nizza|Lombardy=Lombardia|Piedmont=Piemont|Veneto=Veneto|Abruzzo=Abruzzo|Sardinia=Szardínia|Sardegna=Szardínia|Sicily=Szicília|Tuscany=Toszkána|South Tyrol=Dél-Tirol|Aosta Valley=Valle d'Aosta|Puglia=Apulia|Marche=Marche|Lazio=Lazio|Rome=Róma|Naples=Nápoly|Napoli=Nápoly|Florence=Firenze|Venice=Velence|Milan=Milánó|Turin=Torino|Genoa=Genova|Syracuse=Szirakúza|Pompeii=Pompeji|Messina=Messina|Andalusia=Andalúzia|Catalonia=Katalónia|Aragon=Aragónia|Navarre=Navarra|Castile and León=Kasztília és León|Basque Country=Baszkföld|Balearic Islands=Baleár-szigetek|Canary Islands=Kanári-szigetek|Seville=Sevilla|Saragossa=Zaragoza|Majorca=Mallorca|Minorca=Menorca|Lisbon=Lisszabon|Prague=Prága|Central Bohemia=Közép-Csehország|Greater Poland=Nagy-Lengyelország|Lesser Poland=Kis-Lengyelország|Lower Silesia=Alsó-Szilézia|Kraków=Krakkó|Krakow=Krakkó|Warsaw=Varsó|Dalmatia=Dalmácia|Slavonia=Szlavónia|Belgrade=Belgrád|Ljubljana=Ljubljana|Banat=Bánság|Vojvodina=Vajdaság|Transylvania=Erdély|Wallachia=Havasalföld|Bucharest=Bukarest|Crete=Kréta|Attica=Attika|Thessaly=Thesszália|Epirus=Epirusz|Thrace=Trákia|Peloponnese=Peloponnészosz|Cyclades=Kükládok|Dodecanese=Dodekanészosz|Athens=Athén|Euboea=Euboia|Boeotia=Boiótia|Thessaloniki=Thesszaloniki|Chios=Khiosz|Ephesus=Epheszosz|Ephesos=Epheszosz|Delphi=Delphoi|Tiryns=Tirünsz|Pylos=Pülosz|Aegean=Égei-tenger|Central Greece=Közép-Görögország|Central Macedonia=Közép-Makedónia|Western Macedonia=Nyugat-Makedónia|Ionian Islands=Ión-szigetek|Kharkiv=Harkiv|Kyiv=Kijev|Dnipro=Dnyipró|Dnieper=Dnyeper|Dniester=Dnyeszter|Moscow=Moszkva|Saint Petersburg=Szentpétervár|Leningrad=Leningrád|Arkhangelsk=Arhangelszk|Western Siberia=Nyugat-Szibéria|Caucasus=Kaukázus|Kalmykia=Kalmükföld|Bashkortostan=Baskirföld|Tatarstan=Tatárföld|Khakassia=Hakaszia|Sakha=Szahaföld|Adygea=Adigeföld|Dagestan=Dagesztán|Ingushetia=Ingusföld|Chechnya=Csecsenföld|Buryatia=Burjátföld|Tuva=Tuva|Karelia=Karélia|North Ossetia=Észak-Oszétia|South Ossetia=Dél-Oszétia|Altai=Altáj|Yerevan=Jereván|Bishkek=Biskek|Turkestan=Turkesztán|Tbilisi=Tbiliszi|Beijing=Peking|Tibet=Tibet|Inner Mongolia=Belső-Mongólia|Ulaanbaatar=Ulánbátor|Kathmandu=Katmandu|Sulawesi=Celebesz|Luzon=Luzon|Galilee=Galilea|Upper Galilee=Felső-Galilea|Jerusalem=Jeruzsálem|Sidon=Szidón|Ashkelon=Askalon|Megiddo=Megiddó|Tokyo=Tokió|Bukhara=Buhara|Mount Lebanon=Libanon-hegy|Cape Town=Fokváros|Carthage=Karthágó|Tunis=Tunisz|Free State=Szabad Állam|New Mexico=Új-Mexikó|New York=New York|New Jersey=New Jersey|North Carolina=Észak-Karolina|South Carolina=Dél-Karolina|North Dakota=Észak-Dakota|South Dakota=Dél-Dakota|West Virginia=Nyugat-Virginia|Pennsylvania=Pennsylvania|Louisiana=Louisiana|Hawaii=Hawaii|British Columbia=Brit Columbia|Newfoundland=Új-Fundland|Northwest Territories=Északnyugati területek|Mexico City=Mexikóváros|Panama City=Panamaváros|Ho Chi Minh City=Ho Si Minh-város|Caribbean=Karib-térség|Society Islands=Társaság-szigetek|Caroline Islands=Karolina-szigetek|New South Wales=Új-Dél-Wales|New Guinea=Új-Guinea|New Brunswick=Új-Brunswick|East Anglia=Kelet-Anglia|Pannonia=Pannónia|Dhaka=Dakka|Western Sahara=Nyugat-Szahara|Upper Nubia=Felső-Núbia|Middle Egypt=Közép-Egyiptom|Lower Danube=Alsó-Duna|Danube=Duna|Upper Volga=Felső-Volga|Volga=Volga|Rhine=Rajna|Rhône=Rhône|Seine=Szajna|Loire=Loire|Elbe=Elba|Oder=Odera|Vistula=Visztula|Tisza=Tisza|Sava=Száva|Drava=Dráva|Nile=Nílus|Euphrates=Eufrátesz|Tigris=Tigris|Indus=Indus|Ganges=Gangesz|Yangtze=Jangce|Yellow River=Sárga-folyó|Thames=Temze|Black Sea=Fekete-tenger|Mediterranean=Földközi-tenger|Baltic=Balti-tenger|Alps=Alpok|Pyrenees=Pireneusok|Carpathians=Kárpátok|Urals=Urál|Ural=Urál|Balkans=Balkán|Iberia=Ibéria|Anatolia=Anatólia|Levant=Levante|Mesopotamia=Mezopotámia|Sinai=Sínai|Cyprus=Ciprus|Malta=Málta|Gozo=Gozo|Crimea=Krím|Bohemia=Csehország|Moravia=Morvaország|Silesia=Szilézia|Pomerania=Pomeránia|Masovia=Mazóvia|Livonia=Livónia|Lithuania=Litvánia|Bessarabia=Besszarábia|Transdanubia=Dunántúl|Burgenland=Burgenland|Tyumen=Tyumeny|Sumy=Szumi|Odessa=Odessza|Lviv=Lviv|Cherkasy=Cserkaszi|Chernihiv=Csernyihiv|Poltava=Poltava|Zaporizhzhia=Zaporizzsja|Mykolaiv=Mikolajiv|Donetsk=Donyeck|Luhansk=Luhanszk'''
NM=dict(x.split('=',1) for x in N.split('|'))
CARD={'Northern':'északi','Southern':'déli','Eastern':'keleti','Western':'nyugati','Central':'központi','North':'északi','South':'déli','East':'keleti','West':'nyugati','Upper':'felső','Lower':'alsó','Middle':'középső','Greater':'nagy','Lesser':'kis','Old':'régi','New':'új','Great':'nagy','Little':'kis'}
PARTS={'modern':'mai','Steppe':'sztyepp','Forest-steppe':'erdős sztyepp','Central Steppe':'középső sztyepp','unknown':'unknown'}
SUF='''Autonomous Region=autonóm terület|Autonomous Prefecture=autonóm prefektúra|Autonomous County=autonóm megye|Autonomous Okrug=autonóm körzet|Autonomous Oblast=autonóm oblaszty|Autonomous Republic=Autonóm Köztársaság|Republic of=Köztársaság|Republic=Köztársaság|Regional Unit=regionális egység|Municipal District=községi járás|City Municipality=városi község|city Municipality=városi község|district District=járás|County=megye|county=megye|Region=régió|region=régió|District=járás|district=járás|Province=tartomány|province=tartomány|Municipality=község|Muncipality=község|Regency=regencia|municipality=község|Oblast=oblaszty|oblast=oblaszty|Krai=határterület|Raion=járás|Rayon=járás|Department=megye|Dpto.=megye|Arrondissement=körzet|Prefecture=prefektúra|Governorate=kormányzóság|Ulus=ulusz|Village=falu|village=falu|town=város|Town=város|City=város|city=város|commune=község|Commune=község|parish=egyházközség|Parish=egyházközség|State=állam|Rock Shelter=sziklaerkély|Rockshelter=sziklaerkély|rock shelter=sziklaerkély|rockshelter=sziklaerkély|Shell Midden=kagylóhalom|shell midden=kagylóhalom|Midden=hulladékhalom|Caves=barlangok|Cavern=barlang|Site=lelőhely|site=lelőhely|Cemetery=temető|cemetery=temető|Necropolis=nekropolisz|necropolis=nekropolisz|Quarry=kőfejtő|quarry=kőfejtő|Settlement=település|settlement=település|Hillfort=dombvár|hillfort=dombvár|Reservoir=víztározó|National Park=Nemzeti Park|Nature Reserve=természetvédelmi terület|Burial Ground=temetkezési hely|Tomb=sír|tomb=sír|Barrow=halomsír|Shell Mound=kagylóhalom|Mounds=halmok|Cairns=kőhalmok|Cairn=kőhalom|Cist=kőkamra|Mound=halom|Kurgan=kurgán|kurgan=kurgán|Farm=tanya|farm=tanya|Church=templom|Abbey=apátság|Castle=vár|Monastery=kolostor|Fort=erőd|Steppe=sztyepp|Coast=part|coast=part'''
HYP='Islands=-szigetek|Island=-sziget|island=-sziget|Cave=-barlang|cave=-barlang|River=-folyó|river=-folyó|Lake=-tó|Valley=-völgy|valley=-völgy|Bay=-öböl|Hills=-dombság|Hill=-domb|Mountains=-hegység|Mountain=-hegy|mountain=-hegy|Peninsula=-félsziget|peninsula=-félsziget|Plain=-síkság|Plateau=-fennsík|Desert=-sivatag|Basin=-medence|basin=-medence'
SUFD={}
for x in SUF.split('|'):
    a,b=x.split('=',1); SUFD[a]=' '+b
for x in HYP.split('|'):
    a,b=x.split('=',1); SUFD[a]=b
PRE={'Republic of':' Köztársaság','Isle of':'-sziget','Island of':'-sziget','Province of':' tartomány','Region of':' régió','Lake':'-tó','Mount':'-hegy','Cape':'-fok','village of':' falu','village':' falu','Village':' falu','Vale of':'-völgy','Valley of':'-völgy','Cave of':'-barlang','Necropolis of':' nekropolisz','Gulf of':'-öböl','Strait of':'-szoros','Bay of':'-öböl','Abbey of':' apátság','Palace of':' palota','Church of':' templom','cemetery':' temető','Cemetery':' temető','site':' lelőhely','field':' mező','church':' templom'}
sk=sorted(SUFD,key=lambda k:-len(k)); pk=sorted(PRE,key=lambda k:-len(k))
ENG=collections.Counter()
def name(n):
    if n in NM: return NM[n]
    if n in CO: return CO[n]
    m=re.match(r'^(North|South|East|West|Northern|Southern|Eastern|Western|Central) (.+)$',n)
    if m and (m.group(2) in CO or m.group(2) in NM):
        b=name(m.group(2)); d={'North':'Észak','South':'Dél','East':'Kelet','West':'Nyugat','Northern':'Észak','Southern':'Dél','Eastern':'Kelet','Western':'Nyugat','Central':'Közép'}[m.group(1)]
        return d+'-'+b
    return n
def seg(s):
    core=s.strip()
    if not core: return s
    lead=s[:len(s)-len(s.lstrip())]; trail=s[len(s.rstrip()):]
    t=core
    if core in PARTS: t=PARTS[core]
    elif core in NM or core in CO: t=name(core)
    else:
        m=re.match(r'^(.*?)(\s+(?:\d+[a-z]?|[IVX]+))?$',core); base=m.group(1); num=m.group(2) or ''
        done=False
        for K in sk:
            for sep in (' ','-'):
                if base.endswith(sep+K) and len(base)>len(K)+1:
                    n=base[:-len(K)-1].strip(); nn=card(n)
                    t=nn+SUFD[K]+num; done=True; break
            if done: break
        if not done:
            for K in pk:
                if base.startswith(K+' ') and len(base)>len(K)+1:
                    n=base[len(K)+1:]; t=card(n)+PRE[K]+num; done=True; break
        if not done: t=name(base)+num
    return lead+t+trail
def card(n):
    if n in CARD: return CARD[n]
    if n in NM: return NM[n]
    return name(n) if re.match(r'^(North|South|East|West|Northern|Southern|Eastern|Western|Central) ',n) else n
def tr(k):
    parts=re.split(r'([(),])',k)
    return ''.join(p if p in '(),' and len(p)==1 and p else seg(p) for p in parts)
out={k:tr(k) for k in es}
if '--write' in sys.argv:
    with open(root+'/ui/src/i18n/places/hu.json','w',encoding='utf8',newline='') as f:
        f.write(json.dumps(out,ensure_ascii=False,indent=0).replace('\n','\n')+'\n')
    print('written',len(out))
ch=sum(1 for k,v in out.items() if k!=v); print(len(out),'changed',ch)
import random; random.seed(1)
for k in random.sample(list(out),25): print(k,'=>',out[k])
