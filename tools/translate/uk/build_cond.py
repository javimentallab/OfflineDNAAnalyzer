import glob,re
rows=[l.rstrip('\n').split('\t') for l in open('../../../crates/dna-health/data/conditions/es.tsv',encoding='utf-8') if l.strip()]
tr={}
for f in sorted(glob.glob('out/cond_*.txt')):
    for l in open(f,encoding='utf-8'):
        l=l.rstrip('\n')
        if not l: continue
        i,t=l.split('|',1); tr[int(i)]=t
fx=[l.rstrip('\n').split('\t') for l in open('fixes.txt',encoding='utf-8') if l.strip()]
cyr=re.compile('[Ѐ-ӿ]')
out=[];bad=0
for i,r in enumerate(rows):
    if i not in tr: continue
    t=tr[i].strip()
    for a,b in fx: t=t.replace(a,b)
    if not t or '\t' in t: bad+=1; continue
    out.append(r[0]+'\t'+t+'\n')
open('../../../crates/dna-health/data/conditions/uk.tsv','w',encoding='utf-8',newline='\n').write(''.join(out))
print('conditions written',len(out),'of',len(rows),'bad',bad)
