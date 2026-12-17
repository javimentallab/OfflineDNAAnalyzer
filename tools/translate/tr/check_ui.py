import json,re,glob,sys
NL=chr(10);ESC=chr(92)+'n'
flat=json.load(open('ui/flat.json',encoding='utf-8'));ch=json.load(open('ui/chunks.json'))
tok=re.compile(r'\{\{[^}]*\}\}|</?\d+/?>|<[a-zA-Z][^>]*>|'+re.escape(ESC))
done={}
for f in sorted(glob.glob('ui/out_*.txt')):
    n=int(f[-6:-4]);got={}
    for l in open(f,encoding='utf-8'):
        l=l.rstrip(NL)
        if not l: continue
        i,_,t=l.partition(chr(9)); got[int(i)]=t
    miss=[i for i in ch[n] if i not in got]
    extra=[i for i in got if i not in ch[n]]
    if miss or extra: print(f,'MISSING',miss[:10],'EXTRA',extra[:10])
    for i,t in got.items():
        en=flat[i][1].replace(NL,ESC)
        a=sorted(tok.findall(en));b=sorted(tok.findall(t))
        if a!=b: print(f,i,'TOKENS',a,b)
        if not t.strip(): print(f,i,'EMPTY')
    done.update(got)
print(len(done),'of',len(flat),'done')
