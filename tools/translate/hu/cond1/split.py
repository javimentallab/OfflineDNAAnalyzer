import os
root='<repo>'
rows=[l.rstrip('\n').split('\t') for l in open(root+'/crates/dna-health/data/conditions/es.tsv',encoding='utf8') if l.strip() and not l.startswith('#')]
print(len(rows))
hu={}
for l in open(root+'/crates/dna-health/data/conditions/hu.tsv',encoding='utf8'):
    a=l.rstrip('\n').split('\t'); 
    if len(a)==2: hu[a[0]]=a[1]
rows=rows[:2600]
n=0
for i in range(0,2600,200):
    with open(f'{root}/tools/translate/hu/cond1/in_{i//200:02d}.txt','w',encoding='utf8',newline='\n') as f:
        for j in range(i,i+200):
            en=rows[j][0]
            h=hu.get(en)
            if h: n+=1
            f.write(f'{j+1}\t{en}'+(f'\t={h}' if h else '')+'\n')
print(n)
