import sys,re
sys.path.insert(0,'.')
import pat
rows=[l.rstrip('\n').split('\t')[0] for l in open('../../../../crates/dna-health/data/conditions/es.tsv',encoding='utf8') if l.strip() and not l.startswith('#')]
keys=rows[5200:]
open('keys.txt','w',encoding='utf8',newline='\n').write('\n'.join(keys)+'\n')
N=8; sz=-(-len(keys)//N)
tot=0
for n in range(N):
    ch=keys[n*sz:(n+1)*sz]
    # solo las no cubiertas por pat
    todo=[(i+1,k) for i,k in enumerate(ch) if not pat.auto(k)]
    tot+=len(todo)
    open(f'k_{n:02d}','w',encoding='utf8',newline='\n').write('\n'.join(ch)+'\n')
    open(f'w_{n:02d}.txt','w',encoding='utf8',newline='\n').write(''.join(f'{i}|{k}\n' for i,k in todo))
print(len(keys),sz,tot)
