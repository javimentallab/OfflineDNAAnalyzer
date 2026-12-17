import sys
n=sys.argv[1]
r={l.split('\t')[0] for l in open(f'rule_{n}.txt',encoding='utf8') if l.strip()}
for l in open(f'in_{n}.txt',encoding='utf8'):
    a=l.rstrip('\n').split('\t')
    if a[0] not in r: print(a[0]+'\t'+a[1])
