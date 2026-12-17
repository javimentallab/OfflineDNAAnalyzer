import sys
R='<repo>/'
def load(f):
    m={}
    for l in open(f,encoding='utf8'):
        l=l.rstrip('\n')
        if '||' in l: a,b=l.split('||',1); m[a]=b
    return m
def w(path,lines):
    open(R+path,'w',encoding='utf8',newline='\n').write('\n'.join(lines)+'\n')
# polygenic
m=load('small1.txt'); out=[]
for l in open(R+'crates/dna-polygenic/data/traits/es.tsv',encoding='utf8'):
    c=l.rstrip('\n').split('\t')
    assert c[0] in m,c[0]
    out.append('\t'.join([c[0],m[c[0]]]+c[2:]))
w('crates/dna-polygenic/data/traits/nb.tsv',out)
# gwas
m=load('gwas1.txt'); out=[]
for l in open(R+'crates/dna-traits/data/gwas/es.tsv',encoding='utf8'):
    l=l.rstrip('\n')
    if l.startswith('#'): continue
    c=l.split('\t'); assert c[0] in m,c[0]
    out.append(c[0]+'\t'+m[c[0]])
hdr=['# Norske navn på trekkgruppene i GWAS Catalog (gwas_traits.tsv). Katalogen gir dem bare på engelsk:','# automatisk oversettelse laget for programmet (17. nov. 2026), merket slik i grensesnittet.']
w('crates/dna-traits/data/gwas/nb.tsv',hdr+out)
print('ok')
