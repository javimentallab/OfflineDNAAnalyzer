import os
here=os.path.dirname(os.path.abspath(__file__))
root=os.path.normpath(os.path.join(here,'..','..','..'))
secs={};cur=None
for l in open(os.path.join(here,'kv_out.txt'),encoding='utf-8'):
    l=l.rstrip('\n')
    if l.startswith('@'): cur=l[1:]; secs[cur]=[]; continue
    if l: secs[cur].append(l)
def build(name,src,dst):
    es=[l.rstrip('\n') for l in open(os.path.join(root,src),encoding='utf-8') if l.strip()]
    mine={}
    heads=[]
    for l in secs[name]:
        if l.startswith('#'): heads.append(l); continue
        k,v=l.split('|',1); mine[k]=v
    out=list(heads)
    used=set()
    for l in es:
        if l.startswith('#'): continue
        c=l.split('\t')
        assert c[0] in mine,c[0]
        used.add(c[0]); c[1]=mine[c[0]]
        assert all(x.strip() for x in c[:2]) and '\t' not in c[1]
        out.append('\t'.join(c))
    assert used==set(mine),(set(mine)-used)
    open(os.path.join(root,dst),'w',encoding='utf-8',newline='\n').write('\n'.join(out)+'\n')
    print(name,len(out))
build('traits','crates/dna-polygenic/data/traits/es.tsv','crates/dna-polygenic/data/traits/ru.tsv')
build('gwas','crates/dna-traits/data/gwas/es.tsv','crates/dna-traits/data/gwas/ru.tsv')
