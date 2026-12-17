import re
b='tools/translate/vi/cond3/'
keys=open(b+'keys.txt',encoding='utf-8').read().split('\n')[:-1]
tr={}
for n in range(9):
    for l in open(b+f'out_{n:02d}.txt',encoding='utf-8').read().split('\n'):
        if l:
            i,v=l.split('\t');tr[int(i)]=v
assert len(keys)==2571 and sorted(tr)==list(range(2571)),(len(tr))
out=[]
for i,k in enumerate(keys):
    v=tr[i]
    assert v.strip() and '\t' not in v and '\r' not in v
    out.append(k+'\t'+v)
open('tools/translate/vi/conditions_part3.tsv','w',encoding='utf-8',newline='\n').write('\n'.join(out)+'\n')
# validate vs es.tsv
src=[l.rstrip('\n').split('\t') for l in open('crates/dna-health/data/conditions/es.tsv',encoding='utf-8') if l.strip() and not l.startswith('#')][5200:]
got=[l.split('\t') for l in open('tools/translate/vi/conditions_part3.tsv',encoding='utf-8').read().split('\n') if l]
assert len(src)==len(got) and all(a[0]==b_[0] and len(b_)==2 for a,b_ in zip(src,got))
sus=[(g[0],g[1]) for g in got if g[0]==g[1] or re.search(r'\b(the|with|of|and|disorder|syndrome)\b',g[1])]
print('ok',len(got)); print(len(sus)); [print(s) for s in sus[:40]]
