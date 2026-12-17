import json,re,sys,collections
sys.path.insert(0,'.')
import build as B
c=collections.Counter()
for k in B.keys:
    B.state['mode']=B.guess(k)
    for p in re.split(r'[(),;/]',k):
        for w in p.split():
            c[w]+=1
lo,hi=int(sys.argv[1]),int(sys.argv[2])
items=[(w,n) for w,n in c.most_common() if n>=1]
out=[]
for w,n in items[lo:hi]:
    # translation in 'en' & key-mode independent: show en-mode
    B.state['mode']='en'
    out.append(f"{w}={B.tr_word(w)}")
print(' | '.join(out))
