import glob,re,collections
vals=collections.defaultdict(set)
for f in sorted(glob.glob('v*.txt')+glob.glob('m*.txt')+glob.glob('auto_*.txt')):
    for l in open(f,encoding='utf-8').read().split('\n'):
        if l:
            i,v=l.split('\t',1); vals[int(i)].add((v,f))
keys=open('keys.txt',encoding='utf-8').read().split('\n')[:-1]
out=[];bad=0
for i,k in enumerate(keys,1):
    s=vals.get(i)
    if not s: print('MISSING',i);bad+=1;continue
    vs={v for v,_ in s}
    if len(vs)>1: print('CONFLICT',i,s)
    v=sorted(vs)[0] if len(vs)==1 else [v for v,f in s if not f.startswith('auto')][0]
    assert '\t' not in v and '\n' not in v and v.strip()==v and v
    if '%3B' in v: print('PCT',i)
    if not re.search('[฀-๿]',v): print('NOTHAI',i,k,v)
    out.append(k+'\t'+v.replace('%3B',';'))
open('../conditions_part1.tsv','w',encoding='utf-8',newline='\n').write('\n'.join(out)+'\n')
print(len(out),'bad',bad)
