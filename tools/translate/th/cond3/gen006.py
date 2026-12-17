import re
keys=open('rest_all.txt',encoding='utf-8').read().split('\n')[1:]
out=[]
for l in keys:
    if not l: continue
    i,k=l.split('\t',1); i=int(i)
    if not 1699<=i<=2051: continue
    m=re.fullmatch(r'(?i)Spermatogenic failure (\d+)',k)
    if m: out.append((i,'ภาวะการสร้างอสุจิล้มเหลว ชนิดที่ '+m[1])); continue
    m=re.fullmatch(r'(?i)Spermatogenic failure, X-linked, (\d+)',k)
    if m: out.append((i,'ภาวะการสร้างอสุจิล้มเหลว ถ่ายทอดทางโครโมโซม X ชนิดที่ '+m[1])); continue
    m=re.fullmatch(r'(?i)Spinocerebellar ataxia, autosomal recessive (\d+)',k)
    if m: out.append((i,'โรคอะแท็กเซียของสมองน้อยและไขสันหลัง ออโตโซมด้อย ชนิดที่ '+m[1])); continue
    m=re.fullmatch(r'(?i)Spinocerebellar ataxia (\d+)',k)
    if m: out.append((i,'โรคอะแท็กเซียของสมองน้อยและไขสันหลัง ชนิดที่ '+m[1])); continue
    m=re.fullmatch(r'(?i)Systemic lupus erythematosus, susceptibility to, (\d+)',k)
    if m: out.append((i,'ความไวต่อโรคลูปัสเอริทีมาโทซัสแบบระบบ ชนิดที่ '+m[1])); continue
    m=re.fullmatch(r'(?i)systemic lupus erythematosus (\d+)',k)
    if m: out.append((i,'โรคลูปัสเอริทีมาโทซัสแบบระบบ ชนิดที่ '+m[1])); continue
    m=re.fullmatch(r'(?i)systemic lupus erythematosus related to (\w+)',k)
    if m: out.append((i,'โรคลูปัสเอริทีมาโทซัสแบบระบบที่เกี่ยวข้องกับ '+m[1]))
open('g006.txt','w',encoding='utf-8',newline='\n').write(''.join('%d\t%s\n'%x for x in out))
print(len(out))
