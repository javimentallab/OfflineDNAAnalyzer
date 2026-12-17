import json,re,glob,os,sys
here=os.path.dirname(os.path.abspath(__file__))
ins={};outs={}
for f in sorted(glob.glob(os.path.join(here,'in_ui_*.txt'))):
    n=os.path.basename(f)[6:8]
    for l in open(f,encoding='utf8'):
        l=l.rstrip('\n'); i,k,v=l.split('\t',2); ins[int(i)]=(k,json.loads(v),n)
for f in sorted(glob.glob(os.path.join(here,'out_ui_*.txt'))):
    for ln,l in enumerate(open(f,encoding='utf8'),1):
        l=l.rstrip('\n')
        if not l: continue
        try:
            i,v=l.split('\t',1); outs[int(i)]=json.loads(v)
        except Exception as e:
            print('BAD',f,ln,repr(l[:60]),e)
tok=lambda s:sorted(re.findall(r'\{\{[^}]*\}\}|</?\d+/?>|\n',s))
bad=0
for i,(k,v,n) in ins.items():
    if i not in outs:
        continue
    if tok(v)!=tok(outs[i]) or v.count('\n')!=outs[i].count('\n'):
        print('MISMATCH',i,k,tok(v),tok(outs[i])); bad+=1
miss=[i for i in ins if i not in outs]
print('in',len(ins),'out',len(outs),'missing',len(miss),'bad',bad, 'extra',[i for i in outs if i not in ins][:5])
if miss: print('first missing',miss[:3],ins[miss[0]][2])
