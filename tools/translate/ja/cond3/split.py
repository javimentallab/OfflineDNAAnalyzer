base='<repo>/'
rows=[l.rstrip('\n') for l in open(base+'crates/dna-health/data/conditions/es.tsv',encoding='utf-8') if l.strip() and not l.startswith('#')]
rows=rows[5200:]
print(len(rows))
open(base+'tools/translate/ja/cond3/src.tsv','w',encoding='utf-8',newline='\n').write('\n'.join(rows)+'\n')
for c in range(0,len(rows),300):
    with open(base+'tools/translate/ja/cond3/src_%02d.txt'%(c//300+1),'w',encoding='utf-8',newline='\n') as f:
        for i in range(c,min(c+300,len(rows))):
            f.write('%d|%s\n'%(i+1,rows[i].split('\t')[0]))
