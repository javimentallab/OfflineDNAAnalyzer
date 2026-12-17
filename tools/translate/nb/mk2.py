R='<repo>/'
for src,dst in [('effects_nb.txt','crates/dna-archaic/data/effects/'),('defences_nb.txt','crates/dna-health/data/defences/'),('texts_nb.txt','crates/dna-history/data/texts/')]:
    es=[l.rstrip('\n').split('\t') for l in open(R+dst+'es.tsv',encoding='utf8')]
    nb=[]
    for l in open(src,encoding='utf8'):
        l=l.rstrip('\n')
        nb.append(l if l.startswith('#') else l.split('||'))
    assert len(es)==len(nb),(src,len(es),len(nb))
    out=[]
    for a,b in zip(es,nb):
        if isinstance(b,str): out.append(b); assert len(a)==1; continue
        assert a[0]==b[0] and len(a)==len(b),(src,a[0],len(a),len(b))
        for x in b[1:-1] if False else b: assert '\t' not in x
        out.append('\t'.join(b))
    open(R+dst+'nb.tsv','w',encoding='utf8',newline='\n').write('\n'.join(out)+'\n')
    print(src,'ok',len(out))
