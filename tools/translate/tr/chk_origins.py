import sys
root='<repo>/'
src=[]
for k,f in (('mt','origins_mt.tsv'),('y','origins_y.tsv')):
    for l in open(root+'crates/dna-haplo/data/'+f,encoding='utf-8'):
        if l.startswith('#') or not l.strip(): continue
        src.append((k,l.split('\t')[0]))
tr=[l.rstrip('\n').split('\t') for l in open(root+'tools/translate/tr/origins_tr.tsv',encoding='utf-8') if l.strip()]
tr=[(r+['']*5)[:5] for r in tr]
assert [(r[0],r[1]) for r in tr]==src, 'order/names differ'
with open(root+'crates/dna-haplo/data/origins/tr.tsv','w',encoding='utf-8',newline='\n') as fh:
    for r in tr: fh.write('\t'.join(r)+'\n')
print(len(tr),'ok')
