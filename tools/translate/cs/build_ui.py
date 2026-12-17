import json, re, os, sys, glob
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(here, '..', '..', '..'))
en = json.load(open(os.path.join(root, 'ui/src/i18n/locales/en.json'), encoding='utf8'))


def flat(d, p=''):
    for k, v in d.items():
        if isinstance(v, dict):
            yield from flat(v, p + k + '.')
        else:
            yield p + k, v


items = list(flat(en))
exp = []
for k, v in items:
    if k.endswith('_one'):
        exp.append((k, v))
    elif k.endswith('_other'):
        b = k[:-6]
        exp.append((b + '_few', v)); exp.append((b + '_many', v)); exp.append((k, v))
    else:
        exp.append((k, v))


def need(v):
    s = re.sub(r'\{\{[^}]*\}\}|</?\d+/?>', '', v)
    return bool(re.search(r'[A-Za-z]{2,}', s))


todo = [(k, v) for k, v in exp if need(v)]
todo_d = dict(todo)
NL = chr(10)
TAB = chr(9)
trans = {}
known = set(k for k, v in exp)
chunk_files = sorted(glob.glob(os.path.join(here, 'ui_in_*.txt')))
missing_chunks = []
for cf in chunk_files:
    n = re.search(r'ui_in_(\d+)', cf).group(1)
    of = os.path.join(here, 'ui_out_%s.txt' % n)
    if not os.path.exists(of):
        missing_chunks.append(n)
        continue
    a = open(cf, encoding='utf8').read().split(NL)
    if a and a[-1] == '':
        a = a[:-1]
    b = open(of, encoding='utf8').read().split(NL)
    if b and b[-1] == '':
        b = b[:-1]
    assert len(a) == len(b), (n, len(a), len(b))
    cur = None
    for line, t in zip(a, b):
        k = line.split(TAB, 1)[0] if TAB in line else None
        if k is not None and k in known and k not in trans:
            cur = k
            trans[cur] = t
        else:
            trans[cur] += NL + t
untranslated = [k for k, v in todo if k not in trans]
print('untranslated keys:', len(untranslated), untranslated[:5])
with open(os.path.join(here, 'untranslated.txt'), 'w', encoding='utf8', newline=NL) as f:
    for k in untranslated:
        f.write(k + TAB + todo_d[k].replace(NL, '|N|') + NL)

# rebuild nested structure in original order, plural expanded


def build(d, p=''):
    out = {}
    for k, v in d.items():
        if isinstance(v, dict):
            out[k] = build(v, p + k + '.')
        else:
            key = p + k
            if key.endswith('_other'):
                b = key[:-6]
                kb = k[:-6]
                for suf in ('_few', '_many'):
                    out[kb + suf] = trans.get(b + suf, v)
                out[k] = trans.get(key, v)
            else:
                out[k] = trans.get(key, v)
    return out


res = build(en)
raw = open(os.path.join(root, 'ui/src/i18n/locales/en.json'), 'rb').read()
indent = 2
m = re.search(rb'\n( +)"', raw)
if m:
    indent = len(m.group(1))
text = json.dumps(res, ensure_ascii=False, indent=indent)
text = text.replace(NL, chr(13) + NL)
if raw.endswith(b'\r\n'):
    text += chr(13) + NL
dst = os.path.join(root, 'ui/src/i18n/locales/cs.json')
with open(dst, 'w', encoding='utf8', newline='') as f:
    f.write(text)
print('written', dst, 'translated', len(trans), 'of', len(todo), 'missing chunks', missing_chunks)
