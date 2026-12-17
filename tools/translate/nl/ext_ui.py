import json,sys,collections
src=open('../../../ui/src/i18n/locales/en.json',encoding='utf-8').read()
d=json.loads(src,object_pairs_hook=collections.OrderedDict)
flat=[]
types=collections.Counter()
def walk(o,p):
    if isinstance(o,dict):
        for k,v in o.items(): walk(v,p+[k])
    elif isinstance(o,list):
        types['list']+=1
        for i,v in enumerate(o): walk(v,p+[i])
    else:
        types[type(o).__name__]+=1
        flat.append((p,o))
walk(d,[])
print(types,len(flat))
uniq=collections.OrderedDict()
for p,v in flat:
    if isinstance(v,str): uniq.setdefault(v,len(uniq))
print('unique',len(uniq),sum(len(v) for v in uniq))
json.dump([ [p,v] for p,v in flat],open('flat.json','w',encoding='utf-8'),ensure_ascii=False)
vals=list(uniq)
json.dump(vals,open('uniq.json','w',encoding='utf-8'),ensure_ascii=False)
def esc(v):
    return v.replace('\\','\\\\').replace('\n','\\n').replace('\t','\\t')
cur=[];n=0;ci=0
def flush():
    global cur,n,ci
    if cur:
        open(f'ui_in_{ci:02d}.txt','w',encoding='utf-8',newline='\n').write(''.join(cur)); ci+=1
    cur=[];n=0
for i,v in enumerate(vals):
    line=f"{i}\t"+esc(v)+"\n"
    cur.append(line);n+=len(line)
    if n>20000: flush()
flush()
print(ci,'chunks')
