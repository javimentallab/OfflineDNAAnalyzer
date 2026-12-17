import re,sys,glob
keys=open('tools/translate/vi/cond2/keys.txt',encoding='utf-8').read().split('\n')[:-1]
assert len(keys)==2600
tr={}
for f in sorted(glob.glob('tools/translate/vi/cond2/out_*.txt')):
    for l in open(f,encoding='utf-8').read().split('\n'):
        if not l: continue
        p=l.split('\t')
        assert len(p)==2,(f,l)
        i=int(p[0]); assert i not in tr,i; tr[i]=p[1]
miss=[i for i in range(2600) if i not in tr]; print('missing',len(miss),miss[:10])
bad=0
out=[]
for i,k in enumerate(keys):
    v=tr.get(i,'')
    if not v.strip(): bad+=1; print('empty',i,k)
    if re.search(r'[　-鿿]',v): print('cjk',i,v)
    if v==k and not re.fullmatch(r'[A-Za-z0-9:;() \-/,.+]+',v): print('same',i)
    out.append(k+'\t'+v)
if not miss and not bad:
    open('tools/translate/vi/conditions_part2.tsv','w',encoding='utf-8',newline='\n').write('\n'.join(out)+'\n'); print('written',len(out))
