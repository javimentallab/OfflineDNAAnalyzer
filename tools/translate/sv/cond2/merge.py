import sys,re
sys.path.insert(0,'.')
from rules import rule
src=[l.split('\t') for l in open('src.tsv',encoding='utf8').read().split('\n') if l]
keys=[s[0] for s in src]
assert len(keys)==2600
man=[]
for i in range(1,7):
    man+=open(f'o{i}.txt',encoding='utf8').read().split('\n')[:-1]
ins=[]
for i in range(1,7): ins+=open(f'in{i}.txt',encoding='utf8').read().split('\n')[:-1]
assert len(man)==len(ins),(len(man),len(ins))
d=dict()
it=iter(zip(ins,man))
out=[]
for k in keys:
    r=rule(k)
    if r is None:
        kk,v=next(it); assert kk==k,(kk,k); r=v
    out.append(r)
fix={'FANCGTT-relaterade sjukdomar':'FANCG\T\T-relaterade sjukdomar'}
out=[fix.get(v,v) for v in out]
bad=0
for k,v in zip(keys,out):
    if not v.strip() or '\t' in v or '\r' in v: print('BAD',k,v); bad+=1
    if sorted(re.findall(r'\d+',k))!=sorted(re.findall(r'\d+',v)): print('NUM',k,'|',v); bad+=1
    for t in re.findall(r'[A-Z][A-Z0-9]{2,}',k):
        if re.search(r'\d',t) and t not in v: print('TOK',t,'|',k,'|',v); bad+=1; break
open('../conditions_part2.tsv','w',encoding='utf8',newline='\n').write(''.join(f'{k}\t{v}\n' for k,v in zip(keys,out)))
print('ok',len(out),bad)
