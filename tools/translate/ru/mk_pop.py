import json,os
here=os.path.dirname(os.path.abspath(__file__))
root=os.path.normpath(os.path.join(here,'..','..','..'))
es=json.load(open(os.path.join(root,'ui/src/i18n/populations/es.json'),encoding='utf-8'))
tr={}
for l in open(os.path.join(here,'pop_out.txt'),encoding='utf-8'):
    l=l.rstrip('\n')
    if l:
        k,v=l.split('|',1); tr[k]=v
print('es',len(es),'ru',len(tr),'faltan',[k for k in es if k not in tr],'sobran',[k for k in tr if k not in es])
out={k:tr[k] for k in es if k in tr}
s=json.dumps(out,ensure_ascii=False,indent=2)+'\n'
open(os.path.join(root,'ui/src/i18n/populations/ru.json'),'w',encoding='utf-8',newline='\n').write(s)
