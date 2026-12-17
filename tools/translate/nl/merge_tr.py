import sys
n=sys.argv[1]
src=[l.rstrip('\n').split('\t') for l in open(f'cond_in_{n}.txt',encoding='utf-8') if l.strip()]
tr=[l.rstrip('\n') for l in open(f'tr_{n}.txt',encoding='utf-8') if l.strip()]
assert len(src)==len(tr),(len(src),len(tr))
open(f'cond_out_{n}.txt','w',encoding='utf-8',newline='\n').write(''.join(f'{s[0]}\t{t}\n' for s,t in zip(src,tr)))
for i in (0,150,300,450,len(src)-1): print(src[i][1],'|',tr[i])
