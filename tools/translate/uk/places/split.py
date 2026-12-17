import json,re,collections,sys
d=json.load(open('ui/src/i18n/places/es.json',encoding='utf-8'))
keys=list(d)
c=collections.Counter()
for k in keys:
    for p in re.split(r'[(),;]',k):
        p=p.strip()
        if p:c[p]+=1
print(len(keys),len(c))
json.dump(sorted(c),open('tools/translate/uk/places/parts.json','w',encoding='utf-8'),ensure_ascii=False,indent=0)
