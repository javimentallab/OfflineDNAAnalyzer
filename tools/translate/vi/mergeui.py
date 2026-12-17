"""Une ui/out_NN.txt (idx<TAB>texto) y escribe ui/src/i18n/locales/vi.json. Uso: mergeui.py [--force]"""
import json,re,glob,os,sys
b=r'<repo>'
en=json.load(open(b+r'\ui\src\i18n\locales\en.json',encoding='utf8'))
keys=json.load(open(b+r'\tools\translate\vi\ui\keys.json'))
src={}
def w(o,p):
    if isinstance(o,dict):
        for k,v in o.items(): w(v,p+[k])
    else: src['.'.join(p)]=o
w(en,[])
tr={}
bad=[]
for f in sorted(glob.glob(b+r'\tools\translate\vi\ui\out_*.txt')):
    for ln,l in enumerate(open(f,encoding='utf8').read().split('\n'),1):
        if not l.strip(): continue
        p=l.split('\t')
        if len(p)!=2 or not p[0].isdigit(): bad.append((f,ln,'format')); continue
        i=int(p[0])
        if i>=len(keys): bad.append((f,ln,'idx')); continue
        tr[keys[i]]=p[1].replace(chr(92)+'n','\n')
PH=re.compile(r'\{\{[^}]*\}\}|</?\d+/?>')
for k,v in tr.items():
    if sorted(PH.findall(v))!=sorted(PH.findall(src[k])): bad.append((k,'placeholders',PH.findall(src[k]),PH.findall(v)))
    if not v.strip(): bad.append((k,'empty'))
missing=[k for k in keys if k not in tr]
print('traducidas',len(tr),'de',len(keys),'faltan',len(missing))
for x in bad[:40]: print('MAL',x)
if missing: print('primera que falta:',keys.index(missing[0]))
if (missing or bad) and '--force' not in sys.argv: sys.exit(1)
def build(o,p):
    r={}
    for k,v in o.items():
        key='.'.join(p+[k])
        if isinstance(v,dict): r[k]=build(v,p+[k])
        elif key in tr: r[k]=tr[key]
        elif k.endswith('_one') and key[:-4]+'_other' in src: continue
        else: r[k]=v
    return r
out=build(en,[])
s=json.dumps(out,ensure_ascii=False,indent=2).replace('\n','\r\n')+'\r\n'
open(b+r'\ui\src\i18n\locales\vi.json','wb').write(s.encode('utf8'))
print('escrito vi.json')
