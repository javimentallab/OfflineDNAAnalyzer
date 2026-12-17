import json,collections
d=json.load(open('ui/src/i18n/locales/en.json',encoding='utf8'))
def f(o,p=''):
    for k,v in o.items():
        if isinstance(v,dict): yield from f(v,p+k+'.')
        else: yield p+k,v
l=list(f(d))
print(len(l))
print('nl',sum('\n' in v for k,v in l),'tab',sum('\t' in v for k,v in l),'bs',sum(chr(92) in v for k,v in l),'q',sum('"' in v for k,v in l))
print(collections.Counter(type(v).__name__ for k,v in l))
print(sum(k.endswith('_one') for k,v in l),sum(k.endswith('_other') for k,v in l))
print(sorted(collections.Counter(k.split('.')[0] for k,v in l).items(), key=lambda x:-x[1])[:20])
