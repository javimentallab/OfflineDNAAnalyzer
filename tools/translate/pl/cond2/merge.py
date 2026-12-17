import sys,glob,re
# build: man_N + g6pd_N + rule -> out_N
import lib
for n in range(8):
    try: ins=[l.rstrip('\n').split('\t') for l in open('in_%d.txt'%n,encoding='utf-8')]
    except FileNotFoundError: continue
    man={}
    for f in ('man_%d.txt'%n,'g6pd_%d.txt'%n,'hb_%d.txt'%n,'hp_%d.txt'%n,'auto_%d.txt'%n,'man_%da.txt'%n):
        try:
            for l in open(f,encoding='utf-8'):
                l=l.rstrip('\n')
                if l: i,t=l.split('|',1); man[int(i)]=t
        except FileNotFoundError: pass
    out=[];miss=0
    for i,k in ins:
        t=man.get(int(i)) or lib.rule(k)
        if t is None: miss+=1; continue
        out.append(f"{i}|{t}")
    open('out_%d.txt'%n,'w',encoding='utf-8',newline='\n').write("\n".join(out)+"\n")
    print(n,len(ins),len(out),'missing',miss)
