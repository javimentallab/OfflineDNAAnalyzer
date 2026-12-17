import json,re,collections,sys
k=json.load(open('auto_ar.json',encoding='utf8'))
c=collections.Counter()
for x,y in k.items():
    a=[p.strip() for p in re.split(r'[(),/]',x)]; b=[p.strip() for p in re.split(r'[(),/]',y)]
    if len(a)!=len(b): continue
    for p,q in zip(a,b):
        if p and p==q and re.search('[A-Za-z]',p): c[p]+=1
min_n=int(sys.argv[1]); 
items=sorted(((p,n) for p,n in c.items() if n>=min_n),key=lambda x:-x[1])
print(len(c),len(items),file=sys.stderr)
print('|'.join(f"{p}" for p,n in items))
