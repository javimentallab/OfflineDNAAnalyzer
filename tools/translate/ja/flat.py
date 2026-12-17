import json,sys
d=json.load(open('../../../ui/src/i18n/locales/en.json',encoding='utf-8'))
out=[]
def walk(o,p):
    if isinstance(o,dict):
        for k,v in o.items(): walk(v,p+[k])
    elif isinstance(o,list):
        for i,v in enumerate(o): walk(v,p+[i])
    else: out.append((p,o))
walk(d,[])
print(len(out), sum(len(v) for p,v in out if isinstance(v,str)))
types=set(type(v).__name__ for p,v in out); print(types)
# write numbered lines chunks of ~ 14000 chars
import os
cur=[];n=0;ci=0
def flush():
    global cur,ci
    if cur:
        open(f'ui_in_{ci:02d}.txt','w',encoding='utf-8',newline='\n').write('\n'.join(cur)+'\n'); ci+=1; cur=[]
size=0
for i,(p,v) in enumerate(out):
    if not isinstance(v,str): continue
    s=v.replace('\n','\n')
    cur.append(f'{i}\t{s}'); size+=len(s)
    if size>16000: flush(); size=0
flush(); print(ci)
json.dump([p for p,v in out],open('ui_paths.json','w'))
