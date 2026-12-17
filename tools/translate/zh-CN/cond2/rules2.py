import re,sys
sys.path.insert(0,'.')
import rules
def tcase(s):
    out=[]
    for w in re.split(r'(\s+|-|\(|\)|\.)',s):
        if w and w.isalpha() and w.isupper() and len(w)>1 and w not in ('II','III','IV','VI','VII','VIII','IX','XI','XII','USA','NC','DC','UK'):
            w=w.capitalize()
        out.append(w)
    return ''.join(out)
def tr(k):
    m=re.match(r'^G6PD ([A-Z0-9][A-Z0-9 \-\.\+]*)$',k)
    if m and not k.startswith('G6PD deficien') : return 'G6PD '+tcase(m.group(1))
    m=re.match(r'^HEMOGLOBIN ([A-Z0-9][A-Z0-9 \-\.\(\)/\',]*)$',k)
    if m: return '血红蛋白'+tcase(m.group(1))
    return rules.tr(k)
NUM={'hypertrophic cardiomyopathy':'肥厚型心肌病','hermansky-pudlak syndrome':'Hermansky-Pudlak综合征','immunodeficiency':'免疫缺陷'}
_tr0=tr
def tr(k):
    m=re.match(r'^HPRT ([A-Z][A-Z ]+)$',k)
    if m: return 'HPRT '+tcase(m.group(1))
    m=re.match(r'^(.+?) (\d+[a-z]?)$',k,re.I)
    if m and m.group(1).lower() in NUM: return NUM[m.group(1).lower()]+m.group(2)+'型'
    return _tr0(k)
