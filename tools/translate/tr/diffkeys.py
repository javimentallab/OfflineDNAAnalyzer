import json
root='<repo>/'
old=json.load(open('ui/flat.json',encoding='utf-8'))
d=json.load(open(root+'ui/src/i18n/locales/en.json',encoding='utf-8'))
new=[]
def w(o,p=''):
    for k,v in o.items():
        if isinstance(v,dict): w(v,p+k+'.')
        else: new.append((p+k,v))
w(d)
od=dict(old);nd=dict(new)
print(len(old),len(new))
print('added',[k for k in nd if k not in od][:60])
print('removed',[k for k in od if k not in nd])
print('changed',[k for k in nd if k in od and nd[k]!=od[k]])
