import json,collections,glob
OD=collections.OrderedDict
d=json.load(open('../../../ui/src/i18n/locales/en.json',encoding='utf-8'),object_pairs_hook=OD)
cur=OD()
def walk(o,p):
    if isinstance(o,dict):
        for k,v in o.items(): walk(v,p+[k])
    else: cur['.'.join(map(str,p))]=v if False else o
walk(d,[])
# old: from in/ files: need full key; dump had only last2. rebuild old order from keys tail
old=[]
for f in sorted(glob.glob('in/ui_*.txt')):
    for l in open(f,encoding='utf-8'):
        l=l.rstrip('\n'); i,k,t=l.split('|',2)
        if i[-1] in 'fm' : continue
        old.append((i,k,t))
print(len(old),len(cur))
import itertools
curl=list(cur.items())
# match by tail key + text
oi=0
added=[];removed=[];changed=[]
ci=0
def tail(k):
    p=k.split('.'); return '.'.join(p[-2:]) if len(p)>1 else p[0]
ok={ (tail(k),json.dumps(v,ensure_ascii=False)[1:-1]) for k,v in curl}
ol={ (k,t) for i,k,t in old}
print('in old not in new',len(ol-ok)); 
for x in sorted(ol-ok)[:40]: print(' -',x[0],x[1][:80])
print('in new not in old',len(ok-ol))
for x in sorted(ok-ol)[:60]: print(' +',x[0],x[1][:100])
