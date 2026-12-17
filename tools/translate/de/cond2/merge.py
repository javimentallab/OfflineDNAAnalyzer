import re
root='<repo>/'
keys=[l.rstrip('\n') for l in open(root+'tools/translate/de/cond2/keys.txt',encoding='utf-8')]
rows=[l.rstrip('\n').split('\t') for l in open(root+'crates/dna-health/data/conditions/es.tsv',encoding='utf-8') if not l.startswith('#') and l.strip()][2600:5200]
assert [r[0] for r in rows]==keys
out={}
for i in range(8):
    for l in open(root+'tools/translate/de/cond2/out_%d.txt'%i,encoding='utf-8'):
        l=l.rstrip('\n')
        if not l: continue
        n,v=l.split('|',1); out[int(n)]=v
bad=0
if sorted(out)!=list(range(1,2601)): print('missing',sorted(set(range(1,2601))-set(out))[:20]); bad=1
res=[]
for i,k in enumerate(keys,1):
    v=out.get(i,'')
    if not v.strip() or '\t' in v or '%3B' in v: print('bad',i); bad=1
    if v==k and len(k)>25: print('same',i,v)
    # sanity: dec key ; count
    res.append(k+'\t'+v+'\n')
if not bad:
    open(root+'tools/translate/de/conditions_part2.tsv','w',encoding='utf-8',newline='\n').write(''.join(res)); print('ok',len(res))
