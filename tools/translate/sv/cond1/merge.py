import sys,re
sys.path.insert(0,'.')
from rules import rule
keys=[l.split('\t')[0] for l in open('src.tsv',encoding='utf8').read().split('\n') if l]
assert len(keys)==2600
def rd(f): return open(f,encoding='utf8').read().split('\n')[:-1]
out=[]
out+=rd('b1.txt'); out+=rd('b2.txt')
assert len(out)==700,len(out)
for f,a,b in [('b3.txt',701,1100),('b4.txt',1101,1500),('b5.txt',1501,1900),('b6.txt',1901,2300),('b7.txt',2301,2600)]:
    man=rd(f); i=0
    for k in keys[a-1:b]:
        r=rule(k)
        if r is None: r=man[i]; i+=1
        out.append(r)
    assert i==len(man),(f,i,len(man))
assert len(out)==2600
bad=0
for k,v in zip(keys,out):
    if not v.strip() or '\t' in v or '\r' in v: print('BAD',k,v); bad+=1
open('../conditions_part1.tsv','w',encoding='utf8',newline='\n').write(''.join(f'{k}\t{v}\n' for k,v in zip(keys,out)))
print('ok',len(out),bad)
