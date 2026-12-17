import os
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(here, '..', '..', '..'))
src = os.path.join(root, 'crates/dna-health/data/fda/es.tsv')
tr = {}
for l in open(os.path.join(here, 'fda_da.tsv'), encoding='utf8'):
    l = l.rstrip('\n')
    if l:
        k, v = l.split('\t')
        tr[k] = v
out = []
same = 0
for l in open(src, encoding='utf8'):
    l = l.rstrip('\n')
    if not l:
        continue
    k = l.split('\t')[0]
    if k in tr:
        out.append(f'{k}\t{tr[k]}')
    else:
        out.append(f'{k}\t{k}')  # drug names the same in Danish
        same += 1
dst = os.path.join(root, 'crates/dna-health/data/fda/da.tsv')
open(dst, 'w', encoding='utf8', newline='\n').write('\n'.join(out) + '\n')
print(len(out), 'same as English:', same)
print([l.split('\t')[0] for l in out if l.split('\t')[0] == l.split('\t')[1]][:80])
