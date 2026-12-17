import os
here=os.path.dirname(os.path.abspath(__file__))
d=os.path.join(here,'..','..','..','crates','dna-haplo','data')
NL=chr(10);T=chr(9)
def rows(f): return [l.split(T) for l in open(os.path.join(d,f),encoding='utf8').read().split(NL) if l and not l.startswith('#')]
def tr(f): return [l.split(T) for l in open(os.path.join(here,f),encoding='utf8').read().split(NL) if l]
out=[]
for kind,src,t in (('mt','origins_mt.tsv','orig_out.txt'),('y','origins_y.tsv','origy_out.txt')):
    r=rows(src);x=tr(t);print(kind,len(r),len(x));assert len(r)==len(x)
    for a,b in zip(r,x):
        age=b[2] if len(b)>2 else ''
        out.append(T.join([kind,a[0],b[0],b[1],age]))
open(os.path.join(d,'origins','cs.tsv'),'w',encoding='utf8',newline=NL).write(NL.join(out)+NL)
