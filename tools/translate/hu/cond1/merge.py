import glob,re,os,sys
here=os.path.dirname(os.path.abspath(__file__))
root=os.path.abspath(os.path.join(here,'..','..','..','..'))
rows=[l.rstrip('\n').split('\t') for l in open(root+'/crates/dna-health/data/conditions/es.tsv',encoding='utf8') if l.strip() and not l.startswith('#')][:2600]
tr={}
for f in sorted(glob.glob(here+'/rule_*.txt')):
    for l in open(f,encoding='utf8'):
        a=l.rstrip('\n').split('\t')
        if len(a)==2: tr[int(a[0])]=a[1]
for f in sorted(glob.glob(here+'/out_*.txt')):
    for l in open(f,encoding='utf8'):
        a=l.rstrip('\n').split('\t')
        if len(a)==2: tr[int(a[0])]=a[1]
miss=[i+1 for i in range(2600) if i+1 not in tr]
print('missing',len(miss),miss[:40])
if not miss:
    out=root+'/tools/translate/hu/conditions_part1.tsv'
    with open(out,'w',encoding='utf8',newline='\n') as f:
        for i,(en,es) in enumerate(rows): f.write(f'{en}\t{tr[i+1]}\n')
    print('written',out)
