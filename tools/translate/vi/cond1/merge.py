import re
keys=open('keys.txt',encoding='utf-8').read().split('\n')[:-1]
tr={}
def load(f):
    for l in open(f,encoding='utf-8'):
        l=l.rstrip('\n')
        if not l: continue
        i,v=l.split('\t',1); tr[int(i)]=v
for n in ('00','01'): load(f'out_{n}.txt')
for n in ('02','03','04','05','06'): load(f'tpl_{n}.txt'); load(f'hand_{n}.txt')
miss=[i for i in range(len(keys)) if i not in tr]
print('faltan',len(miss),miss[:30])
bad=[i for i,v in tr.items() if not v.strip() or '\t' in v or '\n' in v]
print('malos',bad)
if not miss:
    out=[]
    for i,k in enumerate(keys): out.append(k+'\t'+tr[i]+'\n')
    open('../conditions_part1.tsv','w',encoding='utf-8',newline='\n').writelines(out)
    print(len(out))
