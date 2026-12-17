import json,re,os,glob
here=os.path.dirname(os.path.abspath(__file__))
root=os.path.abspath(os.path.join(here,'..','..','..'))
en=json.load(open(os.path.join(root,'ui/src/i18n/locales/en.json'),encoding='utf8'))
tr={}
for f in sorted(glob.glob(os.path.join(here,'out_ui_*.txt'))):
    for n,l in enumerate(open(f,encoding='utf8'),1):
        l=l.rstrip('\n')
        if not l: continue
        k,v=l.split('\t',1)
        try: tr[k]=json.loads(v)
        except Exception as e: print('BAD',f,n,k,e)
miss=[];bad=[];same=[]
tok=lambda s:sorted(re.findall(r'\{\{[^}]*\}\}|</?\d+/?>|\n',s))
def walk(d,p=''):
    o={}
    for k,v in d.items():
        key=p+k
        if isinstance(v,dict): o[k]=walk(v,key+'.')
        else:
            if key in tr:
                t=tr[key]
                if tok(t)!=tok(v): bad.append(key)
                if not t.strip(): bad.append(key)
                o[k]=t
            else:
                o[k]=v; miss.append(key)
    return o
de=walk(en)
s=json.dumps(de,ensure_ascii=False,indent=2).replace('\n','\r\n')+'\r\n'
open(os.path.join(root,'ui/src/i18n/locales/de.json'),'w',encoding='utf8',newline='').write(s)
extra=[k for k in tr if k not in set(miss) and False]
print('translated',len(tr),'kept-from-en',len(miss),'placeholder problems',bad)
open(os.path.join(here,'kept_from_en.txt'),'w',encoding='utf8').write('\n'.join(miss))
