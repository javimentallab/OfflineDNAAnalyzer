import json,re
d=json.load(open('../../../ui/src/i18n/locales/en.json',encoding='utf-8'))
items=[]
def walk(o,p):
    for k,v in o.items():
        if isinstance(v,dict): walk(v,p+[k])
        else: items.append(('.'.join(p+[k]),v))
walk(d,[])
units=[] # (base, kind, payload)
i=0
while i<len(items):
    k,v=items[i]
    m=re.match(r'(.*)_(one)$',k)
    if m and i+1<len(items) and items[i+1][0]==m.group(1)+'_other':
        units.append((m.group(1),'P',[v,items[i+1][1]])); i+=2
    else:
        assert not re.search(r'_(one|other)$',k) or True
        units.append((k,'S',[v])); i+=1
json.dump([(a,b,c) for a,b,c in units],open('units.json','w',encoding='utf-8'),ensure_ascii=False)
def esc(s): return json.dumps(s,ensure_ascii=False)[1:-1]
chunks=[];cur=[];size=0
for n,(k,t,p) in enumerate(units):
    line=f"{n}|{k}|"+("P|" if t=='P' else "")+"|".join(esc(x) for x in p)
    cur.append(line);size+=len(line)
    if size>14000: chunks.append(cur);cur=[];size=0
if cur: chunks.append(cur)
for j,c in enumerate(chunks): open(f'ui_in_{j:02d}.txt','w',encoding='utf-8').write("\n".join(c)+"\n")
print(len(units),len(chunks))
