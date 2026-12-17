import sys
sys.path.insert(0,'.')
import rules
lo,hi=int(sys.argv[1]),int(sys.argv[2])
L=[l.rstrip('\n') for l in open('keys.txt',encoding='utf8')][lo-1:hi]
for l in L:
    i,k=l.split('|',1)
    if not rules.tr(k): print(l)
