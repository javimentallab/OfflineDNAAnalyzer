import json,os
here=os.path.dirname(os.path.abspath(__file__))
root=os.path.abspath(os.path.join(here,'..','..','..'))
es=json.load(open(os.path.join(root,'ui/src/i18n/populations/es.json'),encoding='utf8'))
vals=open(os.path.join(here,'pop_out.txt'),encoding='utf8').read().split(chr(10))
if vals[-1]=='': vals=vals[:-1]
print(len(es),len(vals))
assert len(es)==len(vals)
out=dict(zip(es.keys(),vals))
with open(os.path.join(root,'ui/src/i18n/populations/cs.json'),'w',encoding='utf8',newline=chr(10)) as f:
    f.write(json.dumps(out,ensure_ascii=False,indent=2)+chr(10))
