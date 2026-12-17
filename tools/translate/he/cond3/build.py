import glob, re, sys
base = r'<repo>'
d = base + r'\tools\translate\he\cond3'
src = [l for l in open(base + r'\crates\dna-health\data\conditions\es.tsv', encoding='utf-8').read().split('\n') if l and not l.startswith('#')]
src = src[5200:]
keys = [l.split('\t')[0] for l in src]
tr = {}
for f in sorted(glob.glob(d + r'\out_*.txt')):
    for l in open(f, encoding='utf-8').read().split('\n'):
        if not l: continue
        n, v = l.split('\t', 1)
        tr[int(n)] = v
fix = [('ניוון שרירים spinal', 'ניוון שרירים שדרתי'), ('אלביאולרית', 'מכתשית'), ('פרוטאינוזיס alveolar ריאתית', 'פרוטאינוזיס מכתשית ריאתית'), ('spinal', 'שדרתי')]
errs = 0
out = []
for i, k in enumerate(keys, 1):
    v = tr.get(i)
    if v is None:
        print('falta', i); errs += 1; continue
    for a, b in fix: v = v.replace(a, b)
    if '\t' in v or not v.strip(): print('mal', i); errs += 1
    if re.fullmatch(r'[A-Za-z ,]+', v): print('inglés?', i, v)
    out.append(k + '\t' + v)
print(len(keys), len(tr), errs)
if not errs:
    open(base + r'\tools\translate\he\conditions_part3.tsv', 'w', encoding='utf-8', newline='\n').write('\n'.join(out) + '\n')
