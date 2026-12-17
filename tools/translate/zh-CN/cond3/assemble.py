import sys,glob
sys.path.insert(0,'.')
import rules
keys=[l.rstrip('\n') for l in open('keys.txt',encoding='utf8')]
hand={}
for f in sorted(glob.glob('b*.txt')):
    for l in open(f,encoding='utf8'):
        l=l.rstrip('\n')
        if l:
            i,t=l.split('|',1); assert int(i) not in hand,i; hand[int(i)]=t
def comma(s):
    out=[]
    for n,c in enumerate(s):
        if c==',':
            p=s[n-1] if n else ''; q=s[n+1] if n+1<len(s) else ''
            out.append(c if p.isdigit() and (q.isdigit() or q=='X') else '，')
        else: out.append(c)
    return ''.join(out)
rows=[];bad=0
for n,k in enumerate(keys,1):
    v=hand.get(n) or rules.tr(k.replace('%3B',';'))
    if not v: print('MISSING',n,k);bad+=1;continue
    v=comma(v.replace('%3B',';').strip())
    assert '\t' not in v and v
    rows.append(k+'\t'+v)
if not bad:
    open('../conditions_part3.tsv','w',encoding='utf8',newline='\n').write('\n'.join(rows)+'\n')
print(len(rows),bad)
