import json,re,sys,os
root=os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","..","..",".."))
raw=open(os.path.join(root,"ui/src/i18n/places/uk.json"),"rb").read()
assert b"\r" not in raw and not raw.startswith(b"\xef\xbb\xbf")
uk=json.loads(raw.decode("utf-8"))
es=json.load(open(os.path.join(root,"ui/src/i18n/places/es.json"),encoding="utf-8"))
assert list(uk)==list(es), "keys/order differ"
sk=lambda s: re.sub(r"[^(),;]","",s)
probs=0
for k,v in uk.items():
    if not v.strip() or "\t" in v or "\n" in v: print("EMPTY/TAB",k);probs+=1
    if sk(k)!=sk(v): print("STRUCT",k,v);probs+=1
    lat=re.sub(r"\b[IVXL]+\b","",v)
    if re.search(r"[A-Za-z]",lat) and not k.lower().startswith("unknown"): print("LATIN",k,v);probs+=1
print(len(uk),"keys, problems:",probs)
