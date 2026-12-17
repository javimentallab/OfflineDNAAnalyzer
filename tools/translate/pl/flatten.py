import json,sys,re,os
here=os.path.dirname(os.path.abspath(__file__))
root=os.path.join(here,"..","..","..")
en=json.load(open(os.path.join(root,"ui/src/i18n/locales/en.json"),encoding="utf-8"))
items=[]  # (path tuple, kind, values)
def walk(o,path):
    keys=list(o.keys())
    done=set()
    for k in keys:
        v=o[k]
        if isinstance(v,dict): walk(v,path+(k,)); continue
        m=re.match(r"^(.*)_(one|other|zero|two|few|many)$",k)
        if m and m.group(1)+"_one" in o and m.group(1)+"_other" in o:
            b=m.group(1)
            if b in done: continue
            done.add(b)
            items.append((path+(b,),"P",[o[b+"_one"],o[b+"_other"]]))
        else:
            items.append((path+(k,),"S",[v]))
walk(en,())
json.dump([[list(p),k,v] for p,k,v in items],open(os.path.join(here,"ui_items.json"),"w",encoding="utf-8"),ensure_ascii=False)
with open(os.path.join(here,"ui_in.txt"),"w",encoding="utf-8",newline="\n") as f:
    for i,(p,k,v) in enumerate(items):
        f.write(f"{i}\t"+(" ||| ".join(v) if k=="P" else v[0]).replace("\n","\\n")+("\tP" if k=="P" else "")+"\n")
print(len(items),sum(1 for x in items if x[1]=="P"))
