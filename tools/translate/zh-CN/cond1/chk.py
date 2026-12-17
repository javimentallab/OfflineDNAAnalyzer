import sys,re
sys.path.insert(0,'.')
import rules
# usage: chk.py lo hi  -> merges b*.txt hand files, applies rules for gaps, prints missing keys for range
lo,hi=int(sys.argv[1]),int(sys.argv[2])
keys={}
for l in open('keys.txt',encoding='utf8'):
    i,k=l.rstrip('\n').split('|',1); keys[int(i)]=k
hand={}
import glob
for f in sorted(glob.glob('b*.txt')):
    for l in open(f,encoding='utf8'):
        l=l.rstrip('\n')
        if not l: continue
        i,t=l.split('|',1); hand[int(i)]=t
miss=[]
for i in range(lo,hi+1):
    if i in hand: continue
    t=rules.tr(keys[i])
    if t: hand[i]=t
    else: miss.append(i)
for i in miss: print(f'{i}|{keys[i]}')
print('missing',len(miss),file=sys.stderr)
