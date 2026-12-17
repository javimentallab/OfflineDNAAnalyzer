import json,re,os
here=os.path.dirname(os.path.abspath(__file__))
root=os.path.abspath(os.path.join(here,'..','..','..'))
d=json.load(open(os.path.join(root,'ui/src/i18n/locales/en.json'),encoding='utf8'))
def flat(d,p=''):
    for k,v in d.items():
        if isinstance(v,dict): yield from flat(v,p+k+'\x01')
        else: yield p+k,v
items=list(flat(d))
def need(v):
    s=re.sub(r'\{\{[^}]*\}\}|</?\d+/?>','',v)
    return bool(re.search(r'[A-Za-z]{2,}',s))
todo=[(k,v) for k,v in items if need(v)]
chunks=[];cur=[];n=0
for k,v in todo:
    l=len(k)+len(v)+10
    if n+l>22000 and cur: chunks.append(cur);cur=[];n=0
    cur.append((k,v));n+=l
chunks.append(cur)
for i,c in enumerate(chunks):
    with open(os.path.join(here,'in_ui_%02d.txt'%i),'w',encoding='utf8',newline='\n') as f:
        for k,v in c: f.write(k.replace('\x01','.')+'\t'+json.dumps(v,ensure_ascii=False)+'\n')
print(len(items),len(todo),len(chunks))
