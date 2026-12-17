import re
out=[]
for l in open('in_02.txt',encoding='utf8'):
    a=l.rstrip('\n').split('\t')
    m=re.match(r'^G6PD ([A-Z0-9+\- ]+)$',a[1])
    if m and a[1]!='G6PD A+' or a[1]=='G6PD A+':
        n=a[1][5:]
        if n=='A+': v='G6PD A+'
        else: v='G6PD '+' '.join('-'.join(p.capitalize() for p in w.split('-')) for w in n.split(' ')).replace('-Like','-szerű')
        out.append(f'{a[0]}\t{v}')
open('out_02a.txt','w',encoding='utf8',newline='\n').write('\n'.join(out)+'\n')
print(len(out))
