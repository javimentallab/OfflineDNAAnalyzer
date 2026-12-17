import glob,re
base='<repo>/tools/translate/ja/'
src=[l.rstrip('\n').split('\t') for l in open(base+'cond3/src.tsv',encoding='utf-8')]
vals={}
for f in sorted(glob.glob(base+'cond3/out_*.txt')):
    for l in open(f,encoding='utf-8').read().split('\n'):
        if not l: continue
        n,v=l.split('|',1); n=int(n)
        assert n not in vals,n
        vals[n]=v
miss=[i for i in range(1,len(src)+1) if i not in vals]
assert not miss and len(vals)==len(src),miss[:10]
out=[];bad=0
for i,(k,es) in enumerate(src,1):
    v=vals[i]
    if not v.strip() or '\t' in v: print('bad',i);bad+=1
    if re.search(r'[A-Za-z]{4,}.*',v) and not re.search(r'[\u3040-\u30ff\u4e00-\u9fff]',v) and not k==v and len(v)>12: print('english?',i,v)
    if re.search(r'[\u00c0-\u024f]',v): print('latin?',i,v)
    if '%3B' in k: v=v.replace('%3B',';')
    out.append(k+'\t'+v)
open(base+'conditions_part3.tsv','w',encoding='utf-8',newline='\n').write('\n'.join(out)+'\n')
print(len(out),bad)
