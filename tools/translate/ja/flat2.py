import json
NL=chr(10); BS=chr(92)
d=json.load(open('../../../ui/src/i18n/locales/en.json',encoding='utf-8'))
out=[]
def walk(o,p):
    if isinstance(o,dict):
        for k,v in o.items(): walk(v,p+[k])
    else: out.append((p,o))
walk(d,[])
print(sum(1 for p,v in out[:719] if NL in v or '\r' in v))
cur=[];ci=3;size=0
def flush():
    global cur,ci,size
    if cur:
        open('ui_in_%02d.txt'%ci,'w',encoding='utf-8',newline=NL).write(NL.join(cur)+NL); ci+=1; cur=[]; size=0
for i,(p,v) in enumerate(out):
    if i<719: continue
    s=v.replace('\r','').replace(NL,BS+'n')
    cur.append('%d\t%s'%(i,s)); size+=len(s)
    if size>16000: flush()
flush(); print(ci)
