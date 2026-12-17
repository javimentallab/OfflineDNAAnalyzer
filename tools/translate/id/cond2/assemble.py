import re,sys,glob
keys=[l.rstrip('\n').split('\t',1) for l in open('keys.txt',encoding='utf-8')]
vals={}
for f in sorted(glob.glob('v00*.txt')):
    for l in open(f,encoding='utf-8'):
        l=l.rstrip('\n')
        if not l: continue
        n,v=l.split('|',1); n=int(n)
        assert n not in vals,('dup',n)
        vals[n]=v
def tc(k):
    w=k.split(' ')
    out=[]
    for i,x in enumerate(w):
        if i==0:
            out.append('Hemoglobin' if x=='HEMOGLOBIN' else x); continue
        out.append(re.sub(r'[A-Za-z]+',lambda m:m.group(0)[:1]+m.group(0)[1:].lower(),x))
    return ' '.join(out)
out=[];bad=0
for n,k in keys:
    n=int(n)
    if n not in vals: print('falta',n,k); bad+=1; continue
    v=vals[n]
    if v=='=': v=tc(k)
    out.append((k.replace('%3B',';') if False else k,v))
assert len(out)==2600-bad
if bad: sys.exit(1)
with open('../conditions_part2.tsv','w',encoding='utf-8',newline='\n') as f:
    for k,v in out:
        assert '\t' not in v and v.strip()
        f.write(k+'\t'+v+'\n')
print(len(out))
