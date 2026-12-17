import os
os.chdir(os.path.dirname(os.path.abspath(__file__)))
raw=open('../../../crates/dna-health/data/fda/es.tsv','rb').read().decode('utf-8')
L=raw.split('\n')
tr={}
for line in open('fda_out.txt',encoding='utf-8').read().split('\n'):
    if line: k,_,v=line.partition('\t'); tr[int(k)]=v
out=[]
for i,l in enumerate(L):
    if l=='': out.append(''); continue
    p=l.split('\t'); assert len(p)==2
    out.append(p[0]+'\t'+tr[i])
assert len(tr)==sum(1 for l in L if l)
open('../../../crates/dna-health/data/fda/id.tsv','wb').write('\n'.join(out).encode('utf-8'))
print(len(tr))
