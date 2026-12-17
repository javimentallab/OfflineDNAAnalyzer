import json,sys
e=json.load(open('../../../ui/src/i18n/locales/en.json',encoding='utf-8'))
def g(k):
    n=e
    for p in k.split('.'): n=n[p]
    return n
for k in sys.argv[1:]: print(k,'=',repr(g(k)))
