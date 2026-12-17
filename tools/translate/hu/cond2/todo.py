import sys,glob,os
n=sys.argv[1]
d={}
for f in glob.glob(f'rule_{n}.txt')+glob.glob(f'out_{n}*.txt'):
    for l in open(f,encoding='utf8'):
        a=l.rstrip('\n').split('\t')
        if len(a)==2:d[a[0]]=1
for l in open(f'in_{n}.txt',encoding='utf8'):
    a=l.rstrip('\n').split('\t')
    if a[0] not in d: print('\t'.join(a))
