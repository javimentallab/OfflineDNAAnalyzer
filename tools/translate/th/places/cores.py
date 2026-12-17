import sys,re,json,collections,os
src=open('translate_th.py',encoding='utf-8').read().split("keys = list(")[0]
exec(src)
c=collections.Counter(); first=collections.Counter()
keys=list(json.load(open(os.path.join(root,"ui","src","i18n","places","es.json"),encoding="utf-8")).keys())
for t in keys:
    if t in WHOLE: continue
    ps=[p.strip() for p in re.split(r"[(),/]",t)]
    # position: index 0 = site name
    for i,p in enumerate(ps):
        if not p: continue
        core=p
        for en,tr in SUFFIX:
            if p.endswith(" "+en) and len(p)>len(en)+1:
                core=p[:-len(en)-1].strip();break
        else:
            for en,tr in PREFIX:
                if p.startswith(en+" "):
                    core=p[len(en)+1:];break
        if core in PARTS or core in NAMES or core in COUNTRIES: continue
        c[(core)]+=1
        if i==0: first[core]+=1
with open('cores_freq.local.tsv','w',encoding='utf-8',newline='\n') as f:
    for k,v in sorted(c.items(),key=lambda x:(-x[1],x[0])):
        f.write(f"{v}\t{first[k]}\t{k}\n")
print(len(c), sum(1 for k,v in c.items() if v>=2), sum(1 for k,v in c.items() if v>=3))
