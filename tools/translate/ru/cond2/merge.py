import sys,re
sys.path.insert(0,'.')
from auto import auto
import glob
tr={}
for f in sorted(glob.glob('v0*.txt'))+['hb_out.txt']:
    pass
# hb handled via v004; v006 for HPRT/HP
for f in sorted(glob.glob('v0*.txt')):
    for l in open(f,encoding='utf8'):
        l=l.rstrip('\n')
        if not l: continue
        n,v=l.split('\t',1); tr[int(n)]=v
keys=[l.rstrip('\n').split('\t',1) for l in open('keys.txt',encoding='utf8')]
out=[];miss=[]
for n,k in keys:
    n=int(n)
    v=tr.get(n) or auto(k)
    if not v: miss.append((n,k)); continue
    out.append((k,v))
print('miss',len(miss),miss[:40])
if not miss:
    open('../conditions_part2.tsv','w',encoding='utf8',newline='\n').write(''.join(f'{k}\t{v}\n' for k,v in out))
