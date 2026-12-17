import sys
sys.path.insert(0,'.')
from rules2 import rule
S=[l.split('\t')[0] for l in open('src.tsv',encoding='utf8').read().split('\n') if l]
man=[]
for i in range(1,9): man+=open(f'b0{i}.txt',encoding='utf8').read().split('\n')[:-1]
it=iter(man);out=[]
for s in S:
    r=rule(s)
    if r is None: r=next(it)
    out.append((s,r))
assert next(it,None) is None
es=[l for l in open('../../../../crates/dna-health/data/conditions/es.tsv',encoding='utf8').read().split('\n') if l and not l.startswith('#')][5200:]
assert [l.split('\t')[0] for l in es]==S
bad=[(s,t) for s,t in out if not t.strip() or '\t' in t or t!=t.strip()]
print(len(out),'bad',bad[:5])
for s,t in out:
    if '%3B' in s and ';' not in t: print('3B',s)
open('../conditions_part3.tsv','w',encoding='utf8',newline='\n').write(''.join(f'{s}\t{t}\n' for s,t in out))
