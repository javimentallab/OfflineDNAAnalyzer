"""Builds ui/src/i18n/locales/sv.json from en.json using the translated chunks (matched by KEY, not by position)."""
import json,re,glob,os,sys
here=os.path.dirname(os.path.abspath(__file__))
root=os.path.abspath(os.path.join(here,'..','..','..'))
enp=os.path.join(root,'ui/src/i18n/locales/en.json')
raw=open(enp,'rb').read()
d=json.loads(raw.decode('utf8'))
tr={}
idx2key={}
for f in sorted(glob.glob(os.path.join(here,'in_ui_*.txt'))):
    for l in open(f,encoding='utf8'):
        i,k,v=l.rstrip('\n').split('\t',2); idx2key[int(i)]=(k,json.loads(v))
for f in sorted(glob.glob(os.path.join(here,'out_ui_*.txt'))):
    for l in open(f,encoding='utf8'):
        l=l.rstrip('\n')
        if l:
            i,v=l.split('\t',1); tr[idx2key[int(i)][0]]=json.loads(v)
for f in sorted(glob.glob(os.path.join(here,'out_new_*.txt'))):
    for l in open(f,encoding='utf8'):
        l=l.rstrip('\n')
        if l:
            k,v=l.split('\t',1); tr[k]=json.loads(v)
tok=lambda s:sorted(re.findall(r'\{\{[^}]*\}\}|</?\d+/?>|\n|\n',s))
problems=[]
untranslated=[]
def conv(o,p):
    r={}
    for k,v in o.items():
        key='.'.join(p+[k])
        if isinstance(v,dict): r[k]=conv(v,p+[k])
        else:
            if key in tr:
                t=tr[key]
                if tok(v)!=tok(t): problems.append((key,'placeholder mismatch'))
                if not t.strip(): problems.append((key,'empty'))
                r[k]=t
            else:
                r[k]=v; untranslated.append(key)
    return r
out=conv(d,[])
txt=json.dumps(out,indent=2,ensure_ascii=False).replace('\n','\r\n')+('\r\n' if raw.endswith(b'\n') else '')
dst=os.path.join(root,'ui/src/i18n/locales/sv.json')
if '--write' in sys.argv:
    open(dst,'w',encoding='utf-8',newline='').write(txt)
    print('written',dst)
print('problems',problems[:10],len(problems))
need=[k for k in untranslated]
print('kept as in en (no letters or missing):',len(untranslated))
miss=[k for k in untranslated if re.search(r'[A-Za-z]{2,}',re.sub(r'\{\{[^}]*\}\}|</?\d+/?>','',dict(( '.'.join(p+[k2]) ,v) for p,k2,v in [])) if False else '')]
print([k for k in untranslated][:40])
