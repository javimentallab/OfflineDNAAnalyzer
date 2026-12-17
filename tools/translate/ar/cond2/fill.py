import sys,re
n=sys.argv[1]; i=int(n)
keys={}
for l in open(f'in_{n}.txt',encoding='utf8'):
    a,b=l.rstrip('\n').split('\t',1); keys[int(a)]=b
def title(k):
    k=k.replace('%3B',';')
    small={'OF','DE','LA'}
    out=[]
    for w in k.split(' '):
        if w=='HEMOGLOBIN' or w=='HPRT': continue
        out.append(w if w in('OF',) and False else (w.lower() if w in small and out else w[:1]+w[1:].lower() if not re.match(r'^[A-Z]\.?$|^\(?[A-Z]\)?$',w) else w))
    s=' '.join(out)
    s=re.sub(r"([-(])([a-z])",lambda m:m.group(1)+m.group(2).upper(),s)
    s=re.sub(r'\bSt\.',"St.",s)
    return s
res=[]
for l in open(f'out_{n}.src' if len(sys.argv)<3 else sys.argv[2],encoding='utf8'):
    l=l.rstrip('\n')
    if not l: continue
    a,v=l.split('|',1); a=int(a)
    if v=='@T': v='هيموغلوبين '+title(keys[a])
    elif v=='@P': v='HPRT '+title(keys[a])
    res.append(f'{a}|{v}')
open(f'out_{n}.txt','w',encoding='utf8',newline='\n').write('\n'.join(res)+'\n')
