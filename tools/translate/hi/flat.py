import json,sys
def walk(o,p=''):
    if isinstance(o,dict):
        for k,v in o.items(): yield from walk(v,p+'\x1f'+k if p else k)
    else: yield p,o
en=json.load(open('ui/src/i18n/locales/en.json',encoding='utf-8'))
L=list(walk(en))
if __name__=='__main__':
    a,b=int(sys.argv[1]),int(sys.argv[2])
    for i in range(a,min(b,len(L))):
        k,v=L[i]
        print(i,k.replace('\x1f','.'),'=>',json.dumps(v,ensure_ascii=False),sep='\t')
