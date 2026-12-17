import glob,sys,re
base='<repo>/tools/translate/ja/'
src=[l.rstrip('\n').split('\t') for l in open(base+'cond1/src.tsv',encoding='utf-8')]
vals={}
for f in sorted(glob.glob(base+'cond1/out_*.txt')):
    for l in open(f,encoding='utf-8').read().split('\n'):
        if not l: continue
        n,v=l.split('|',1); n=int(n)
        assert n not in vals,n
        vals[n]=v
assert sorted(vals)==list(range(1,2601)),[i for i in range(1,2601) if i not in vals][:10]
out=[];bad=0
for i,(k,es) in enumerate(src,1):
    v=vals[i]
    if not v.strip() or '\t' in v: print('bad',i);bad+=1
    if re.fullmatch(r'[A-Za-z ,\-]+',v) and len(v)>12: print('english?',i,v)
    out.append(k+'\t'+v)
open(base+'conditions_part1.tsv','w',encoding='utf-8',newline='\n').write('\n'.join(out)+'\n')
print(len(out),bad)
