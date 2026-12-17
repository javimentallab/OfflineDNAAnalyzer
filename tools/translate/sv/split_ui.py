import json,re,os
here=os.path.dirname(os.path.abspath(__file__))
root=os.path.abspath(os.path.join(here,'..','..','..'))
d=json.load(open(os.path.join(root,'ui/src/i18n/locales/en.json'),encoding='utf8'))
items=[]
def walk(o,p):
    for k,v in o.items():
        if isinstance(v,dict): walk(v,p+[k])
        else: items.append(('.'.join(p+[k]),v))
walk(d,[])
def need(v):
    s=re.sub(r'\{\{[^}]*\}\}|</?\d+/?>','',v)
    return bool(re.search(r'[A-Za-z]{2,}',s))
todo=[(i,k,v) for i,(k,v) in enumerate(items) if need(v)]
chunks=[];cur=[];n=0
for t in todo:
    l=len(t[2])+12
    if n+l>16000 and cur: chunks.append(cur);cur=[];n=0
    cur.append(t);n+=l
chunks.append(cur)
for c,ch in enumerate(chunks):
    with open(os.path.join(here,'in_ui_%02d.txt'%c),'w',encoding='utf8',newline='\n') as f:
        for i,k,v in ch: f.write('%d\t%s\t%s\n'%(i,k.rsplit('.',1)[0][-40:] if False else k,json.dumps(v,ensure_ascii=False)))
print(len(items),len(todo),len(chunks))
