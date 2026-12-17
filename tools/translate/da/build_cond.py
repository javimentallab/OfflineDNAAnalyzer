"""Join cout_NN.txt (index<TAB>Danish) into crates/dna-health/data/conditions/da.tsv.
Untranslated lines are kept in English only when the chunk is missing, and reported."""
import glob, os
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(here, '..', '..', '..'))
keys = [l.rstrip('\n') for l in open(os.path.join(here, 'cond_keys.txt'), encoding='utf8') if l.strip()]
tr = {}
bad = 0
for f in sorted(glob.glob(os.path.join(here, 'cout_*.txt')) + glob.glob(os.path.join(here, 'cauto_*.txt'))):
    for line in open(f, encoding='utf8'):
        line = line.rstrip('\n')
        if not line:
            continue
        p = line.split('\t')
        if len(p) != 2 or not p[1].strip() or not p[0].isdigit():
            bad += 1
            continue
        tr[int(p[0])] = p[1].strip()
missing = [i for i in range(len(keys)) if i not in tr]
rows = {}
for i, k in enumerate(keys):
    if i in tr:
        rows.setdefault(k.lower(), (k, tr[i]))
out = os.path.join(root, 'crates', 'dna-health', 'data', 'conditions', 'da.tsv')
with open(out, 'w', encoding='utf-8', newline='\n') as fh:
    for en, t in sorted(rows.values(), key=lambda r: r[0].lower()):
        fh.write(f'{en}\t{t}\n')
print(f'{len(rows)} translations, {bad} bad lines, {len(missing)} missing (first {missing[:3]}) -> {out}')
