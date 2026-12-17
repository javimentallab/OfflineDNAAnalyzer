import re,subprocess,sys
for n in range(8): subprocess.run([sys.executable,'-I','-X','utf8','merge.py',str(n)],check=True)
keys=open('keys.txt',encoding='utf8').read().split('\n')[:-1]
vals=[]
for n in range(8):
    v=open(f'o_{n:02d}.txt',encoding='utf8').read().split('\n')
    if v[-1]=='': v.pop()
    vals+=v
assert len(keys)==len(vals)==2600,(len(keys),len(vals))
# comprobar claves contra es.tsv
rows=[l.rstrip('\n').split('\t')[0] for l in open('../../../../crates/dna-health/data/conditions/es.tsv',encoding='utf8') if l.strip() and not l.startswith('#')]
assert rows[2600:5200]==keys
bad=0
vals=[v.replace('%3B',';') for v in vals]
for k,v in zip(keys,vals):
    if not v.strip() or '\t' in v or '\r' in v: print('MAL',k,v); bad+=1
    if re.search(r'\b(Syndrome|disease|Deficiency|disorder|related|susceptibility|response)\b',v): print('INGLES?',k,'=>',v); bad+=1
open('../conditions_part2.tsv','w',encoding='utf8',newline='\n').write(''.join(f'{k}\t{v}\n' for k,v in zip(keys,vals)))
print('rows',len(keys),'bad',bad)
