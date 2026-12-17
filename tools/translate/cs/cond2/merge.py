import sys,re
sys.path.insert(0,'.')
import pat
# usage: merge.py N  -> builds o_NN.txt (325 lines values) and reports missing
n=int(sys.argv[1]); nn=f'{n:02d}'
keys=open(f'k_{nn}',encoding='utf8').read().split('\n')
if keys and keys[-1]=='': keys.pop()
man={}
for l in open(f't_{nn}.txt',encoding='utf8').read().split('\n'):
    if not l.strip(): continue
    i,v=l.split('|',1); man[int(i)]=v
out=[];miss=[]
for i,k in enumerate(keys,1):
    v=man.get(i) or pat.auto(k)
    if not v: miss.append((i,k)); v=''
    out.append(v)
for i,k in miss: print('FALTA',i,k)
extra=[i for i in man if i>len(keys)]
if extra: print('EXTRA',extra)
open(f'o_{nn}.txt','w',encoding='utf8',newline='\n').write('\n'.join(out)+'\n')
print(nn,len(keys),'missing',len(miss))
