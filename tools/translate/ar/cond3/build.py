import glob,re,sys
src=[l.rstrip('\n').split('\t')[0] for l in open('src_es.tsv',encoding='utf-8')]
tr={}
for f in sorted(glob.glob('out_*.txt')):
    for l in open(f,encoding='utf-8'):
        l=l.rstrip('\n')
        if not l: continue
        n,v=l.split('|',1); n=int(n)
        assert n not in tr,n
        tr[n]=v
miss=[i for i in range(1,len(src)+1) if i not in tr]
extra=[n for n in tr if n>len(src)]
print('rows',len(src),'miss',miss[:10],len(miss),'extra',extra)
bad=[]
with open('../conditions_part3.tsv','w',encoding='utf-8',newline='\n') as o:
    for i,k in enumerate(src,1):
        v=tr[i].strip().replace('%3B',';')
        if not v or '\t' in v: bad.append(i)
        o.write(k+'\t'+v+'\n')
print('bad',bad)
# mixed script words
for i,v in tr.items():
    for w in v.split():
        if re.search(r'[؀-ۿ]',w) and re.search(r'[A-Za-z]',w) and not re.fullmatch(r'[بوـ]*[A-Za-z0-9\-/.()]+',w) : print('mixed',i,w)
