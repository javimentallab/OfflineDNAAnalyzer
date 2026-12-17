import json,collections,glob
OD=collections.OrderedDict
d=json.load(open('../../../ui/src/i18n/locales/en.json',encoding='utf-8'),object_pairs_hook=OD)
leaves=[]
def walk(o,p):
    if isinstance(o,dict):
        for k,v in o.items(): walk(v,p+[k])
    else: leaves.append((p,o))
walk(d,[])
old=[]
for f in sorted(glob.glob('in/ui_*.txt')):
    for l in open(f,encoding='utf-8'):
        l=l.rstrip('\n'); i,k,t=l.split('|',2)
        if i[-1] in 'fm': continue
        old.append((i,k,t))
def tail(p): return '.'.join(map(str,p[-2:])) if len(p)>1 else str(p[0])
oi=0; mapping=[]; new=[]
for idx,(p,v) in enumerate(leaves):
    t=json.dumps(v,ensure_ascii=False)[1:-1]
    if oi<len(old) and old[oi][1]==tail(p) and old[oi][2]==t:
        mapping.append(old[oi][0]); oi+=1
    else:
        mapping.append(None); new.append((idx,p,v))
print(oi,len(old),len(new))
json.dump(mapping,open('mapping.json','w'))
with open('in/ui_new.txt','w',encoding='utf-8',newline='\n') as f:
    for n,(idx,p,v) in enumerate(new):
        f.write('N%d|%s|%s\n'%(n,'.'.join(map(str,p)),json.dumps(v,ensure_ascii=False)[1:-1]))
        print(n,idx,'.'.join(map(str,p)))
