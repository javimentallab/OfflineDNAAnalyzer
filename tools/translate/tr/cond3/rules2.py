import re,sys
sys.path.insert(0,'.')
from rules import rule as rule1
PRE={'HEMOGLOBIN':'Hemoglobin','FIBRINOGEN':'Fibrinojen','G6PD':'G6PD','HPRT':'HPRT'}
SPECIAL={'HEMOGLOBIN H HYDROPS FETALIS SYNDROME','HEMOGLOBIN M (RADOM) METHEMOGLOBINEMIA, BETA TYPE'}
def tc(w):
    if w=='OF': return 'of'
    if w=='LIKE': return 'like'
    if w=='DE': return 'de'
    if w=='MCKEES': return 'McKees'
    if w=='ST.': return 'St.'
    if re.fullmatch(r'[A-Z]\.[A-Z]\.',w): return w
    if len(w)<=1 or w in('A+',) or re.fullmatch(r'A\(2\)',w): return w
    m=re.fullmatch(r'(\(?)([A-Z]+)(\)?)',w)
    if m and re.fullmatch(r'[A-Z]',m.group(2)): return w
    if m: return m.group(1)+m.group(2).capitalize()+m.group(3)
    if re.search(r'\d',w) and w.isdigit(): return w
    return w.capitalize()
def rule(en):
    r=rule1(en)
    if r: return r
    m=re.match(r'^(HEMOGLOBIN|FIBRINOGEN|G6PD|HPRT) (.+)$',en)
    if m and en not in SPECIAL and re.fullmatch(r"[A-Z0-9 ()+.\-]+",m.group(2)):
        rest=' '.join('-'.join(tc(p) for p in w.split('-')) for w in m.group(2).split(' '))
        return PRE[m.group(1)]+' '+rest
    return None
