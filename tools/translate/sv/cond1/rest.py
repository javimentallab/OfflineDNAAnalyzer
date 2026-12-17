import sys
sys.path.insert(0,'.')
from rules import rule
a,b=int(sys.argv[1]),int(sys.argv[2])
L=[l.split('\t')[0] for l in open('src.tsv',encoding='utf8').read().split('\n') if l][a-1:b]
for k in L:
    if rule(k) is None: print(k)
