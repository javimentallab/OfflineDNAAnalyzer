import re
keys=open('keys.txt',encoding='utf8').read().split('\n')
if keys[-1]=='': keys.pop()
vals=[]
for n in range(8):
    v=open(f'o_{n:02d}.txt',encoding='utf8').read().split('\n')
    if v[-1]=='': v.pop()
    vals+=v
assert len(keys)==len(vals)==2600,(len(keys),len(vals))
bad=0
for k,v in zip(keys,vals):
    if not v.strip() or '\t' in v or '\r' in v or '%3B' in v: print('MAL',k,v); bad+=1
    if re.search(r'\b(Syndrome|disease|Deficiency|disorder|related|susceptibility)\b',v): print('INGLES?',k,'=>',v); bad+=1
open('../conditions_part1.tsv','w',encoding='utf8',newline='\n').write(''.join(f'{k}\t{v}\n' for k,v in zip(keys,vals)))
print('rows',len(keys),'bad',bad)
