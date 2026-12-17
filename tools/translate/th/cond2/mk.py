import sys
n=sys.argv[1]; start=int(sys.argv[2])  # 0-based key offset
ks=open('keys.txt',encoding='utf-8').read().split('\n')
L=open(f't{n}.txt',encoding='utf-8').read().split('\n')[:-1]
out=[]
for i,v in enumerate(L):
    k=ks[start+i]
    if v=='=K': v=k.replace('%3B',';')
    out.append(v)
print(n,len(L))
open(f'o{n}.txt','w',encoding='utf-8',newline='\n').write('\n'.join(out)+'\n')
