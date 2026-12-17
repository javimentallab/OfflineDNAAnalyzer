import json,collections,os
src='../../../ui/src/i18n/locales/en.json'
d=json.load(open(src,encoding='utf-8'),object_pairs_hook=collections.OrderedDict)
leaves=[]
def walk(o,p):
    if isinstance(o,dict):
        for k,v in o.items(): walk(v,p+[k])
    else: leaves.append((p,o))
walk(d,[])
items=[] # (id,key,text)
meta=[]  # structure: list of (path, ids)
for i,(p,v) in enumerate(leaves):
    k=p[-1]
    esc=json.dumps(v,ensure_ascii=False)[1:-1]
    key='.'.join(p[-2:]) if len(p)>1 else p[0]
    items.append((str(i),key,esc))
    if k.endswith('_other') and p[:-1] and leaves[i-1][0][-1]==k[:-6]+'_one':
        base=k[:-6]
        items.append((f'{i}f',key.replace('_other','_few'),esc))
        items.append((f'{i}m',key.replace('_other','_many'),esc))
os.makedirs('in',exist_ok=True)
chunk=[];size=0;n=0
def flush():
    global chunk,size,n
    if chunk:
        open(f'in/ui_{n:02d}.txt','w',encoding='utf-8',newline='\n').write('\n'.join(chunk)+'\n'); n+=1; chunk=[];size=0
for id_,key,t in items:
    line=f'{id_}|{key}|{t}'
    chunk.append(line); size+=len(line)
    if size>30000: flush()
flush()
print(n,len(items))
