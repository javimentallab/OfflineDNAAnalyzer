import os,re
here=os.path.dirname(os.path.abspath(__file__))
root=os.path.normpath(os.path.join(here,'..','..','..'))
paths={'effects':'crates/dna-archaic/data/effects','defences':'crates/dna-health/data/defences','texts':'crates/dna-history/data/texts'}
secs={}
cur=None
for l in open(os.path.join(here,'small_out.txt'),encoding='utf-8'):
    l=l.rstrip('\n')
    if l.startswith('@'): cur=l[1:]; secs[cur]=[]; continue
    if l: secs[cur].append(l)
for name,p in paths.items():
    en=[l.rstrip('\n') for l in open(os.path.join(root,p,'en.tsv'),encoding='utf-8') if l.strip()]
    mine=secs[name]
    assert mine[0].startswith('#') and en[0].startswith('#')
    rows_en=[l.split('\t') for l in en[1:]]
    out=[mine[0]]
    assert len(mine)-1==len(rows_en),(name,len(mine)-1,len(rows_en))
    for r,m in zip(rows_en,mine[1:]):
        cols=re.split(r'\s*\|\|\s*',m)
        # un fin vacio: "x ||" -> ['x','']
        if len(cols)<len(r): cols+=['']*(len(r)-len(cols))
        assert len(cols)==len(r),(name,r[0],len(cols),len(r))
        assert cols[0]==r[0],(cols[0],r[0])
        for c in cols[1:len(r)]:
            pass
        out.append('\t'.join(cols))
    open(os.path.join(root,p,'ru.tsv'),'w',encoding='utf-8',newline='\n').write('\n'.join(out)+'\n')
    print(name,'ok',len(out))
