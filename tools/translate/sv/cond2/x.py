import sys; sys.path.insert(0,".")
import sys
from rules import rule
ks=[l.split("\t")[0] for l in open("src.tsv",encoding="utf8").read().split("\n") if l]
rest=[k for k in ks if rule(k) is None]
print(len(rest))
for i in range(0,len(rest),400):
    open(f"in{i//400+1}.txt","w",encoding="utf8",newline="\n").write("\n".join(rest[i:i+400])+"\n")
