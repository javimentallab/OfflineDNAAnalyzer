import sys,re,json
sys.argv=['x']
src=open('translate_de.py',encoding='utf-8').read().split("keys = list(")[0]
exec(src)
import collections
c=collections.Counter()
keys=list(json.load(open(os.path.join(root,"ui","src","i18n","places","es.json"),encoding="utf-8")).keys())
for t in keys:
    for p in re.split(r"[(),/]",t):
        p=p.strip()
        if not p: continue
        # strip kind
        core=p
        for en,tr in SUFFIX:
            if p.endswith(" "+en) and len(p)>len(en)+1:
                core=p[:-len(en)-1].strip();break
        else:
            for en,tr in PREFIX:
                if p.startswith(en+" "):
                    core=p[len(en)+1:];break
        c[core]+=1
names=sorted(c,key=lambda x:x.lower())
open('cores.txt','w',encoding='utf-8').write("\n".join(names))
print(len(names))
