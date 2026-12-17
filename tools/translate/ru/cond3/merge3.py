import sys, glob, re
import os; sys.path.insert(0,os.getcwd())
from auto import auto
keys=[l.rstrip('\n').split('\t',1) for l in open('keys.txt',encoding='utf-8')]
man={}
for f in sorted(glob.glob('v0*.txt')):
    for l in open(f,encoding='utf-8'):
        l=l.rstrip('\n')
        if not l: continue
        n,v=l.split('\t',1); man[int(n)]=v
out=[];miss=[];bad=[]
for n,k in keys:
    n=int(n)
    v=man.get(n) or auto(k)
    if not v: miss.append((n,k)); continue
    v=v.strip()
    if '\t' in v or '%3B' in v: bad.append(n)
    out.append(f"{k}\t{v}")
print('miss',len(miss),miss[:20]); print('bad',bad); print(len(out))
if not miss:
    open('../conditions_part3.tsv','w',encoding='utf-8',newline='\n').write('\n'.join(out)+'\n')
