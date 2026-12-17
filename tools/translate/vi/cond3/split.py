rows=[l.rstrip('\n').split('\t')[0] for l in open('crates/dna-health/data/conditions/es.tsv',encoding='utf-8') if l.strip() and not l.startswith('#')][5200:]
open('tools/translate/vi/cond3/keys.txt','w',encoding='utf-8',newline='\n').write('\n'.join(rows)+'\n')
n=len(rows);print(n)
for c in range(0,n,300):
    open(f'tools/translate/vi/cond3/in_{c//300:02d}.txt','w',encoding='utf-8',newline='\n').write(''.join(f'{i}\t{rows[i].replace("%3B",";")}\n' for i in range(c,min(c+300,n))))
