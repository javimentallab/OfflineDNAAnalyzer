import json,re,sys
R='../../../ui/src/i18n/locales/'
def flat(o,p=''):
    r={}
    for k,v in o.items():
        q=p+'.'+k if p else k
        if isinstance(v,dict): r.update(flat(v,q))
        else: r[q]=v
    return r
en=flat(json.load(open(R+'en.json',encoding='utf8')))
es=flat(json.load(open(R+'es.json',encoding='utf8')))
items=[]
auto={}
for k,v in en.items():
    if k.endswith('_one') and k[:-4]+'_other' in en: continue
    noletters = not re.search(r'[A-Za-z]{2}',re.sub(r'\{\{.*?\}\}','',v))
    same = es.get(k)==v and not re.search(r'[a-z]{4,} [a-z]{3,}',v)
    if same or noletters:
        auto[k]=v; continue
    items.append((k,v))
print(len(items),len(auto),sum(len(v) for _,v in items))
json.dump(auto,open('ui_auto.json','w',encoding='utf8'),ensure_ascii=False)
json.dump([k for k,_ in items],open('ui_keys.json','w',encoding='utf8'))
cur=[];size=0;n=0;last=None
def flush():
    global cur,size,n
    if cur:
        open(f'ui_in_{n:02d}.txt','w',encoding='utf8',newline='\n').write('\n'.join(cur)+'\n'); n+=1; cur=[];size=0
for i,(k,v) in enumerate(items):
    top=k.split('.')[0]
    if top!=last: cur.append('## '+top); last=top
    t=v.replace('\\','\\\\').replace('\n','\\n')
    line=f'{i}|{t}'; cur.append(line); size+=len(line)
    if size>22000: flush()
flush()
print(n)
