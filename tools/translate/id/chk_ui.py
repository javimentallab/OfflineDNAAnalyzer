import json
en=json.load(open('../../../ui/src/i18n/locales/en.json',encoding='utf-8'))
idj=json.load(open('../../../ui/src/i18n/locales/id.json',encoding='utf-8'))
def fl(o,p=''):
    r={}
    for k,v in o.items():
        if isinstance(v,dict): r.update(fl(v,p+k+'.'))
        else: r[p+k]=v
    return r
a=fl(en);b=fl(idj)
print(len(a),len(b))
miss=[k for k in a if k not in b]
print('missing',len(miss),[k for k in miss if not k.endswith('_one')][:5])
extra=[k for k in b if k not in a]; print('extra',extra[:5])
same=[(k,b[k]) for k in b if b[k]==a.get(k)]
print('same',len(same))
for k,v in same[:60]: print(k,repr(v[:50]))
print('empty',[k for k,v in b.items() if not v.strip()])
