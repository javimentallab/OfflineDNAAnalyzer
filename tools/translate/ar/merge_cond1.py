import re,sys
base='<repo>/tools/translate/ar/cond1/'
rows=[]
for i in range(7):
    keys=open(base+'in_%d.txt'%i,encoding='utf-8').read().split('\n')[:-1]
    out={}
    for l in open(base+'out_%d.txt'%i,encoding='utf-8').read().split('\n'):
        if not l: continue
        n,v=l.split('|',1); out[int(n)]=v
    assert len(out)==len(keys),(i,len(out),len(keys))
    for j,k in enumerate(keys,1):
        v=out[j].strip()
        assert v and '\t' not in v,(i,j)
        rows.append((k,v))
assert len(rows)==2600
es=[l.split('\t')[0] for l in open('<repo>/crates/dna-health/data/conditions/es.tsv',encoding='utf-8') if not l.startswith('#') and l.strip()][:2600]
assert es==[k for k,_ in rows]
with open('<repo>/tools/translate/ar/conditions_part1.tsv','w',encoding='utf-8',newline='\n') as f:
    for k,v in rows: f.write(k+'\t'+v+'\n')
lat=[(k,v) for k,v in rows if not re.search('[\u0600-\u06FF]',v)]
print('ok',len(rows),'sin árabe:',lat[:10])
