import glob, re, sys
base = r'<repo>/tools/translate/ko/'
keys = open(base+'cond1/keys.txt', encoding='utf-8').read().split('\n')
if keys[-1] == '': keys.pop()
vals = {}
for f in sorted(glob.glob(base+'cond1/b0*.txt')):
    for line in open(f, encoding='utf-8').read().split('\n'):
        if not line.strip(): continue
        n, v = line.split('|', 1)
        n = int(n)
        assert n not in vals, ('dup', n)
        vals[n] = v.strip()
missing = [i for i in range(1, len(keys)+1) if i not in vals]
print('keys', len(keys), 'vals', len(vals), 'missing', missing[:20])
bad = []
out = []
for i, k in enumerate(keys, 1):
    v = vals.get(i, '')
    if not v or '\t' in v or re.search(r'%3B', v): bad.append(i)
    if '%3B' in k and ';' not in v: bad.append(('semi', i))
    out.append(k + '\t' + v)
print('bad', bad)
if not missing and not bad:
    open(base+'conditions_part1.tsv', 'w', encoding='utf-8', newline='\n').write('\n'.join(out) + '\n')
    en = [i for i, v in vals.items() if re.fullmatch(r'[A-Za-z0-9 ,\-/]+', v)]
    print('only-latin values:', [(i, vals[i]) for i in en][:20])
    print('written')
