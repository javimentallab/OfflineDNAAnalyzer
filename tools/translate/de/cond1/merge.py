import re,sys
root='<repo>/'
rows=[l.rstrip('\n').split('\t') for l in open(root+'crates/dna-health/data/conditions/es.tsv',encoding='utf-8') if not l.startswith('#') and l.strip()][:2600]
out={}
for i in range(7):
    for l in open(root+'tools/translate/de/cond1/out_%02d.txt'%i,encoding='utf-8'):
        l=l.rstrip('\n')
        if not l: continue
        n,v=l.split('\t',1); out[int(n)]=v
bad=0
if sorted(out)!=list(range(1,2601)): print('missing',set(range(1,2601))-set(out)); bad=1
res=[]
for i,r in enumerate(rows,1):
    v=out.get(i,'')
    if not v.strip() or '\t' in v: print('bad',i); bad=1
    if v==r[0] and not re.search(r'[a-z]{4}',v) is None and len(r[0])>25: print('same',i,v)
    res.append(r[0]+'\t'+v+'\n')
if not bad:
    open(root+'tools/translate/de/conditions_part1.tsv','w',encoding='utf-8',newline='\n').write(''.join(res))
    print('ok',len(res))
