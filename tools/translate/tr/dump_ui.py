import json
root='<repo>/'
d=json.load(open(root+'ui/src/i18n/locales/en.json',encoding='utf-8'))
flat=[]
def walk(o,p=''):
    for k,v in o.items():
        if isinstance(v,dict): walk(v,p+k+'.')
        else: flat.append((p+k,v))
walk(d)
json.dump(flat,open('ui/flat.json','w',encoding='utf-8'),ensure_ascii=False)
chunks=[];cur=[];size=0
for i,(k,v) in enumerate(flat):
    cur.append(i);size+=len(v)+10
    if size>16000: chunks.append(cur);cur=[];size=0
if cur: chunks.append(cur)
json.dump(chunks,open('ui/chunks.json','w'))
print(len(chunks))
