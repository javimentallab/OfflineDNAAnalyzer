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
