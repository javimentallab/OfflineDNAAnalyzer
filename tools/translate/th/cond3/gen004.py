import re
keys=open('rest_all.txt',encoding='utf-8').read().split('\n')[1:]
out=[]
for l in keys:
    if not l: continue
    i,k=l.split('\t',1); i=int(i)
    if not 1021<=i<=1083: continue
    m=re.fullmatch(r'(?i)Premature ovarian failure (\d+)',k)
    if m: out.append((i,'ภาวะรังไข่หยุดทำงานก่อนวัย ชนิดที่ '+m[1])); continue
    m=re.fullmatch(r'(?i)primary ciliary dyskinesia (\d+)',k)
    if m: out.append((i,'ภาวะซิเลียเคลื่อนไหวผิดปกติปฐมภูมิ ชนิดที่ '+m[1])); continue
    if k=='Premature ovarian failure': out.append((i,'ภาวะรังไข่หยุดทำงานก่อนวัย'))
open('g004.txt','w',encoding='utf-8',newline='\n').write(''.join('%d\t%s\n'%x for x in out))
print(len(out))
