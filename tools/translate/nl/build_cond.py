import json,glob
keys=json.load(open('cond_keys.json',encoding='utf-8'))
v={}
for f in sorted(glob.glob('cond_out_*.txt')):
    for l in open(f,encoding='utf-8').read().split('\n'):
        if l.strip():
            i,_,t=l.partition('\t'); assert t.strip() and '\t' not in t,(f,l[:50]); v[int(i)]=t.strip()
print('translated',len(v),'of',len(keys))
if len(v)==len(keys):
    out=''.join(f'{k}\t{v[i]}\n' for i,k in enumerate(keys))
    open('../../../crates/dna-health/data/conditions/nl.tsv','w',encoding='utf-8',newline='\n').write(out); print('written')
