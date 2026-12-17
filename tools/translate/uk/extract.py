import json,sys,collections
src='../../../ui/src/i18n/locales/en.json'
d=json.load(open(src,encoding='utf-8'),object_pairs_hook=collections.OrderedDict)
leaves=[]
def walk(o,p):
    if isinstance(o,dict):
        for k,v in o.items(): walk(v,p+[k])
    elif isinstance(o,list):
        for i,v in enumerate(o): walk(v,p+[i])
    else: leaves.append((p,o))
walk(d,[])
print(len(leaves), sum(len(v) for p,v in leaves if isinstance(v,str)))
import re
print(sum(1 for p,v in leaves if not isinstance(v,str)))
print(sum(1 for p,v in leaves if isinstance(p[-1],str) and p[-1].endswith('_one')))
print(sum(1 for p,v in leaves if isinstance(v,str) and '\n' in v))
# length distribution
import statistics
L=[len(v) for p,v in leaves if isinstance(v,str)]
print(statistics.mean(L), max(L))
# top sections sizes
c=collections.Counter()
for p,v in leaves: c[p[0]]+=len(v) if isinstance(v,str) else 0
print(c.most_common(30))
