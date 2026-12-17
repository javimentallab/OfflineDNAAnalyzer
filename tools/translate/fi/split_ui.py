import json,sys,os
here=os.path.dirname(os.path.abspath(__file__))
root=os.path.join(here,'..','..','..')
d=json.load(open(os.path.join(root,'ui/src/i18n/locales/en.json'),encoding='utf8'))
def f(o,p=''):
    for k,v in o.items():
        if isinstance(v,dict): yield from f(v,p+k+'.')
        else: yield p+k,v
l=list(f(d))
json.dump([k for k,v in l],open(os.path.join(here,'ui_keys.json'),'w',encoding='utf8'))
chunks=[];cur=[];size=0
for i,(k,v) in enumerate(l):
    s=json.dumps(v,ensure_ascii=False)[1:-1]
    cur.append((i,k,s));size+=len(s)+len(k)//2
    if size>26000: chunks.append(cur);cur=[];size=0
if cur: chunks.append(cur)
for n,c in enumerate(chunks):
    with open(os.path.join(here,'ui_in_%02d.txt'%n),'w',encoding='utf8',newline='\n') as o:
        last=''
        for i,k,s in c:
            pre=k.rsplit('.',1)[0]
            if pre!=last: o.write('# '+pre+'\n'); last=pre
            o.write('%d\t%s\n'%(i,s))
print(len(l),len(chunks))
