import glob,os,re
here=os.path.dirname(os.path.abspath(__file__))
root=os.path.abspath(os.path.join(here,'..','..','..','..'))
rows=[l.rstrip('\n').split('\t') for l in open(root+'/crates/dna-health/data/conditions/es.tsv',encoding='utf8') if l.strip() and not l.startswith('#')][5200:]
tr={}
for pat in ('rule_*.txt','out_*.txt'):
    for f in sorted(glob.glob(here+'/'+pat)):
        for l in open(f,encoding='utf8'):
            a=l.rstrip('\n').split('\t')
            if len(a)==2 and a[1].strip(): tr[int(a[0])]=a[1].strip()
miss=[i+5201 for i in range(len(rows)) if i+5201 not in tr]
print('missing',len(miss),miss[:60])
if not miss:
    with open(here+'/../conditions_part3.tsv','w',encoding='utf8',newline='\n') as f:
        for i,(en,es) in enumerate(rows): f.write(f'{en}\t{tr[i+5201]}\n')
    print('written',len(rows))
