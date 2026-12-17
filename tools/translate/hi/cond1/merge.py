import sys,glob,re
sys.path.insert(0,'.')
import pat
src=[l.rstrip("\n").split("\t") for l in open("src.tsv",encoding="utf8")]
hand={}
for f in sorted(glob.glob("b[0-9]*.tsv")):
    for l in open(f,encoding="utf8"):
        l=l.rstrip("\n")
        if l:
            n,v=l.split("\t",1); hand[int(n)]=v
out=[];bad=[]
for i,(k,es) in enumerate(src,1):
    v=hand.get(i) or pat.tr(k)
    if not v: bad.append((i,"falta")); continue
    if "\t" in v or "\n" in v or not v.strip(): bad.append((i,"forma"))
    if "%3B" in k and ";" not in v: bad.append((i,"sin ;"))
    if "%3B" in v: bad.append((i,"%3B en valor"))
    # sin devanagari ni latino-simbolos => sospechoso
    if not re.search(r"[ऀ-ॿ]",v) and not re.search(r"\d|[A-Z]{2}",v): bad.append((i,"inglés?"))
    out.append(k+"\t"+v)
print("filas",len(out),"problemas",bad[:30])
if not bad:
    open("../conditions_part1.tsv","w",encoding="utf8",newline="\n").write("\n".join(out)+"\n")
    print("escrito")
