import re
keys=open('rest_all.txt',encoding='utf-8').read().split('\n')[1:]
out=[]
for l in keys:
    if not l: continue
    i,k=l.split('\t',1); i=int(i)
    if not 1359<=i<=1698: continue
    m=re.fullmatch(r'(?i)Retinitis pigmentosa (\d+)',k)
    if m: out.append((i,'โรคจอตาเสื่อมเม็ดสี ชนิดที่ '+m[1])); continue
    m=re.fullmatch(r'(?i)Schizophrenia (\d+)',k)
    if m: out.append((i,'โรคจิตเภท ชนิดที่ '+m[1]))
open('g005.txt','w',encoding='utf-8',newline='\n').write(''.join('%d\t%s\n'%x for x in out))
print(len(out),[x[0] for x in out])
