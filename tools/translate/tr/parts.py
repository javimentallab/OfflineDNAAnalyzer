import json,re,collections
root='<repo>/'
es=json.load(open(root+'ui/src/i18n/places/es.json',encoding='utf-8'))
sp=re.compile(r'([(),])')
pairs=collections.Counter();bad=0
for k,v in es.items():
    a=[x for x in sp.split(k)];b=[x for x in sp.split(v)]
    if len(a)!=len(b): bad+=1; continue
    for x,y in zip(a,b):
        if x in '(),' : continue
        x=x.strip();y=y.strip()
        if x and x!=y: pairs[x]+=1
print(len(es),'mismatch',bad,'unique parts differing',len(pairs), sum(len(x) for x in pairs))
lst=sorted(pairs)
json.dump(lst,open('pl/parts.json','w',encoding='utf-8'),ensure_ascii=False)
import sys
if len(sys.argv)>1:
    a,b=int(sys.argv[1]),int(sys.argv[2])
    for i in range(a,min(b,len(lst))): print(f'{i}|{lst[i]}')
