import os
here=os.path.dirname(os.path.abspath(__file__))
root=os.path.normpath(os.path.join(here,'..','..','..'))
src=os.path.join(root,'crates/dna-health/data/fda/es.tsv')
rows=[l.rstrip('\n').split('\t') for l in open(src,encoding='utf-8')]
tr={}
for l in open(os.path.join(here,'fda_out.txt'),encoding='utf-8'):
    l=l.rstrip('\n')
    if l:
        i,v=l.split('|',1); tr[int(i)]=v
assert len(tr)==len(rows),(len(tr),len(rows))
out=[]
for n,r in enumerate(rows,1):
    assert len(r)==2
    assert '\t' not in tr[n] and tr[n].strip()
    out.append(r[0]+'\t'+tr[n])
open(os.path.join(root,'crates/dna-health/data/fda/ru.tsv'),'w',encoding='utf-8',newline='\n').write('\n'.join(out)+'\n')
print('ok',len(out))
