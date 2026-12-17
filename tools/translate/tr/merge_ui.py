import json,glob,re
root='<repo>/'
NL=chr(10);ESC=chr(92)+'n'
flat=json.load(open('ui/flat.json',encoding='utf-8'))
tr={}
for f in sorted(glob.glob('ui/out_*.txt')):
    for l in open(f,encoding='utf-8'):
        l=l.rstrip(NL)
        if l:
            i,_,t=l.partition(chr(9)); tr[flat[int(i)][0]]=t.replace(ESC,NL)
tr.update(json.load(open('ui/new_keys.json',encoding='utf-8')))
raw=open(root+'ui/src/i18n/locales/en.json',encoding='utf-8',newline='').read()
en=json.loads(raw)
miss=[];same=0
def conv(o,p=''):
    global same
    r={}
    for k,v in o.items():
        if isinstance(v,dict): r[k]=conv(v,p+k+'.')
        else:
            if p+k not in tr: miss.append(p+k); r[k]=v
            else:
                r[k]=tr[p+k]
                if tr[p+k]==v: same+=1
    return r
out=conv(en)
print('missing',len(miss),miss[:5],'same',same)
tok=re.compile(r'\{\{[^}]*\}\}|</?\d+/?>|<[a-zA-Z][^>]*>')
bad=0
def chk(a,b,p=''):
    global bad
    for k,v in a.items():
        if isinstance(v,dict): chk(v,b[k],p+k+'.')
        else:
            if sorted(tok.findall(v))!=sorted(tok.findall(b[k])) or not b[k].strip(): bad+=1;print('BAD',p+k)
chk(en,out);print('bad',bad)
crlf='\r\n' in raw
txt=json.dumps(out,ensure_ascii=False,indent=2)
if raw.endswith('\n'): txt+='\n'
txt=txt.replace('\n','\r\n')
open(root+'ui/src/i18n/locales/tr.json','w',encoding='utf-8',newline='').write(txt)
print('crlf in en',crlf,'ends nl',raw.endswith('\n'))
