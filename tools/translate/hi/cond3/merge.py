import sys,glob,re
sys.path.insert(0,'.')
import pat,num
src=[l.rstrip("\n").split("\t",1)[1] for l in open("src.tsv",encoding="utf8")]
es=[l.rstrip("\n").split("\t")[0] for l in open("../../../../crates/dna-health/data/conditions/es.tsv",encoding="utf8")][5200:]
assert src==es and len(es)==2571
hand={}
for f in sorted(glob.glob("b[0-9]*.tsv")):
    for l in open(f,encoding="utf8"):
        l=l.rstrip("\n")
        if l:
            n,v=l.split("\t",1); hand[int(n)]=v
out=[];auto=[]
for i,k in enumerate(src,1):
    v=hand.get(i) or pat.tr(k) or num.tr(k)
    if not v: print("FALTA",i,k); continue
    if i not in hand: auto.append((k,v))
    key=k
    v=v.replace("%3B",";")
    assert "\t" not in v and "\n" not in v and v.strip()
    out.append(key+"\t"+v)
print(len(out),len(auto))
open("../conditions_part3.tsv","w",encoding="utf8",newline="\n").write("\n".join(out)+"\n")
import random
random.seed(1)
for k,v in random.sample(auto,25): print(k,"=>",v)
