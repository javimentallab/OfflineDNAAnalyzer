import re, sys, glob, os
d = os.path.dirname(os.path.abspath(__file__))
src = open(os.path.join(d, 'src.tsv'), encoding='utf-8').read().split('\n')
src = [l for l in src if l != '']
keys = [l.split('\t')[0] for l in src]
vals = []
for f in sorted(glob.glob(os.path.join(d, 'out_*.txt'))):
    for l in open(f, encoding='utf-8').read().split('\n'):
        if not l.strip():
            continue
        n, v = l.split('\t', 1)
        vals.append(v.strip())
print('keys', len(keys), 'vals', len(vals))
assert len(keys) == len(vals)
bad = 0
out = []
for i, (k, v) in enumerate(zip(keys, vals), 1):
    v = v.replace('%3B', ';')
    if not v or '\t' in v or '\n' in v:
        print('bad', i, k); bad += 1
    if not re.search(r'[֐-׿]', v) and not re.fullmatch(r'[A-Za-z0-9 :;,().\\/+\-]+', v):
        print('nohebrew', i, k, v); bad += 1
    elif not re.search(r'[֐-׿]', v):
        print('latin-only', i, k, '->', v)
    out.append(k + '\t' + v)
print('bad', bad)
dst = os.path.join(d, '..', 'conditions_part2.tsv')
open(dst, 'w', encoding='utf-8', newline='\n').write('\n'.join(out) + '\n')
