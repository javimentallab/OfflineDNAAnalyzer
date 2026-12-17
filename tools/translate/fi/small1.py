import os
root=os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','..','..')
def w(path,rows,header=None):
    p=os.path.join(root,path)
    with open(p,'w',encoding='utf8',newline='\n') as f:
        if header: f.write(header+'\n')
        for r in rows: f.write('\t'.join(r)+'\n')
def srckeys(path,col=0):
    return [l.split('\t')[col] for l in open(os.path.join(root,path),encoding='utf8').read().split('\n') if l and not l.startswith('#')]
# traits
tr='''Coronary artery disease=Sepelvaltimotauti
Atrial fibrillation=Eteisvärinä
Type 2 diabetes=Tyypin 2 diabetes
Ischemic stroke=Aivoinfarkti
Venous thromboembolism=Laskimotromboembolia
LDL cholesterol=LDL-kolesteroli
HDL cholesterol=HDL-kolesteroli
Triglycerides=Triglyseridit
Systolic blood pressure=Systolinen verenpaine
Chronic kidney disease=Krooninen munuaissairaus
Gout=Kihti
Body mass index=Painoindeksi
Height=Pituus
Breast cancer=Rintasyöpä
Prostate cancer=Eturauhassyöpä
Colorectal cancer=Paksusuolen ja peräsuolen syöpä
Melanoma=Melanooma
Asthma=Astma
Type 1 diabetes=Tyypin 1 diabetes
Coeliac disease=Keliakia
Rheumatoid arthritis=Nivelreuma
Psoriasis=Psoriasis
Multiple sclerosis=MS-tauti
Inflammatory bowel disease=Tulehduksellinen suolistosairaus
Hypothyroidism=Kilpirauhasen vajaatoiminta
Alzheimer disease=Alzheimerin tauti
Parkinson disease=Parkinsonin tauti
Glaucoma=Glaukooma
Age-related macular degeneration=Ikääntymiseen liittyvä silmänpohjan rappeuma
Osteoporosis=Osteoporoosi
Gallstones=Sappikivet
Systemic lupus erythematosus=Systeeminen lupus erythematosus
Cognitive ability (fluid intelligence)=Kognitiivinen kyky (fluidi älykkyys)
Years of education=Koulutusvuodet
Neuroticism=Neuroottisuus
Vitamin D (25-hydroxyvitamin D)=D-vitamiini (25-hydroksivitamiini D)
Ferritin=Ferritiini
Glycated haemoglobin (HbA1c)=Glykosyloitu hemoglobiini (HbA1c)
Uric acid=Virtsahappo
Total cholesterol=Kokonaiskolesteroli
Lipoprotein(a)=Lipoproteiini(a)
Total bilirubin=Kokonaisbilirubiini
Alanine aminotransferase (ALT)=Alaniiniaminotransferaasi (ALAT)
Gamma-glutamyl transferase (GGT)=Gammaglutamyylitransferaasi (GT)
C-reactive protein=C-reaktiivinen proteiini
Calcium=Kalsium
Creatinine=Kreatiniini
Haemoglobin=Hemoglobiini
Platelet count=Verihiutaleet
White blood cell count=Valkosolut'''
d=dict(l.split('=',1) for l in tr.split('\n'))
src=[l.split('\t') for l in open(os.path.join(root,'crates/dna-polygenic/data/traits/es.tsv'),encoding='utf8').read().split('\n') if l]
rows=[]
for r in src:
    r=list(r); r[1]=d[r[0]]; rows.append(r)
assert len(rows)==len(d)
w('crates/dna-polygenic/data/traits/fi.tsv',rows)
# gwas
g='''hair_color=Hiusten väri
skin_pigmentation=Ihon pigmentaatio
eye_color=Silmien väri
tanning=Rusketus
sunburn=Auringonpolttama
sun_sensitivity=Ihon herkkyys auringolle
freckles=Pisamat
facial_pigmentation=Kasvojen pigmenttiläiskät
nevus_count=Luomien määrä
balding=Kaljuuntuminen
hair_shape=Hiusten muoto (suorat tai kiharat)
facial_hair=Parran tiheys
earlobe=Kiinni kasvanut korvalehti
lobe_size=Korvalehden koko
ear_protrusion=Ulkonevat korvat
ear_shape=Korvan muoto
nose_shape=Nenän muoto
chin_shape=Leuan muoto
lip_shape=Huulten muoto
wrinkles=Kasvojen ryppyjä
handedness=Vasen- tai oikeakätisyys
grip_strength=Käden puristusvoima
endurance=Fyysinen kestävyys
voice_drop=Äänenmurroksen ikä
coffee=Kahvin kulutus
caffeine_level=Kofeiini veressä
tea=Teen kulutus
alcohol=Alkoholin kulutus
bitter_drinks=Karvaiden juomien (kahvi, tee, olut…) kulutus
sweet_drinks=Makeiden juomien (mehut, limsat…) kulutus
flushing=Kasvojen punoitus
sweet_liking=Makean mieltymys
bitter_taste=Karvaan maun aistiminen
sweet_taste=Makean maun aistiminen
taste=Makuaisti
smell=Hajuaisti
motion_sickness=Matkapahoinvointi
chronotype=Kronotyyppi (aamu- tai iltaihminen)
sleep_duration=Unen kesto
sleep_latency=Nukahtamisaika
daytime_sleepiness=Päiväaikainen uneliaisuus
short_sleep=Lyhyt uni
snoring=Kuorsaus'''
d=dict(l.split('=',1) for l in g.split('\n'))
lines=open(os.path.join(root,'crates/dna-traits/data/gwas/es.tsv'),encoding='utf8').read().split('\n')
out=['# Suomenkieliset nimet GWAS Catalogin ominaisuusryhmille (gwas_traits.tsv). Luettelo antaa ne vain englanniksi:','# ohjelmaa varten tehty automaattinen käännös (16.12.2026), merkitty näin käyttöliittymässä.']
for l in lines:
    if l and not l.startswith('#'):
        k=l.split('\t')[0]; out.append(k+'\t'+d[k])
assert len(out)-2==len(d)
open(os.path.join(root,'crates/dna-traits/data/gwas/fi.tsv'),'w',encoding='utf8',newline='\n').write('\n'.join(out)+'\n')
print('ok')
