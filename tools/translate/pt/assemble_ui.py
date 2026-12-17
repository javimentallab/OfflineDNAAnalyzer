import json,re,glob,sys
BS=chr(92)
flat=json.load(open('ui/flat.json',encoding='utf-8'))
tr={}
for f in sorted(glob.glob('ui/t_*.txt')):
    for ln in open(f,encoding='utf-8').read().split('\n'):
        if not ln.strip(): continue
        i,_,t=ln.partition('|')
        tr[int(i)]=t.replace(BS+'n','\n')
kt={}
for ln in open('ui/keys_new.txt',encoding='utf-8').read().splitlines():
    if ln.strip():
        k,_,t=ln.partition('|'); kt[k]=t
missing=[i for i in range(len(flat)) if i not in tr]
print('missing',len(missing),missing[:20])
ph=re.compile(r'\{\{[^}]*\}\}|</?\d+/?>')
bad=0
for i,(k,v) in enumerate(flat):
    if i not in tr: continue
    a=sorted(ph.findall(v)); b=sorted(ph.findall(tr[i]))
    if a!=b: bad+=1; print('PH',i,k,a,b)
    if v.count('\n')!=tr[i].count('\n'): print('NL',i,k)
    if not tr[i].strip(): print('EMPTY',i,k)
print('bad',bad)
# plural check keys: en has _one/_other; pt same
en=json.load(open('../../../ui/src/i18n/locales/en.json',encoding='utf-8'))
def build(o,p=''):
    out={}
    for k,v in o.items():
        if isinstance(v,dict): out[k]=build(v,p+k+'.')
        else:
            out[k]=kt[p+k] if (p+k) in kt else (tr[idx[p+k]] if (p+k) in idx else v)
    return out
idx={k:i for i,(k,v) in enumerate(flat)}
res=build(en)
newk=[k for k in kt if k not in idx]
print('keys',len(newk))
if not missing:
    s=json.dumps(res,ensure_ascii=False,indent=2)
    s=s.replace('\n','\r\n')
    open('../../../ui/src/i18n/locales/pt.json','w',encoding='utf-8',newline='').write(s)
    print('written')
