import sys,glob
# usage: merge.py out.tsv  (merges all v*.txt, m*.txt, auto_*.txt by index)
d={}
for f in glob.glob('v*.txt')+glob.glob('m*.txt')+glob.glob('auto_*.txt'):
    for l in open(f,encoding='utf-8').read().split('\n'):
        if not l: continue
        i,v=l.split('\t',1); i=int(i)
        d[i]=v   # later files overwrite; order irrelevant
keys=open('keys.txt',encoding='utf-8').read().split('\n')[:-1]
miss=[i for i in range(1,len(keys)+1) if i not in d]
print('have',len(d),'missing',len(miss), miss[:5])
if len(sys.argv)>1 and not miss:
    pass
