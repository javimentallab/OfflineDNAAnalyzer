import json,re,os,glob,sys,difflib
here=os.path.dirname(os.path.abspath(__file__))
root=os.path.abspath(os.path.join(here,'..','..','..'))
en=json.load(open(os.path.join(root,'ui/src/i18n/locales/en.json'),encoding='utf8'))
def flat(d,p=''):
    for k,v in d.items():
        if isinstance(v,dict): yield from flat(v,p+k+'\x01')
        else: yield p+k,v
items=list(flat(en))
# old source entries: (id,lastkey,value)
old=[]
for f in sorted(glob.glob(os.path.join(here,'in_ui_*.txt'))):
    for line in open(f,encoding='utf8'):
        line=line.rstrip('\n')
        if line:
            i,k,v=line.split('\t',2); old.append((int(i),k,json.loads(v)))
old.sort()
tr={}
for f in sorted(glob.glob(os.path.join(here,'out_ui_*.txt'))):
    for ln,line in enumerate(open(f,encoding='utf8'),1):
        line=line.rstrip('\n')
        if not line: continue
        i,_,v=line.partition('\t')
        try: tr[int(i)]=json.loads(v)
        except Exception: print('BAD',f,ln)
# extra translations (new keys), keyed by full key
extra={}
ep=os.path.join(here,'extra_ui.json')
if os.path.exists(ep): extra=json.load(open(ep,encoding='utf8'))
def need(v):
    s=re.sub(r'\{\{[^}]*\}\}|</?\d+/?>','',v)
    return bool(re.search(r'[A-Za-z]{2,}',s))
sig_old=[(k,v) for i,k,v in old]
sig_new=[(k.split('\x01')[-1],v) for k,v in items if need(v)]
newidx=[n for n,(k,v) in enumerate(items) if need(v)]
sm=difflib.SequenceMatcher(None,sig_old,sig_new,autojunk=False)
amap={}
for a,b,sz in sm.get_matching_blocks():
    for t in range(sz): amap[b+t]=old[a+t][0]
out={};missing=[];errs=0
ph=lambda s:sorted(re.findall(r'\{\{[^}]*\}\}|</?\d+/?>',s))
pos={n:j for j,n in enumerate(newidx)}
for n,(k,v) in enumerate(items):
    if not need(v): out[k]=v; continue
    j=pos[n]
    if k.replace('\x01','.') in extra: t=extra[k.replace('\x01','.')]
    elif j in amap and amap[j] in tr: t=tr[amap[j]]
    else: missing.append((k.replace('\x01','.'),v)); out[k]=v; continue
    if ph(v)!=ph(t): errs+=1; print('PH',k,ph(v),ph(t))
    if v.count('\n')!=t.count('\n'): print('NL',k)
    out[k]=t
print('missing',len(missing),'ph errors',errs)
json.dump(dict(missing),open(os.path.join(here,'missing_ui.json'),'w',encoding='utf8'),ensure_ascii=False,indent=1)
def build(d,p=''):
    return {k:(build(v,p+k+'\x01') if isinstance(v,dict) else out[p+k]) for k,v in d.items()}
res=build(en)
if '--write' in sys.argv and not missing:
    txt=json.dumps(res,ensure_ascii=False,indent=2)
    p=os.path.join(root,'ui/src/i18n/locales/hu.json')
    with open(p,'w',encoding='utf8',newline='') as f: f.write(txt.replace('\n','\r\n')+'\r\n')
    print('written',len(items))
