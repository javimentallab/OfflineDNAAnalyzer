import json, glob, re, collections, sys, os
here = os.path.dirname(os.path.abspath(__file__))
os.chdir(here)
en_path = '../../../ui/src/i18n/locales/en.json'
raw = open(en_path, 'rb').read()
d = json.loads(raw.decode('utf-8'), object_pairs_hook=collections.OrderedDict)
uniq = json.load(open('uniq.json', encoding='utf-8'))

def unesc(s):
    out = []; i = 0
    while i < len(s):
        c = s[i]
        if c == '\\' and i + 1 < len(s):
            n = s[i + 1]
            out.append({'n': '\n', 't': '\t', '\\': '\\'}.get(n, '\\' + n)); i += 2
        else:
            out.append(c); i += 1
    return ''.join(out)

tr = {}
for f in sorted(glob.glob('ui_out_*.txt')):
    data = open(f, encoding='utf-8', newline='').read().replace('\r\n', '\n')
    for ln, line in enumerate(data.split('\n'), 1):
        if not line: continue
        k, _, v = line.partition('\t')
        if not k.isdigit() or v == '':
            print('BAD', f, ln, line[:60]); continue
        if int(k) in tr: print('DUP', k)
        tr[int(k)] = unesc(v)
en_tr = {uniq[i]: t for i, t in tr.items() if i < len(uniq)}
missing = [u for u in uniq if u not in en_tr]

# flat to detect plural pairs
flat = {}
def w(o, p):
    for k, v in o.items():
        if isinstance(v, dict): w(v, p + k + '.')
        else: flat[p + k] = v
w(d, '')
def is_one(k): return k.endswith('_one') and k[:-4] + '_other' in flat

PH = re.compile(r'\{\{[^}]*\}\}|<\d+>|</\d+>|<\d+/>')
problems = 0
def conv(o, p=''):
    global problems
    res = collections.OrderedDict()
    for k, v in o.items():
        full = p + k
        if isinstance(v, dict):
            res[k] = conv(v, full + '.')
        else:
            if is_one(full): continue
            t = en_tr.get(v)
            if t is None:
                res[k] = v; continue
            a = sorted(PH.findall(v)); b = sorted(PH.findall(t))
            if a != b:
                problems += 1; print('PH MISMATCH', full, a, b)
            if v.count('\n') != t.count('\n'):
                problems += 1; print('NL MISMATCH', full)
            res[k] = t
    return res
out = conv(d)
print('problems', problems, 'missing', len(missing), [m[:50] for m in missing][:10])
text = json.dumps(out, ensure_ascii=False, indent=2)
t_en = json.dumps(d, ensure_ascii=False, indent=2)
print('en roundtrip equal:', t_en.strip() == raw.decode('utf-8').replace('\r\n', '\n').strip())
trail = raw.endswith(b'\n')
data = text.replace('\n', '\r\n') + ('\r\n' if trail else '')
if not missing and not problems and '--write' in sys.argv:
    open('../../../ui/src/i18n/locales/id.json', 'wb').write(data.encode('utf-8'))
    print('written id.json')
