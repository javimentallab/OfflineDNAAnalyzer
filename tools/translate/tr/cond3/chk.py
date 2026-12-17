import re,sys
n=int(sys.argv[1]); a=int(sys.argv[2]); b=int(sys.argv[3])
S=open('rem.txt',encoding='utf8').read().split('\n')[a-1:b]
T=open(f'b0{n}.txt',encoding='utf8').read().split('\n')[:-1]
print(len(S),len(T))
def tok(s): return set(re.findall(r'[A-Z0-9]{2,}[A-Za-z0-9-]*|\b\d+\b',s.upper() if False else s))
for i,(s,t) in enumerate(zip(S,T)):
    ts=set(x.upper() for x in re.findall(r'\b[A-Za-z]*\d[A-Za-z0-9]*\b|\b[A-Z]{3,}[A-Z0-9-]*\b',s) if not x.isupper() or len(x)<8 )
    miss=[x for x in ts if x.upper() not in t.upper()]
    if miss and not s.isupper(): print(i+a,s,'|',t,miss); 
    if miss: 
        if i>3 and sys.argv[4:]==['first']: break
