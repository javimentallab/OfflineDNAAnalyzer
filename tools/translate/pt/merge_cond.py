import sys; sys.path.insert(0, ".")
import sys
from condrules import R
n=sys.argv[1]
a=open(f'cond/in_{n}.txt',encoding='utf-8').read().splitlines()
m=open(f'cond/man_{n}.txt',encoding='utf-8').read().splitlines()
it=iter(m); out=[]
for x in a:
    r=R(x)
    out.append(r if r is not None else next(it))
assert next(it,None) is None, 'sobran lineas manuales'
open(f'cond/out_{n}.txt','w',encoding='utf-8',newline='\n').write('\n'.join(out)+'\n')
print('ok',len(out))
