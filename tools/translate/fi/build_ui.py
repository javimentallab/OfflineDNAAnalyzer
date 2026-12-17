import json,os,re,glob,sys
here=os.path.dirname(os.path.abspath(__file__))
root=os.path.join(here,'..','..','..')
enp=os.path.join(root,'ui/src/i18n/locales/en.json')
raw=open(enp,encoding='utf8',newline='').read()
en=json.loads(raw)
keys=json.load(open(os.path.join(here,'ui_keys.json'),encoding='utf8'))
tr={}
for f in sorted(glob.glob(os.path.join(here,'ui_out_*.txt'))):
    for ln in open(f,encoding='utf8').read().split('\n'):
        if not ln.strip(): continue
        i,s=ln.split('::',1)
        tr[int(i)]=s
FIX=[('luottamusvälineen','luottamusvälin')]
def flat(o,p=''):
    for k,v in o.items():
        if isinstance(v,dict): yield from flat(v,p+k+'.')
        else: yield p+k,v
src=dict(flat(en))
extra=json.load(open(os.path.join(here,'extra_ui.json'),encoding='utf8'))
missing=[i for i in range(len(keys)) if i not in tr]
print('missing',len(missing),missing[:20])
tok=re.compile(r'\{\{[^}]+\}\}|<\/?\d+\/?>|\n')
bad=0;res={}
for i,k in enumerate(keys):
    if i not in tr: continue
    s=tr[i]
    for a,b in FIX: s=s.replace(a,b)
    try: v=json.loads('"'+s+'"')
    except Exception as e: print('JSONERR',i,k,e); bad+=1; continue
    e=src[k]
    if sorted(tok.findall(e))!=sorted(tok.findall(v)) and sorted(re.findall(r'\{\{[^}]+\}\}|<\/?\d+\/?>',e))!=sorted(re.findall(r'\{\{[^}]+\}\}|<\/?\d+\/?>',v)):
        print('TOKMISMATCH',i,k,tok.findall(e),tok.findall(v)); bad+=1
    if '\n' in e and '\n' not in v: print('NEWLINE',i,k)
    if not v.strip(): print('EMPTY',i,k); bad+=1
    res[k]=v
for k,v in extra.items(): res[k]=v
def build(o,p=''):
    out={}
    for k,v in o.items():
        if isinstance(v,dict): out[k]=build(v,p+k+'.')
        else: out[k]=res.get(p+k,v)
    return out
out=build(en)
# check roundtrip format of en
fmt=json.dumps(en,ensure_ascii=False,indent=2)
print('en fmt identical (LF):',fmt.replace('\r\n','\n')==raw.replace('\r\n','\n'), 'crlf' , '\r\n' in raw, 'endnl', raw.endswith('\n'))
txt=json.dumps(out,ensure_ascii=False,indent=2)
if raw.endswith('\n'): txt+='\n'
txt=txt.replace('\n','\r\n')
dst=os.path.join(root,'ui/src/i18n/locales/fi.json')
if bad==0 and not missing:
    open(dst,'w',encoding='utf8',newline='').write(txt); print('written',dst,len(res))
else: print('NOT written; bad',bad)
# untranslated check
same=[k for k,v in res.items() if v==src[k] and len(v)>25]
print('same-as-english >25 chars:',len(same),same[:10])
