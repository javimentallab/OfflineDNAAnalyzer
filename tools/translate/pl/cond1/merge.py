import re,glob
src=[l.rstrip('\n').split('\t')[0] for l in open('../../../../crates/dna-health/data/conditions/es.tsv',encoding='utf-8') if l.strip() and not l.startswith('#')][:2600]
tr={}
for n in range(8):
    for l in open('out_%d.txt'%n,encoding='utf-8'):
        l=l.rstrip('\n')
        if not l: continue
        i,t=l.split('|',1); assert int(i) not in tr,i; tr[int(i)]=t.strip()
bad=0
rows=[]
for i,k in enumerate(src,1):
    t=tr.get(i)
    if not t or '\t' in t or '\n' in t: print('BAD',i,k,t); bad+=1; continue
    rows.append(k+'\t'+t)
words=re.compile(r'\b(related|deficiency|syndrome|disease|disorder|of the|with|without|susceptibility|abnormal|autosomal dominant)\b',re.I)
for r in rows:
    if words.search(r.split('\t')[1]): print('EN?',r)
print(len(rows),bad)
if not bad: open('../conditions_part1.tsv','w',encoding='utf-8',newline='\n').write('\n'.join(rows)+'\n')
