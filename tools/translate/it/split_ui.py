import json,sys,os
root=os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","..",".."))
d=json.load(open(root+"/ui/src/i18n/locales/en.json",encoding="utf-8"))
leaves=[]
def walk(o,p):
    if isinstance(o,dict):
        for k,v in o.items(): walk(v,p+[k])
    elif isinstance(o,str): leaves.append((".".join(p),o))
    else: print("NONSTR",p,type(o))
walk(d,[])
print(len(leaves),sum(len(v) for k,v in leaves))
import collections
print(sum(1 for k,v in leaves if "\n" in v), sum(1 for k,v in leaves if "\n" in v), sum(1 for k,v in leaves if "\t" in v))
print(collections.Counter(k.rsplit("_",1)[-1] for k,v in leaves if k.rsplit("_",1)[-1] in("one","other","zero","few","many","two")))
os.makedirs("ui_in",exist_ok=True)
CH=24000;n=0;buf=[];sz=0
for i,(k,v) in enumerate(leaves):
    line=f"{i}\t{v.replace(chr(10),'⏎')}\n"
    if sz+len(line)>CH and buf:
        open(f"ui_in/in_{n:02d}.txt","w",encoding="utf-8",newline="\n").write("".join(buf));n+=1;buf=[];sz=0
    buf.append(line);sz+=len(line)
open(f"ui_in/in_{n:02d}.txt","w",encoding="utf-8",newline="\n").write("".join(buf))
json.dump(leaves,open("ui_leaves.json","w",encoding="utf-8"),ensure_ascii=False)
print("chunks",n+1)
