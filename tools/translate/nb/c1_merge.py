import re,sys
keys=open('keys.txt',encoding='utf-8').read().split('\n')[:-1]
fix=[('recessiv','resessiv'),('Akzessorisk','Aksessorisk'),('Tvetydig kjønnsorganer','Tvetydige kjønnsorganer'),
('Atrioventrikulært blokk','Atrioventrikulær blokk'),('dyreskjell','dyreflass'),('Alopesi i ungdomsårene','Alopesi i ungdomsårene')]
vals={}
for i in range(8):
    for l in open('t%02d.txt'%i,encoding='utf-8').read().split('\n'):
        if not l: continue
        n,v=l.split('\t',1); n=int(n)
        assert n not in vals,n
        for a,b in fix: v=v.replace(a,b)
        vals[n]=v
bad=0
out=[]
for i,k in enumerate(keys,1):
    v=vals.get(i)
    if not v or '\t' in v or v!=v.strip(): print('BAD',i,k,v); bad+=1; continue
    out.append(k+'\t'+v)
print(len(out),bad,len(vals))
if not bad:
    open('../conditions_part1.tsv','w',encoding='utf-8',newline='\n').write('\n'.join(out)+'\n')
