import glob,re,sys
src=[l.rstrip('\n') for l in open('crates/dna-health/data/conditions/es.tsv',encoding='utf8') if not l.startswith('#') and l.strip()][5200:]
tr={}
for f in sorted(glob.glob('tools/translate/id/cond3/out_*.txt')):
    for l in open(f,encoding='utf8').read().split('\n'):
        if not l: continue
        n,t=l.split('|',1); tr[int(n)]=t.strip()
tr[1581]='Gangguan pendengaran sensorineural'
tr[1891]='Karsinoma spinoselular'
out=[];bad=0
for i,l in enumerate(src,1):
    k=l.split('\t')[0]; v=tr.get(i)
    if not v or '\t' in v: print('BAD',i,k); bad+=1; continue
    out.append(k+'\t'+v)
print(len(src),len(out),bad, '%3B' in ''.join(l.split('\t')[0] for l in src))
open('tools/translate/id/conditions_part3.tsv','w',encoding='utf8',newline='\n').write('\n'.join(out)+'\n')
