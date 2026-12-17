import re,sys,glob
keys=open('keys.txt',encoding='utf-8').read().split('\n')[:-1]
vals={}
for f in sorted(glob.glob('v00*.txt')):
    for l in open(f,encoding='utf-8').read().split('\n'):
        if not l: continue
        n,v=l.split('|',1); n=int(n)
        assert n not in vals,n
        vals[n]=v
assert len(keys)==2600
miss=[i for i in range(1,2601) if i not in vals]
assert not miss,miss[:10]
sfx={'dominant':'autosomal dominan','recessive':'autosomal resesif','semidominant':'autosomal semidominan','dominant and autosomal recessive':'autosomal dominan dan autosomal resesif'}
def rule(k):
    m=re.match(r'^(?:autosomal (dominant and autosomal recessive|dominant|recessive|semidominant) )?(.+?)-related disorders\.?$',k,re.I)
    if not m: raise Exception('no rule: '+k)
    g=m.group(2)
    s=m.group(1)
    r='Gangguan terkait '+g
    if s: r+=' '+sfx[s.lower()]
    return r
out=[]
bad=0
for i,k in enumerate(keys,1):
    v=vals[i]
    if v=='~': v=rule(k)
    v=v.strip()
    if not v or '\t' in v: print('bad',i); bad+=1
    kk=k
    out.append(kk+'\t'+v)
open('../conditions_part1.tsv','w',encoding='utf-8',newline='\n').write('\n'.join(out)+'\n')
print(len(out),bad)
