import re,sys
n=sys.argv[1]
skip={3547,3508}
def cap(w):
    if re.fullmatch(r'[A-Z]',w) or re.fullmatch(r'[A-Z]\(\d\)',w): return w
    if w=='OF': return 'of'
    if re.fullmatch(r'(\(?)([A-Z]+\.?)(\)?)',w) and w in('N.C.',): return w
    m=re.fullmatch(r'(\(?)(.*?)(\)?)',w)
    return m.group(1)+'-'.join(p.capitalize() for p in m.group(2).split('-'))+m.group(3)
out=[]
for l in open(f'in_{n}.txt',encoding='utf8'):
    a=l.rstrip('\n').split('\t')
    if int(a[0]) in skip: continue
    m=re.match(r'^(HEMOGLOBIN|HPRT) ([A-Z0-9 ().\-,\']+)$',a[1])
    if m:
        v=('Hemoglobin' if m.group(1)=='HEMOGLOBIN' else 'HPRT')+' '+' '.join(cap(w) for w in m.group(2).split(' '))
        out.append(f'{a[0]}\t{v}')
open(f'out_{n}a.txt','w',encoding='utf8',newline='\n').write('\n'.join(out)+'\n')
print(len(out))
