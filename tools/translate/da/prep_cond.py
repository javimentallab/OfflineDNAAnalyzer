import os
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(here, '..', '..', '..'))
keys = []
for l in open(os.path.join(root, 'crates/dna-health/data/conditions/es.tsv'), encoding='utf8'):
    l = l.rstrip('\n')
    if l:
        keys.append(l.split('\t')[0])
open(os.path.join(here, 'cond_keys.txt'), 'w', encoding='utf8', newline='\n').write('\n'.join(keys) + '\n')
N = 650
for i in range(0, len(keys), N):
    with open(os.path.join(here, 'cin_%02d.txt' % (i // N)), 'w', encoding='utf8', newline='\n') as f:
        for j, k in enumerate(keys[i:i + N], i):
            f.write('%d\t%s\n' % (j, k))
print(len(keys), (len(keys) + N - 1) // N)
