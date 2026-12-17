import json,collections,re,glob,sys
OD=collections.OrderedDict
src='../../../ui/src/i18n/locales/en.json'
raw=open(src,'rb').read()
d=json.loads(raw.decode('utf-8'),object_pairs_hook=OD)
# check roundtrip format
rt=json.dumps(d,indent=2,ensure_ascii=False).replace('\n','\r\n')
print('roundtrip identical (with/without trailing newline):', rt==raw.decode('utf-8'), rt+'\r\n'==raw.decode('utf-8'), raw.endswith(b'\r\n'))
leaves=[]
def walk(o,p):
    if isinstance(o,dict):
        for k,v in o.items(): walk(v,p+[k])
    else: leaves.append((p,o))
walk(d,[])
tr={}
mapping=json.load(open('mapping.json'))
newn=0
lid=[]
for m in mapping:
    if m is None:
        lid.append('N%d'%newn); newn+=1
    else: lid.append(m)
for f in sorted(glob.glob('out/ui_*.txt')):
    for n,l in enumerate(open(f,encoding='utf-8'),1):
        l=l.rstrip('\n')
        if not l: continue
        i,t=l.split('|',1)
        if i in tr: print('dup',i)
        tr[i]=t
for l in open('patches.txt',encoding='utf-8'):
    l=l.rstrip('\n')
    if l:
        i,t=l.split('|',1); tr[i]=t
def unesc(t): return json.loads('"'+t+'"')
ph=re.compile(r'\{\{[^}]+\}\}|<\d+/?>|</\d+>|<[a-z]+[^>]*>|\n')
def tokens(s): return sorted(ph.findall(s))
# build output list in order
out=[] # (path, value)
errs=0
i=0
L=len(leaves)
for idx,(p,v) in enumerate(leaves):
    k=p[-1]
    key=lid[idx]
    if k.endswith('_one') and idx+1<L and leaves[idx+1][0][-1]==k[:-4]+'_other':
        base=k[:-4]
        ids=[(key,'_one'),(lid[idx+1]+'f','_few'),(lid[idx+1]+'m','_many'),(lid[idx+1],'_other')]
        for tid,suf in ids:
            if tid not in tr: print('MISSING',tid,p); errs+=1; continue
            val=unesc(tr[tid])
            out.append((p[:-1]+[base+suf],val,tid))
        continue
    if k.endswith('_other') and idx>0 and leaves[idx-1][0][-1]==k[:-6]+'_one': continue
    if key not in tr: print('MISSING',key,p); errs+=1; continue
    out.append((p,unesc(tr[key]),key))
print('entries',len(out),'errors',errs)
# validate placeholders
enval={}
for idx,(p,v) in enumerate(leaves): enval[lid[idx]]=v
bad=0
for p,val,tid in out:
    base=re.match(r'(N?\d+)',tid).group(1)
    ev=enval[base]
    if not val.strip(): print('EMPTY',tid); bad+=1; continue
    # for plural one-forms, count may be absent in one (e.g. 'a person'); only warn on non-{{count}}
    if tokens(ev)!=tokens(val):
        te=set(tokens(ev)); tv=set(tokens(val))
        print('PH',tid,'.'.join(map(str,p[-2:])),'missing',te-tv,'extra',tv-te); bad+=1
print('placeholder problems',bad)
# nested build
root=OD()
for p,val,tid in out:
    cur=root
    for k in p[:-1]:
        cur=cur.setdefault(k,OD())
    cur[p[-1]]=val
if '--write' in sys.argv:
    dst='../../../ui/src/i18n/locales/uk.json'
    s=json.dumps(root,indent=2,ensure_ascii=False).replace('\n','\r\n')
    if raw.endswith(b'\r\n'): s+='\r\n'
    open(dst,'wb').write(s.encode('utf-8'))
    print('written',dst,len(s))
