import sys
R='<repo>/'
m={}
for l in open('fda_names.txt',encoding='utf8'):
    l=l.rstrip('\n')
    if '||' in l:
        a,b=l.split('||',1); m[a]=b
rows=[l.rstrip('\n').split('\t') for l in open(R+'crates/dna-health/data/fda/es.tsv',encoding='utf8') if l.strip()]
out=[]; same=[]
for r in rows:
    k=r[0]
    if k not in m: same.append(k)
    out.append(k+'\t'+m.get(k,k))
open(R+'crates/dna-health/data/fda/nb.tsv','w',encoding='utf8',newline='\n').write('\n'.join(out)+'\n')
print(len(out),'not translated(kept):',[s for s in same if len(s)>30 or ' ' in s])
