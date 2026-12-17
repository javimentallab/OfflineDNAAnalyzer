import re,sys
base='tools/translate/ar/cond2/'
L=[l.rstrip('\n') for l in open('crates/dna-health/data/conditions/es.tsv',encoding='utf8') if not l.startswith('#') and l.strip()]
keys=[l.split('\t')[0] for l in L[2600:5200]]
vals={}
for i in range(7):
    for l in open(base+f'out_{i}.txt',encoding='utf8'):
        l=l.rstrip('\n')
        if not l: continue
        a,v=l.split('|',1); a=int(a)
        assert a not in vals,a
        vals[a]=v
assert sorted(vals)==list(range(1,2601)),(len(vals))
out=[]
bad=[]
for n,k in enumerate(keys,1):
    v=vals[n].strip()
    if '\t' in v or not v: bad.append(n)
    if not re.search(r'[؀-ۿ]',v): bad.append(('noarab',n,v))
    out.append(k+'\t'+v)
print(bad[:50],len(bad))
open('tools/translate/ar/conditions_part2.tsv','w',encoding='utf8',newline='\n').write('\n'.join(out)+'\n')
