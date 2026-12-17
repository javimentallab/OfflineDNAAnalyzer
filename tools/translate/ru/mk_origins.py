import os,re
here=os.path.dirname(os.path.abspath(__file__))
root=os.path.normpath(os.path.join(here,'..','..','..'))
d=os.path.join(root,'crates/dna-haplo/data')
src=[]
for k in ('mt','y'):
    for l in open(os.path.join(d,f'origins_{k}.tsv'),encoding='utf-8'):
        if l.startswith('#') or not l.strip(): continue
        src.append((k,l.rstrip('\n').split('\t')[0]))
rows=[]
for l in open(os.path.join(here,'origins_out.txt'),encoding='utf-8'):
    l=l.rstrip('\n')
    if not l: continue
    c=re.split(r'\s*\|\|\s*',l)
    if len(c)==4: c.append('')
    assert len(c)==5,(l[:60],len(c))
    rows.append(c)
assert len(rows)==len(src),(len(rows),len(src))
out=[]
for (k,n),c in zip(src,rows):
    assert (k,n)==(c[0],c[1]),((k,n),c[:2])
    out.append('\t'.join(c))
open(os.path.join(d,'origins','ru.tsv'),'w',encoding='utf-8',newline='\n').write('\n'.join(out)+'\n')
print('ok',len(out))
