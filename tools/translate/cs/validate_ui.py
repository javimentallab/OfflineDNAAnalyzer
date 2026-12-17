import json, re, os
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(here, '..', '..', '..'))
en = json.load(open(os.path.join(root, 'ui/src/i18n/locales/en.json'), encoding='utf8'))
raw = open(os.path.join(root, 'ui/src/i18n/locales/cs.json'), 'rb').read()
cs = json.loads(raw.decode('utf8'))
print('BOM' if raw.startswith(b'\xef\xbb\xbf') else 'no BOM', 'CRLF ok' if b'\r\n' in raw and raw.count(b'\n') == raw.count(b'\r\n') else 'LF mix')


def flat(d, p=''):
    for k, v in d.items():
        if isinstance(v, dict):
            yield from flat(v, p + k + '.')
        else:
            yield p + k, v


fe = dict(flat(en))
fc = dict(flat(cs))
exp = set()
for k in fe:
    if k.endswith('_other'):
        b = k[:-6]
        exp |= {b + '_few', b + '_many', k}
    else:
        exp.add(k)
print('missing', [k for k in exp if k not in fc][:10], 'extra', [k for k in fc if k not in exp][:10])
ph = lambda s: sorted(re.findall(r'\{\{[^}]*\}\}|</?\d+/?>|<[a-z]+[^>]*>', s))
bad = 0
same = []
for k, v in fc.items():
    base = k
    src = fe.get(k)
    if src is None:
        for suf in ('_few', '_many'):
            if k.endswith(suf):
                src = fe.get(k[:-len(suf)] + '_other')
    if src is None:
        print('nosrc', k); continue
    if not v.strip():
        print('EMPTY', k); bad += 1
    if ph(src) != ph(v):
        print('PH', k, ph(src), ph(v)); bad += 1
    if src.count(chr(10)) != v.count(chr(10)):
        print('NL', k); bad += 1
    if v == src and re.search(r'[A-Za-z]{4,}', re.sub(r'\{\{[^}]*\}\}', '', v)):
        same.append(k)
print('problems', bad)
print('identical-to-English (check names):', len(same))
print(same[:80])
