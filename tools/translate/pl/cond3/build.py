import sys,re,glob
sys.path.insert(0,'.')
import rulelib,rules2
ks=[l.rstrip('\n').split('\t') for l in open('keys.tsv',encoding='utf-8')]
man={}
for f in sorted(glob.glob('man_*.txt')):
    for l in open(f,encoding='utf-8'):
        l=l.rstrip('\n')
        if l:
            i,t=l.split('|',1); man[int(i)]=t
out=[];miss=[]
for i,k in ks:
    t=man.get(int(i)) or rules2.rule2(k) or rulelib.rule(k)
    if t is None: miss.append((i,k)); continue
    t=re.sub(r' {2,}',' ',t).strip()
    out.append((k,t))
for i,k in miss: print('MISSING',i,k)
print(len(out),len(miss))
if not miss:
    open('../conditions_part3.tsv','w',encoding='utf-8',newline='\n').write(''.join(f"{k}\t{t}\n" for k,t in out))
