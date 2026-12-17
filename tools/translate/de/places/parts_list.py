import json,re,collections
k=list(json.load(open('ui/src/i18n/places/es.json',encoding='utf-8')).keys())
c=collections.Counter()
for t in k:
    for p in re.split(r"[(),/]",t):
        p=p.strip()
        if p:c[p]+=1
print(len(k),len(c))
open('tools/translate/de/places/parts_all.txt','w',encoding='utf-8').write("\n".join(f"{n}\t{p}" for p,n in sorted(c.items(),key=lambda x:(-x[1],x[0]))))
