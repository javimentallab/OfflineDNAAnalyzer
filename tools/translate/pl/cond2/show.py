import sys,lib
n=int(sys.argv[1]);t=h=0
for l in open('in_%d.txt'%n,encoding='utf-8'):
    i,k=l.rstrip('\n').split('\t');t+=1
    if lib.rule(k): h+=1
    else: print(i,k,sep='|')
print('#',t,h,file=sys.stderr)
