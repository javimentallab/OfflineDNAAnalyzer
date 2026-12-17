import re,sys
keys=open('keys.txt',encoding='utf-8').read().split('\n')[:-1]
vals={}
for i in range(9):
    for l in open('t%02d.txt'%i,encoding='utf-8').read().split('\n'):
        if not l: continue
        n,v=l.split('\t',1); n=int(n)
        assert n not in vals,n
        vals[n]=v
bad=0;out=[]
for i,k in enumerate(keys):
    v=vals.get(i)
    if not v or '\t' in v or v!=v.strip(): print('BAD',i,k,repr(v)); bad+=1; continue
    if re.search(r'[Ѐ-ӿ]',v): print('CYR',i,v)
    out.append(k+'\t'+v)
print(len(out),bad,len(vals),set(vals)-set(range(len(keys))))
if not bad:
    open('../conditions_part3.tsv','w',encoding='utf-8',newline='\n').write('\n'.join(out)+'\n')
