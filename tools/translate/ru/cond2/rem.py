import sys
sys.path.insert(0,'.')
from auto import auto
a,b=int(sys.argv[1]),int(sys.argv[2])
for l in open('keys.txt',encoding='utf-8'):
    n,k=l.rstrip('\n').split('\t',1)
    if a<=int(n)<=b and not auto(k): print(n+'\t'+k)
