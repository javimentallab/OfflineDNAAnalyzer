import glob, re
base = r'<repo>/tools/translate/ko/'
src = r'<repo>/crates/dna-health/data/conditions/es.tsv'
rows = [l for l in open(src, encoding='utf-8').read().split('\n') if l and not l.startswith('#')]
rows = rows[5200:]
keys = [r.split('\t')[0] for r in rows]
assert keys == open(base+'cond3/keys.txt', encoding='utf-8').read().split('\n')[:len(keys)]
vals = {}
for f in sorted(glob.glob(base+'cond3/b0*.txt')):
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
    if not v or '\t' in v or '%3B' in v: bad.append(i)
    if '%3B' in k and ';' not in v: bad.append(('semi', i))
    if re.search(r'[\u4e00-\u9fff\u3040-\u30ff]', v): bad.append(('cjk', i))
    out.append(k + '\t' + v)
print('bad', bad)
print('keys with %3B', [i for i,k in enumerate(keys,1) if '%3B' in k])
if not missing and not bad:
    open(base+'conditions_part3.tsv', 'w', encoding='utf-8', newline='\n').write('\n'.join(out) + '\n')
    en = [i for i, v in vals.items() if re.fullmatch(r'[A-Za-z0-9 ,\-/()]+', v)]
    print('only-latin values:', [(i, vals[i]) for i in en][:40])
    print('written')
