"""Build ui/src/i18n/locales/hi.json from ui_*.tsv (key TAB json-string). Untranslated keys fall back to English (listed in missing_ui.txt)."""
import glob, json, os, re, sys
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.normpath(os.path.join(here, '..', '..', '..'))
os.chdir(root)
sys.path.insert(0, here)
import flat
tr = {}
for f in sorted(glob.glob(os.path.join(here, 'ui_*.tsv'))):
    for line in open(f, encoding='utf-8'):
        line = line.rstrip('\n')
        if not line: continue
        k, v = line.split('\t', 1)
        tr[k] = json.loads(v)
ph = re.compile(r'\{\{[^}]*\}\}|<\d+>|</\d+>|<\d+/>')
out = {}; missing = []; bad = []
keys = set()
for k, v in flat.L:
    key = k.replace('\x1f', '.'); keys.add(key)
    path = k.split('\x1f')
    if key in tr:
        t = tr[key]
        if sorted(ph.findall(t)) != sorted(ph.findall(v)): bad.append(('tags', key))
        if not t.strip(): bad.append(('empty', key))
    else:
        t = v; missing.append(key)
    d = out
    for p in path[:-1]: d = d.setdefault(p, {})
    d[path[-1]] = t
for k in tr:
    if k not in keys: bad.append(('unknown key', k))
text = json.dumps(out, ensure_ascii=False, indent=2)
open('ui/src/i18n/locales/hi.json', 'w', encoding='utf-8', newline='').write(text.replace('\n', '\r\n') + '\r\n')
open(os.path.join(here, 'missing_ui.txt'), 'w', encoding='utf-8').write('\n'.join(missing))
print('translated', len(tr), 'of', len(flat.L), 'missing', len(missing))
for b in bad: print('BAD', b)
