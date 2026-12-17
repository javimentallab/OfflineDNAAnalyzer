import json
R = '<repo>/'


def tsv(p):
    b = open(R + p, 'rb').read()
    assert not b.startswith(b'\xef\xbb\xbf'), p
    if 'es.tsv' in p:
        b = b.replace(b'\r', b'')
    else:
        assert b'\r' not in b, p
    return [l.split('\t') for l in b.decode('utf8').split('\n') if l != '']


for d in ['crates/dna-health/data/fda', 'crates/dna-polygenic/data/traits', 'crates/dna-traits/data/gwas',
          'crates/dna-archaic/data/effects', 'crates/dna-health/data/defences', 'crates/dna-history/data/texts']:
    a = tsv(d + '/es.tsv')
    b = tsv(d + '/nb.tsv')
    ok = len(a) == len(b) and all(len(x) == len(y) and (x[0] == y[0] or x[0].startswith('#')) for x, y in zip(a, b))
    print(d, len(b), ok, 'empty', sum(1 for r in b for c in r[1:] if not c.strip() and not r[0].startswith('#')))
a = json.load(open(R + 'ui/src/i18n/populations/es.json', encoding='utf8'))
b = json.load(open(R + 'ui/src/i18n/populations/nb.json', encoding='utf8'))
print('pop', list(a) == list(b), all(b.values()))
o = [l.split('\t') for l in open(R + 'crates/dna-haplo/data/origins/nb.tsv', encoding='utf8').read().split('\n') if l]
print('origins', len(o), set(len(r) for r in o))
