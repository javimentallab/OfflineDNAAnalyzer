import json,re,os,sys
here=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,here)
from rules_cond import rule
keys=json.load(open(os.path.join(here,'cond_keys.json'),encoding='utf8'))
S=re.compile(r'^(.*?)(,?\s+(?:type\s+)?(\d+[A-Za-z]{0,2}|[IVX]+))$')
bases=[];seen=set()
for i,k in enumerate(keys):
    if i<450 or rule(k): continue
    m=S.match(k); b=m.group(1) if m else k
    if b not in seen: seen.add(b); bases.append(b)
json.dump(bases,open(os.path.join(here,'cond_bases.json'),'w',encoding='utf8'),ensure_ascii=False)
N=650
for n in range(0,len(bases),N):
    open(os.path.join(here,'cb_in_%02d.txt'%(n//N)),'w',encoding='utf8',newline='\n').write(''.join(f'{i}\t{bases[i]}\n' for i in range(n,min(n+N,len(bases)))))
print(len(bases),(len(bases)+N-1)//N)
