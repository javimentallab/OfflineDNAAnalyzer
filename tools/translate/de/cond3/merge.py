import glob
root='<repo>/'
rows=[l.rstrip('\n').split('\t') for l in open(root+'crates/dna-health/data/conditions/es.tsv',encoding='utf-8') if not l.startswith('#') and l.strip()][5200:]
keys=[r[0] for r in rows]
out={}
for f in sorted(glob.glob(root+'tools/translate/de/cond3/out_*.txt')):
    for l in open(f,encoding='utf-8'):
        l=l.rstrip('\n')
        if not l: continue
        n,v=l.split('|',1); n=int(n)
        if n in out: print('dup',n)
        out[n]=v
bad=0
if sorted(out)!=list(range(1,len(keys)+1)): print('missing',sorted(set(range(1,len(keys)+1))-set(out))[:20]); bad=1
res=[]
for i,k in enumerate(keys,1):
    v=out.get(i,'')
    if not v.strip() or '\t' in v or '%3B' in v or '\r' in v: print('bad',i); bad=1
    if v==k and len(k)>25: print('same',i,v)
    res.append(k+'\t'+v+'\n')
print(len(keys))
if not bad:
    open(root+'tools/translate/de/conditions_part3.tsv','w',encoding='utf-8',newline='\n').write(''.join(res)); print('ok',len(res))
