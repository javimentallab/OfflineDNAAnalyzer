import sys
src=[l.rstrip("\n").split("\t") for l in open("src.tsv",encoding="utf8")]
import glob
tr={}
for f in sorted(glob.glob("b*.tsv")):
    for l in open(f,encoding="utf8"):
        l=l.rstrip("\n")
        if not l: continue
        n,v=l.split("\t",1); tr[int(n)]=v
bad=[]
out=[]
for n,k in src:
    n=int(n)
    v=tr.get(n)
    if not v or "\t" in v: bad.append(n); continue
    out.append(k.replace("%3B",";") if False else k)  # clave original tal cual
    out[-1]=(k,v)
print("filas",len(out),"faltan/malas",bad[:20],len(bad))
sus=[(k,v) for k,v in out if not any('ऀ'<=c<='ॿ' for c in v) and v!=k]
print("sin devanagari y distinto de clave:",len(sus))
same=[(k,v) for k,v in out if v==k]
print("igual a clave:",len(same),same[:10])
if not bad:
    with open("../conditions_part2.tsv","w",encoding="utf8",newline="\n") as f:
        for k,v in out: f.write(k+"\t"+v+"\n")
