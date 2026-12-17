root='<repo>'
rows=[l.rstrip('\n').split('\t') for l in open(root+'/crates/dna-health/data/conditions/es.tsv',encoding='utf8') if l.strip() and not l.startswith('#')]
print(len(rows))
hu={}
for l in open(root+'/crates/dna-health/data/conditions/hu.tsv',encoding='utf8'):
    a=l.rstrip('\n').split('\t')
    if len(a)==2 and not l.startswith('#'): hu[a[0]]=a[1]
n=0;tot=len(rows)
for k,i in enumerate(range(5200,tot,200)):
    with open(f'in_{k:02d}.txt','w',encoding='utf8',newline='\n') as f:
        for j in range(i,min(i+200,tot)):
            en=rows[j][0]; h=hu.get(en)
            if h: n+=1
            f.write(f'{j+1}\t{en}'+(f'\t={h}' if h else '')+'\n')
print(n)
