import re
keys=open('keys.txt',encoding='utf-8').read().split('\n')[:-1]
vals={}
for f in ['t%02d.txt'%i for i in range(8)]+['auto_a.txt']:
    for l in open(f,encoding='utf-8').read().split('\n'):
        if not l: continue
        n,v=l.split('\t',1); n=int(n)
        assert n not in vals,(f,n)
        vals[n]=v
bad=0; out=[]
for i,k in enumerate(keys,1):
    v=vals.get(i)
    if not v or '\t' in v or v!=v.strip(): print('BAD',i,k,repr(v)); bad+=1; continue
    if re.search(r'[Ѐ-ӿ]',v): print('CYR',i,v)
    out.append(k.replace('%3B',';')+'\t'+v) if False else out.append(k+'\t'+v)
print(len(out),bad,len(vals),set(vals)-set(range(1,2601)))
if not bad:
    open('../conditions_part2.tsv','w',encoding='utf-8',newline='\n').write('\n'.join(out)+'\n')
