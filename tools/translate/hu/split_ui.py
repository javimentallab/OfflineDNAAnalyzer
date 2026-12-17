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
todo=[(i,k,v) for i,(k,v) in enumerate(items) if isinstance(v,str) and need(v)]
print(len(items), len(todo), set(type(v) for k,v in items))
chunks=[];cur=[];n=0
for t in todo:
    l=len(t[1])+len(t[2])+10
    if n+l>14000 and cur: chunks.append(cur);cur=[];n=0
    cur.append(t);n+=l
chunks.append(cur)
for ci,c in enumerate(chunks):
    with open(os.path.join(here,'in_ui_%02d.txt'%ci),'w',encoding='utf8',newline='\n') as f:
        for i,k,v in c: f.write('%d\t%s\t%s\n'%(i,k.split('\x01')[-1],json.dumps(v,ensure_ascii=False)))
print(len(chunks))
