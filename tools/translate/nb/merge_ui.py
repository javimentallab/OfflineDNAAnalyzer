import json,collections,re
R='../../../'
src=json.load(open(R+'ui/src/i18n/locales/en.json',encoding='utf-8'),object_pairs_hook=collections.OrderedDict)
st=json.load(open('state.json',encoding='utf-8'))
tr={(k[0],tuple(k[1])):v for k,v in st['tr']}
extra=json.load(open('extra_nb.json',encoding='utf-8'))
val={}
for t,p,ks in st['units']:
    vs=tr.get((t,tuple(p)),p)
    for k,v in zip(ks,vs): val[k]=v
for k,v in extra.items(): val[k]=v
def rebuild(o,pre=''):
    out=collections.OrderedDict()
    for k,v in o.items():
        out[k]=rebuild(v,pre+k+'.') if isinstance(v,dict) else val[pre+k]
    return out
res=rebuild(src)
text=json.dumps(res,ensure_ascii=False,indent=2)+'\n'
open(R+'ui/src/i18n/locales/nb.json','w',encoding='utf-8',newline='').write(text.replace('\n','\r\n'))
print('ok')
