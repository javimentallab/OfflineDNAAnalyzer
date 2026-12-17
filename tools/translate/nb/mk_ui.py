import json,re
d=json.load(open('../../../ui/src/i18n/locales/en.json',encoding='utf-8'))
items=[]
def walk(o,p):
    for k,v in o.items():
        if isinstance(v,dict): walk(v,p+[k])
        else: items.append(('.'.join(p+[k]),v))
walk(d,[])
print(len(items))
# unique strings (plural pairs kept as pair)
units=[];i=0
while i<len(items):
    k,v=items[i]
    m=re.match(r'(.*)_one$',k)
    if m and i+1<len(items) and items[i+1][0]==m.group(1)+'_other':
        units.append(('P',[v,items[i+1][1]],[k,items[i+1][0]])); i+=2
    else: units.append(('S',[v],[k])); i+=1
uniq={};order=[]
for t,p,ks in units:
    key=(t,tuple(p))
    if key not in uniq: uniq[key]=len(order); order.append(key)
print(len(units),len(order))
json.dump({'order':[[t,list(p)] for t,p in order],'units':[[t,p,ks] for t,p,ks in units]},open('units.json','w',encoding='utf-8'),ensure_ascii=False)
def esc(s): return json.dumps(s,ensure_ascii=False)[1:-1].replace('|','¦')
chunks=[];cur=[];size=0
for n,(t,p) in enumerate(order):
    line=f"{n}|"+("P|" if t=='P' else "")+"|".join(esc(x) for x in p)
    cur.append(line);size+=len(line)
    if size>13000: chunks.append(cur);cur=[];size=0
if cur: chunks.append(cur)
for j,c in enumerate(chunks): open(f'in_{j:02d}.txt','w',encoding='utf-8').write("\n".join(c)+"\n")
print(len(chunks))
