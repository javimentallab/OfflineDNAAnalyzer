import json, glob, re, collections, sys
here = '.'
en_path = '../../../ui/src/i18n/locales/en.json'
raw = open(en_path, 'rb').read()
d = json.loads(raw.decode('utf-8'), object_pairs_hook=collections.OrderedDict)
uniq = json.load(open('uniq_old.json', encoding='utf-8'))
newu = json.load(open('uniq.json', encoding='utf-8'))
flat = json.load(open('flat.json', encoding='utf-8'))

def unesc(s):
    out = []; i = 0
    while i < len(s):
        c = s[i]
        if c == '\\' and i + 1 < len(s):
            n = s[i+1]
            out.append({'n': '\n', 't': '\t', '\\': '\\'}.get(n, '\\' + n)); i += 2
        else:
            out.append(c); i += 1
    return ''.join(out)

tr = {}
for f in sorted(glob.glob('ui_out_*.txt')):
    for ln, line in enumerate(open(f, encoding='utf-8').read().split('\n'), 1):
        if not line.strip(): continue
        k, _, v = line.partition('\t')
        if not k.isdigit() or not v:
            print('BAD', f, ln, line[:60]); continue
        tr[int(k)] = unesc(v)
en_tr = {uniq[i]: t for i, t in tr.items()}
for line in open('extra.tsv', encoding='utf-8').read().split(chr(10)):
    if line.strip():
        a, _, b = line.partition(chr(9)); en_tr[a] = b
missing = [u for u in newu if u not in en_tr]
uniq = newu

if '--check' in sys.argv and missing: pass

PH = re.compile(r'\{\{[^}]*\}\}|<\d+>|</\d+>|<\d+/>|\\n')
problems = 0
def conv(o):
    global problems
    if isinstance(o, dict):
        return collections.OrderedDict((k, conv(v)) for k, v in o.items())
    if isinstance(o, str):
        i = o[:30]
        t = en_tr.get(o)
        if t is None: return o
        a = sorted(PH.findall(o)); b = sorted(PH.findall(t))
        if a != b:
            problems += 1; print('PH MISMATCH', i, a, b)
        if o.count('\n') != t.count('\n'):
            problems += 1; print('NL MISMATCH', i)
        return t
    return o
nl = conv(d)
print('problems', problems, 'missing', len(missing), [m[:40] for m in missing][:10])
text = json.dumps(nl, ensure_ascii=False, indent=2)
# check formatting with english
t_en = json.dumps(d, ensure_ascii=False, indent=2)
eol = b'\r\n' if b'\r\n' in raw else b'\n'
print('en roundtrip equal (ignoring eol, trailing nl):', t_en.strip() == raw.decode('utf-8').replace('\r\n', '\n').strip(), eol)
trail = raw.endswith(b'\n')
data = text.replace('\n', '\r\n') + ('\r\n' if trail else '')
if not missing and not problems and '--write' in sys.argv:
    open('../../../ui/src/i18n/locales/nl.json', 'wb').write(data.encode('utf-8'))
    print('written nl.json')
