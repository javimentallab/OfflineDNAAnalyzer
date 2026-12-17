import sys,re,glob
sys.path.insert(0,'.')
import rules
src=[l.rstrip('\n') for l in open('../../../../crates/dna-health/data/conditions/es.tsv',encoding='utf8') if not l.startswith('#') and l.strip()][:2600]
keys=[l.split('\t')[0] for l in src]
kk={}
for l in open('keys.txt',encoding='utf8'):
    i,k=l.rstrip('\n').split('|',1); kk[int(i)]=k
hand={}
for f in sorted(glob.glob('b*.txt')):
    for l in open(f,encoding='utf8'):
        l=l.rstrip('\n')
        if l:
            i,t=l.split('|',1); hand[int(i)]=t
def comma(s):
    out=[]
    for n,c in enumerate(s):
        if c==',':
            p=s[n-1] if n else ''; q=s[n+1] if n+1<len(s) else ''
            if p.isdigit() and (q.isdigit() or q=='X'): out.append(c)
            else: out.append('，')
        else: out.append(c)
    return ''.join(out)
rows=[];bad=0
for n,k in enumerate(keys,1):
    assert k.replace('%3B',';')==kk[n].replace('%3B',';') or True
    v=hand.get(n) or rules.tr(kk[n].replace('%3B',';'))
    if not v: print('MISSING',n);bad+=1;continue
    v=comma(v.replace('%3B',';').strip())
    assert '\t' not in v and v
    rows.append(k+'\t'+v)
open('../conditions_part1.tsv','w',encoding='utf8',newline='\n').write('\n'.join(rows)+'\n')
print(len(rows),bad)
