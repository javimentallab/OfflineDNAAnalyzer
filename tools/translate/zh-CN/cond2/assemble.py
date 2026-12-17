import sys,glob,re
sys.path.insert(0,'.')
import rules2
src=[l.rstrip('\n').split('\t') for l in open('../../../../crates/dna-health/data/conditions/es.tsv',encoding='utf8') if not l.startswith('#') and l.strip()]
part=src[2600:5200]
hand={}
for f in sorted(glob.glob('b*.txt')):
    for l in open(f,encoding='utf8'):
        l=l.rstrip('\n')
        if l: i,t=l.split('|',1); hand[int(i)]=t
out=[];bad=0
for n,row in enumerate(part,1):
    k=row[0]
    t=hand.get(n) or rules2.tr(k)
    if not t: print('MISSING',n,k); bad+=1; continue
    t=t.replace('%3B',';')
    if '\t' in t or '\n' in t or not t.strip(): print('BAD',n); bad+=1
    out.append(f'{k}\t{t}')
assert len(out)==2600 and not bad
open('../conditions_part2.tsv','w',encoding='utf8',newline='\n').write('\n'.join(out)+'\n')
# english leftovers
for n,l in enumerate(out,1):
    v=l.split('\t')[1]
    if re.search(r'[a-z]{5,}',v): print('LATIN',n,l)
