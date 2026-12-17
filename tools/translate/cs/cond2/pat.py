import re
def g(s): return re.sub(r'\s*&\s*', ' a ', s)
def auto(k):
    m = re.fullmatch(r'(?i)autosomal dominant and autosomal recessive (\S+)-related disorders', k)
    if m: return f'Autozomálně dominantní i autozomálně recesivní poruchy související s {m[1]}'
    m = re.fullmatch(r'(?i)autosomal dominant (\S+)-related disorders', k)
    if m: return f'Autozomálně dominantní poruchy související s {m[1]}'
    m = re.fullmatch(r'(?i)autosomal recessive (\S+)-related disorders\.?', k)
    if m: return f'Autozomálně recesivní poruchy související s {m[1]}'
    m = re.fullmatch(r'(?i)autosomal semidominant (\S+)-related disorders', k)
    if m: return f'Autozomálně semidominantní poruchy související s {m[1]}'
    m = re.fullmatch(r'(?i)autosomal\. recessive (\S+)-related disorders', k)
    if m: return f'Autozomálně recesivní poruchy související s {m[1]}'
    m = re.fullmatch(r'(?i)([^,]+?)-(?:related|associated) (disorders?|condition|ciliopathy|neurodevelopmental disorders?)', k)
    if m:
        x=g(m[1]); t=m[2].lower()
        d={'disorders':'Poruchy související s','disorder':'Porucha související s','condition':'Stav související s','ciliopathy':'Ciliopatie související s','neurodevelopmental disorder':'Neurovývojová porucha související s','neurodevelopmental disorders':'Neurovývojové poruchy související s'}[t]
        return f'{d} {x}'
    return None

PREF = [
 ('combined oxidative phosphorylation deficiency','Kombinovaný deficit oxidativní fosforylace'),
 ('complex cortical dysplasia with other brain malformations','Komplexní kortikální dysplazie s jinými malformacemi mozku'),
 ('cortical dysplasia, complex, with other brain malformations','Komplexní kortikální dysplazie s jinými malformacemi mozku'),
 ('congenital myasthenic syndrome','Vrozený myastenický syndrom'),
 ('congenital heart defects, multiple types,','Vrozené srdeční vady, více typů,'),
 ('cone-rod dystrophy','Dystrofie čípků a tyčinek'),
 ('cone dystrophy','Dystrofie čípků'),
 ('craniosynostosis','Kraniosynostóza'),
 ('cranioectodermal dysplasia','Kranioektodermální dysplazie'),
 ('developmental and epileptic encephalopathy','Vývojová a epileptická encefalopatie'),
 ('dilated cardiomyopathy','Dilatační kardiomyopatie'),
 ('congenital myopathy','Vrozená myopatie'),
 ('congenital anomalies of kidney and urinary tract','Vrozené anomálie ledvin a močových cest'),
]
_auto0 = auto
def auto(k):
    r = _auto0(k)
    if r: return r
    for e,c in PREF:
        m = re.fullmatch(r'(?i)'+re.escape(e)+r'[ ,]*([0-9][0-9A-Za-z]*)?', k)
        if m: return c+(' '+m[1] if m[1] else '')
    return None

_auto1 = auto
def auto(k):
    m = re.fullmatch(r'G6PD ([A-Z0-9+\- ]+)', k)
    if m and k != 'G6PD A+':
        w = m[1].title().replace('-Like','-like').replace(' De ',' de ')
        return 'G6PD ' + w
    if k == 'G6PD A+': return k
    return _auto1(k)

_auto2 = auto
def auto(k):
    m = re.fullmatch(r'HEMOGLOBIN ([A-Z0-9()\-\. ,\']+)', k)
    if m and 'METHEMOGLOBINEMIA' not in k and 'SYNDROME' not in k and 'HYDROPS' not in k:
        w = m[1].title().replace(' Of ',' of ').replace(' De ',' de ').replace('Mckees','McKees')
        return 'Hemoglobin ' + w
    return _auto2(k)

_auto3 = auto
def auto(k):
    if re.fullmatch(r'HP:[0-9%A-Z; :]+', k): return k.replace('%3B',';')
    m = re.fullmatch(r'HPRT ([A-Z \-]+)', k)
    if m: return 'HPRT ' + m[1].title()
    return _auto3(k)

_auto4 = auto
def auto(k):
    kl = k.lower().strip()
    m = re.fullmatch(r'hypertrophic cardiomyopathy (\d+)', kl)
    if m: return f'Hypertrofická kardiomyopatie {m[1]}'
    m = re.fullmatch(r'hypogonadotropic hypogonadism (\d+) (with anosmia|without anosmia|with or without anosmia)(, susceptibility to)?', kl)
    if m:
        a={'with anosmia':'s anosmií','without anosmia':'bez anosmie','with or without anosmia':'s anosmií nebo bez ní'}[m[2]]
        pre='Náchylnost k hypogonadotropnímu hypogonadismu' if m[3] else 'Hypogonadotropní hypogonadismus'
        return f'{pre} {m[1]} {a}'
    m = re.fullmatch(r'immunodeficiency, common variable, (\d+)', kl)
    if m: return f'Běžná variabilní imunodeficience {m[1]}'
    m = re.fullmatch(r'immunodeficiency (\d+[a-z]?)', kl)
    if m: return f'Imunodeficience {m[1]}'
    m = re.fullmatch(r'immunodeficiency-centromeric instability-facial anomalies syndrome (\d+)', kl)
    if m: return f'Syndrom imunodeficience, centromerické nestability a obličejových anomálií {m[1]}'
    return _auto4(k)

_auto5 = auto
def auto(k):
    kl = k.lower().strip()
    m = re.fullmatch(r'intellectual developmental disorder, (autosomal dominant|autosomal recessive|x-linked) (\d+)', kl)
    if m:
        t={'autosomal dominant':'Autozomálně dominantní','autosomal recessive':'Autozomálně recesivní','x-linked':'X-vázaná'}[m[1]]
        return f'{t} porucha intelektového vývoje {m[2]}'
    m = re.fullmatch(r'intellectual disability, x-linked (\d+)', kl)
    if m: return f'X-vázané intelektové postižení {m[1]}'
    m = re.fullmatch(r'intellectual disability, autosomal recessive (\d+)', kl)
    if m: return f'Autozomálně recesivní intelektové postižení {m[1]}'
    m = re.fullmatch(r'joubert syndrome (\d+)', kl)
    if m: return f'Joubertův syndrom {m[1]}'
    m = re.fullmatch(r'joubert syndrome (\d+/\d+), digenic', kl)
    if m: return f'Joubertův syndrom {m[1]}, digenní'
    m = re.fullmatch(r'interstitial lung disease (\d+)', kl)
    if m: return f'Intersticiální plicní onemocnění {m[1]}'
    m = re.fullmatch(r'kabuki syndrome (\d+)', kl)
    if m: return f'Kabukiho syndrom {m[1]}'
    return _auto5(k)

_auto6 = auto
def auto(k):
    kl = k.lower().strip()
    pats = [
     (r'leukodystrophy, hypomyelinating, (\d+)', 'Hypomyelinizující leukodystrofie {0}'),
     (r'leukoencephalopathy with vanishing white matter (\d+)', 'Leukoencefalopatie s mizející bílou hmotou {0}'),
     (r'lethal congenital contracture syndrome (\d+)', 'Letální syndrom vrozených kontraktur {0}'),
     (r'lymphatic malformation (\d+)', 'Lymfatická malformace {0}'),
     (r'long qt syndrome (\d+)', 'Syndrom dlouhého QT {0}'),
     (r'long qt syndrome (\d+/\d+), digenic', 'Syndrom dlouhého QT {0}, digenní'),
     (r'loeys-dietz syndrome (\d+)', 'Loeysův-Dietzové syndrom {0}'),
     (r'left ventricular noncompaction (\d+)', 'Nekompakce levé komory {0}'),
     (r'lissencephaly (\d+)', 'Lisencefalie {0}'),
     (r'low density lipoprotein cholesterol level quantitative trait locus (\d+)', 'Kvantitativní znak, lokus {0} pro hladinu LDL cholesterolu'),
     (r'macular dystrophy, retinal, (\d+)', 'Makulární dystrofie sítnice {0}'),
    ]
    for p,t in pats:
        m = re.fullmatch(p, kl)
        if m: return t.format(*m.groups())
    return _auto6(k)

_auto7 = auto
def auto(k):
    kl = k.lower().strip()
    pats = [
     (r'meier-gorlin syndrome (\d+)', 'Meierův-Gorlinův syndrom {0}'),
     (r'mhc class (i|ii) deficiency (\d+)', 'Deficit MHC třídy {0} {1}'),
    ]
    for p,t in pats:
        m = re.fullmatch(p, kl)
        if m:
            g=[x.upper() if x in('i','ii') else x for x in m.groups()]
            return t.format(*g)
    return _auto7(k)
