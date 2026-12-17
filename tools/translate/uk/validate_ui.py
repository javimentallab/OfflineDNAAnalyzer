import json,collections,re
OD=collections.OrderedDict
en=json.load(open('../../../ui/src/i18n/locales/en.json',encoding='utf-8'),object_pairs_hook=OD)
raw=open('../../../ui/src/i18n/locales/uk.json','rb').read()
print('BOM',raw[:3]==b'\xef\xbb\xbf','CRLF',raw.count(b'\r\n'),'bare LF',raw.count(b'\n')-raw.count(b'\r\n'))
uk=json.loads(raw.decode('utf-8'),object_pairs_hook=OD)
def flat(o,p=()):
    if isinstance(o,dict):
        for k,v in o.items(): yield from flat(v,p+(k,))
    else: yield p,o
fe=dict(flat(en)); fu=dict(flat(uk))
def norm(p):
    k=p[-1]
    for s in ('_one','_few','_many','_other'):
        if k.endswith(s) and p[:-1]+(k[:-len(s)]+'_other',) in fe: return p[:-1]+(k[:-len(s)],)
    return p
def base(keys):
    s=set()
    for p in keys:
        k=p[-1]
        q=p
        for sfx in ('_one','_few','_many','_other'):
            if k.endswith(sfx):
                alt=p[:-1]+(k[:-len(sfx)]+'_other',)
                if alt in fe or alt in fu:
                    q=p[:-1]+(k[:-len(sfx)]+'_*',)
                    break
        s.add(q)
    return s
be=base(fe); bu=base(fu)
print('keys only in en',len(be-bu),'only in uk',len(bu-be))
for x in list(be-bu)[:5]: print(' en only',x)
for x in list(bu-be)[:5]: print(' uk only',x)
# order check
oe=[p for p in base_order] if False else None
empt=[p for p,v in fu.items() if not str(v).strip()]
print('empty',len(empt))
same=[(p,v) for p,v in fu.items() if p in fe and fe[p]==v and re.search('[A-Za-z]{4,}',v)]
print('identical to English (with >=4 latin letters):',len(same))
for p,v in same[:30]: print(' ',p[-2:],v[:60])
lat=[(p,v) for p,v in fu.items() if not re.search('[Ѐ-ӿ]',v) and re.search('[A-Za-z]{5,}',v)]
print('no Cyrillic at all',len(lat))
for p,v in lat[:60]: print(' ',p[-2:],v[:70])
