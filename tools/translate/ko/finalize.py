import json, os, glob, re, collections
root = r'<repo>'
here = os.path.join(root, 'tools', 'translate', 'ko')

# populations
es = json.load(open(os.path.join(root, 'ui/src/i18n/populations/es.json'), encoding='utf-8'), object_pairs_hook=collections.OrderedDict)
pop = dict(l.split('\t') for l in open(os.path.join(here, 'pop.tsv'), encoding='utf-8').read().split('\n') if l)
missing = [k for k in es if k not in pop]
extra = [k for k in pop if k not in es]
print('pop missing', missing, 'extra', extra)
out = collections.OrderedDict((k, pop.get(k, es[k])) for k in es)
txt = json.dumps(out, ensure_ascii=False, indent=2)
nl = '\r\n' if '\r\n' in open(os.path.join(root, 'ui/src/i18n/populations/es.json'), encoding='utf-8', newline='').read() else '\n'
open(os.path.join(root, 'ui/src/i18n/populations/ko.json'), 'w', encoding='utf-8', newline='').write(txt.replace('\n', nl) + nl)
print('pop written', len(out), repr(nl))

# TSV checks
pairs = {
 'crates/dna-health/data/fda': 'es', 'crates/dna-polygenic/data/traits': 'es', 'crates/dna-traits/data/gwas': 'es',
 'crates/dna-archaic/data/effects': 'en', 'crates/dna-health/data/defences': 'en', 'crates/dna-history/data/texts': 'en',
}
for d, ref in pairs.items():
    a = open(os.path.join(root, d, ref + '.tsv'), encoding='utf-8').read().split('\n')
    b = open(os.path.join(root, d, 'ko.tsv'), encoding='utf-8').read()
    assert not b.startswith('\ufeff') and '\r' not in b, d
    b = b.split('\n')
    a = [l for l in a if l]; b = [l for l in b if l]
    ka = [l.split('\t') for l in a]; kb = [l.split('\t') for l in b]
    ca = [len(x) for x in ka]; cb = [len(x) for x in kb]
    ok = len(a) == len(b)
    # rows with comments are allowed to differ in text; compare key columns of non-comment rows
    na = [x for x in ka if not x[0].startswith('#')]; nb = [x for x in kb if not x[0].startswith('#')]
    keys_ok = [x[0] for x in na] == [x[0] for x in nb] if ref == 'en' and d.endswith(('effects', 'defences', 'texts')) else True
    cols_ok = [len(x) for x in na] == [len(x) for x in nb]
    print(d, len(a), len(b), 'lines ok', ok, 'cols ok', cols_ok, 'ids ok', keys_ok)
# fda keys must match es exactly (English keys)
for d in ['crates/dna-health/data/fda']:
    ka = [l.split('\t')[0] for l in open(os.path.join(root, d, 'es.tsv'), encoding='utf-8').read().split('\n') if l]
    kb = [l.split('\t')[0] for l in open(os.path.join(root, d, 'ko.tsv'), encoding='utf-8').read().split('\n') if l]
    print('fda keys equal', ka == kb)
# origins normalise to 5 columns
p = os.path.join(root, 'crates/dna-haplo/data/origins/ko.tsv')
rows = [l.split('\t') for l in open(p, encoding='utf-8').read().split('\n') if l]
rows = [r + [''] * (5 - len(r)) for r in rows]
assert all(len(r) == 5 for r in rows)
open(p, 'w', encoding='utf-8', newline='').write(''.join('\t'.join(r) + '\n' for r in rows))
print('origins', len(rows))
# terminology fix
for f in glob.glob(os.path.join(here, 'ui_out_*.txt')) + [os.path.join(here, 'readme_ko.md')]:
    t = open(f, encoding='utf-8').read()
    if '줄무늬토기' in t:
        open(f, 'w', encoding='utf-8', newline='').write(t.replace('줄무늬토기', '끈무늬토기'))
        print('fixed term in', os.path.basename(f))
for f in [os.path.join(root, 'README.ko.md')]:
    t = open(f, encoding='utf-8', newline='').read()
    open(f, 'w', encoding='utf-8', newline='').write(t.replace('줄무늬토기', '끈무늬토기'))
