import glob,json,os,re,sys
here=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,here)
from rules_cond import rule
keys=json.load(open(os.path.join(here,'cond_keys.json'),encoding='utf8'))
bases=json.load(open(os.path.join(here,'cond_bases.json'),encoding='utf8'))
def load(pat):
    d={}
    for f in sorted(glob.glob(os.path.join(here,pat))):
        for l in open(f,encoding='utf8').read().split('\n'):
            if '::' in l:
                i,s=l.split('::',1)
                if i.isdigit() and s.strip() and '\t' not in s: d[int(i)]=s.strip()
    return d
man=load('cond_out_*.txt'); bt=load('cb_out_*.txt')
btr={bases[i]:v for i,v in bt.items() if i<len(bases)}
S=re.compile(r'^(.*?)((,?)\s+(type\s+)?(\d+[A-Za-z]{0,2}|[IVX]+))$')
rows=[]
for i,k in enumerate(keys):
    if i<450:
        if i in man: rows.append((k,man[i]))
        continue
    r=rule(k)
    if r: rows.append((k,r)); continue
    m=S.match(k); b=m.group(1) if m else k
    if b in btr:
        t=btr[b]
        if m:
            t+=(m.group(3) or '')+' '+('tyyppi ' if m.group(4) else '')+m.group(5)
        rows.append((k,t))
dst=os.path.join(here,'..','..','..','crates','dna-health','data','conditions','fi.tsv')
open(dst,'w',encoding='utf8',newline='\n').write(''.join(f'{a}\t{b}\n' for a,b in rows))
print(len(rows),'of',len(keys))
