import json,re,glob
root='<repo>/'
lst=json.load(open('pl/parts.json',encoding='utf-8'))
m={}
for f in sorted(glob.glob('pl/p_*.txt')):
    for l in open(f,encoding='utf-8'):
        l=l.rstrip(chr(10))
        if l:
            i,_,t=l.partition(chr(9)); m[lst[int(i)]]=t
print(len(m),'of',len(lst))
es=open(root+'ui/src/i18n/places/es.json',encoding='utf-8').read()
keys=list(json.loads(es).keys())
sp=re.compile(r'([(),])')
out={}
for k in keys:
    segs=sp.split(k);r=[]
    for s in segs:
        st=s.strip()
        if st in m and s not in '(),':
            lead=s[:len(s)-len(s.lstrip())];trail=s[len(s.rstrip()):]
            r.append(lead+m[st]+trail)
        else: r.append(s)
    out[k]=''.join(r)
lines=['{']
items=list(out.items())
for i,(k,v) in enumerate(items):
    lines.append(json.dumps(k,ensure_ascii=False)+': '+json.dumps(v,ensure_ascii=False)+(',' if i<len(items)-1 else ''))
lines.append('}')
open(root+'ui/src/i18n/places/tr.json','w',encoding='utf-8',newline='\n').write('\n'.join(lines)+'\n')
chg=sum(1 for k,v in out.items() if k!=v)
print(len(out),'keys',chg,'changed')
json.load(open(root+'ui/src/i18n/places/tr.json',encoding='utf-8'))
# sample
for k in list(out)[:3]+list(out)[1000:1003]: print(k,'=>',out[k])
