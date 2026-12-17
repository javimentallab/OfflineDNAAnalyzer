import json,re,os
b=r'<repo>'
d=json.load(open(b+r'\ui\src\i18n\locales\en.json',encoding='utf8'))
fl=[]
def w(o,p):
    if isinstance(o,dict):
        for k,v in o.items(): w(v,p+[k])
    else: fl.append(('.'.join(p),o))
w(d,[])
ks=set(k for k,v in fl)
keep=[(k,v) for k,v in fl if not (k.endswith('_one') and k[:-4]+'_other' in ks)]
print(len(fl),len(keep))
assert not any('\t' in v or chr(92)+'n' in v for k,v in keep)
os.makedirs(b+r'\tools\translate\vi\ui',exist_ok=True)
chunk=[];size=0;n=0;idx=0
def flush():
    global chunk,size,n
    if chunk:
        open(b+rf'\tools\translate\vi\ui\in_{n:02d}.txt','w',encoding='utf8',newline='\n').write(''.join(chunk))
        n+=1;chunk=[];size=0
for k,v in keep:
    vv=v.replace(chr(10),chr(92)+'n')
    line=f"{idx}\t{k}\t{vv}\n"
    chunk.append(line);size+=len(line);idx+=1
    if size>14000: flush()
flush()
print(n,'chunks')
json.dump([k for k,v in keep],open(b+r'\tools\translate\vi\ui\keys.json','w'))
