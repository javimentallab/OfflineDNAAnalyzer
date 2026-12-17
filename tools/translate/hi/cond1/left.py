import sys,glob,re
sys.path.insert(0,'.')
import pat
rows=[l.rstrip("\n").split("\t")[0] for l in open("src.tsv",encoding="utf8")]
hand={}
for f in sorted(glob.glob("b[0-9]*.tsv")):
    for l in open(f,encoding="utf8"):
        l=l.rstrip("\n")
        if l:
            n,v=l.split("\t",1); hand[int(n)]=v
if len(sys.argv)>2:
    lo,hi=int(sys.argv[1]),int(sys.argv[2])
    for i in range(lo,hi+1):
        if i not in hand and not pat.tr(rows[i-1]): print(i,rows[i-1],sep="\t")
else:
    miss=[i for i in range(1,len(rows)+1) if i not in hand and not pat.tr(rows[i-1])]
    print("faltan",len(miss),miss[:20])
