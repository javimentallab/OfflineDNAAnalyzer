import glob, re, sys
base = r'<repo>'
rows = [l.rstrip('\n') for l in open(base + r'\crates\dna-health\data\conditions\es.tsv', encoding='utf-8') if not l.startswith('#') and l.strip()][:2600]
keys = [r.split('\t')[0] for r in rows]
tr = {}
for f in sorted(glob.glob(base + r'\tools\translate\he\cond1\out_*.txt')):
    for l in open(f, encoding='utf-8').read().split('\n'):
        if not l.strip():
            continue
        n, v = l.split('\t', 1)
        tr[int(n)] = v.strip()
fixes = {1879: 'אי-ספיקת לב קונגסטיבית'}
tr.update(fixes)
bad = 0
out = []
for i, k in enumerate(keys, 1):
    v = tr.get(i)
    if not v:
        print('FALTA', i, k); bad += 1; continue
    v = v.replace('%3B', ';')
    if '\t' in v or '\n' in v:
        print('TAB', i); bad += 1
    if not re.search(r'[\u0590-\u05FF]', v) and not re.search(r'[A-Z0-9]', v):
        print('SIN HEBREO', i, v)
    out.append(k + '\t' + v)
print(len(out), 'filas', bad, 'problemas')
if not bad:
    open(base + r'\tools\translate\he\conditions_part1.tsv', 'w', encoding='utf-8', newline='\n').write('\n'.join(out) + '\n')
