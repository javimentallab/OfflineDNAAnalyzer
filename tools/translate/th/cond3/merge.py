import glob,re,sys
d={}
files=sorted(glob.glob('v*.txt'))+sorted(glob.glob('g0*.txt'))
for f in files:
    for l in open(f,encoding='utf-8').read().split('\n'):
        if not l: continue
        i,v=l.split('\t',1); d[int(i)]=v
# auto
auto=open('auto_all.txt',encoding='utf-8').read().split('\n')
for l in auto:
    if l:
        i,v=l.split('\t',1); d.setdefault(int(i),v)
keys=open('keys.txt',encoding='utf-8').read().split('\n')[:-1]
miss=[i for i in range(1,len(keys)+1) if i not in d]
print('keys',len(keys),'have',len(d),'missing',len(miss),miss[:40])
if miss: sys.exit(1)
out=[]
for i,k in enumerate(keys,1):
    out.append(k+'\t'+d[i].replace('%3B',';') )
open('../conditions_part3.tsv','w',encoding='utf-8',newline='\n').write('\n'.join(out)+'\n')
