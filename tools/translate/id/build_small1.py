import os
os.chdir(os.path.dirname(os.path.abspath(__file__)))
R='../../../crates/'
sec={}; cur=None
for l in open('small1.txt',encoding='utf-8').read().split('\n'):
    if l.startswith('#'): cur=l[1:]; sec[cur]=[]
    elif l: sec[cur].append(l)
# traits: replace col 2 only
src=open(R+'dna-polygenic/data/traits/es.tsv','rb').read().decode('utf-8').split('\n')
out=[];n=0
for l in src:
    if not l: out.append(l); continue
    p=l.split('\t'); p[1]=sec['traits'][n]; n+=1; out.append('\t'.join(p))
assert n==len(sec['traits']),(n,len(sec['traits']))
open(R+'dna-polygenic/data/traits/id.tsv','wb').write('\n'.join(out).encode('utf-8'))
src=open(R+'dna-traits/data/gwas/es.tsv','rb').read().decode('utf-8').split('\n')
hdr=['# Nama dalam bahasa Indonesia untuk kelompok sifat GWAS Catalog (gwas_traits.tsv). Katalog hanya menyediakannya dalam bahasa Inggris:',
     '# terjemahan otomatis yang dibuat untuk program (17-nov-2026), ditandai demikian pada antarmuka.']
out=[];n=0;i=0
for l in src:
    if l.startswith('#'): out.append(hdr[i]); i+=1; continue
    if not l: out.append(l); continue
    p=l.split('\t'); p[1]=sec['gwas'][n]; n+=1; out.append('\t'.join(p))
assert n==len(sec['gwas']),(n,len(sec['gwas']))
open(R+'dna-traits/data/gwas/id.tsv','wb').write('\n'.join(out).encode('utf-8'))
print('ok')
