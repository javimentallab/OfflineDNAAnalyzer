import os
os.chdir(os.path.dirname(os.path.abspath(__file__)))
D='../../../crates/dna-haplo/data/'
tr={}
for l in open('ori_out.txt',encoding='utf-8').read().split('\n'):
    if l:
        p=l.split('\t'); p+=['']*(4-len(p)); tr[int(p[0])]=p[1:]
rows=[];n=0
for kind,f in [('mt','origins_mt.tsv'),('y','origins_y.tsv')]:
    for l in open(D+f,encoding='utf-8').read().split('\n'):
        if not l or l.startswith('#'): continue
        p=l.split('\t'); t=tr[n]; n+=1
        rows.append('\t'.join([kind,p[0],t[0],t[1],t[2]]))
assert n==len(tr)==83
open(D+'origins/id.tsv','wb').write(('\n'.join(rows)+'\n').encode('utf-8'))
nl=open(D+'origins/nl.tsv',encoding='utf-8').read().split('\n')
a=[l.split('\t')[:2] for l in nl if l]; b=[l.split('\t')[:2] for l in rows]
print(a==b, all(len(l.split('\t'))==5 for l in rows))
