import json, re, os, glob, sys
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
sys.path.insert(0, here)
from loadtr import load_translations
trk = load_translations()

PH = re.compile(r'\{\{[^}]*\}\}|</?\d+/?>')
errs = 0
out_flat = {}
untranslated = []
for i, (k, v) in enumerate(items):
    t = trk.get(k)
    if t is None:
        t = v
        s = PH.sub('', v)
        if re.search(r'[A-Za-z]{2,}', s):
            untranslated.append((i, k, v))
    if sorted(PH.findall(v)) != sorted(PH.findall(t)):
        print('PLACEHOLDER MISMATCH', i, k, PH.findall(v), PH.findall(t))
        errs += 1
    if not t.strip():
        print('EMPTY', i, k)
        errs += 1
    if t.count('\n') != v.count('\n'):
        print('NEWLINES', i, k)
        errs += 1
    out_flat[k] = t

# nested rebuild with same order
def build(d, p=''):
    r = {}
    for k, v in d.items():
        if isinstance(v, dict):
            r[k] = build(v, p + k + '.')
        else:
            r[k] = out_flat[p + k]
    return r


out = build(en)
text = json.dumps(out, ensure_ascii=False, indent=2)
text = text.replace('\r\n', '\n').replace('\n', '\r\n')
dst = os.path.join(root, 'ui/src/i18n/locales/da.json')
with open(dst, 'w', encoding='utf8', newline='') as f:
    f.write(text)
    if open(os.path.join(root, 'ui/src/i18n/locales/en.json'), 'rb').read().endswith(b'\n'):
        f.write('\r\n')
print('written', len(items), 'errors', errs, 'untranslated-with-letters', len(untranslated))
for u in untranslated[:80]:
    print(u)
