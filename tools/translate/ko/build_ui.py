"""Join ui_out_*.txt into ui/src/i18n/locales/ko.json (fallback: English text where untranslated).
Usage: python -I -X utf8 build_ui.py [--strict]
"""
import json, re, os, glob, sys, collections

root = r'<repo>'
here = os.path.join(root, r'tools\translate\ko')
en = json.load(open(root + r'\ui\src\i18n\locales\en.json', encoding='utf-8'), object_pairs_hook=collections.OrderedDict)
needs = json.load(open(os.path.join(here, 'ui_needs.json'), encoding='utf-8'))

tr = {}
for f in sorted(glob.glob(os.path.join(here, 'ui_out_*.txt'))):
    for line in open(f, encoding='utf-8').read().split('\n'):
        if not line.strip():
            continue
        m = re.match(r'(\d+)\|(.*)$', line)
        if not m:
            print('bad line', f, line[:60]); continue
        tr[int(m.group(1))] = m.group(2).replace('\\n', '\n')

by_en = {}
bad = []
for i, v in tr.items():
    if i >= len(needs):
        bad.append(('idx', i)); continue
    src = needs[i]
    # placeholders must match
    ph = lambda s: sorted(re.findall(r'\{\{.*?\}\}|<[^>]*>', s))
    if ph(src) != ph(v):
        bad.append(('placeholder', i, src[:60], v[:60]))
    if src.count('\n') != v.count('\n'):
        bad.append(('newlines', i, src.count('\n'), v.count('\n')))
    by_en[src] = v
print('translated', len(tr), 'of', len(needs), 'problems', len(bad))
for b in bad[:30]:
    print(b)

untranslated = 0
total_need = 0
def conv(o):
    global untranslated, total_need
    out = collections.OrderedDict()
    for k, v in o.items():
        if isinstance(v, dict):
            out[k] = conv(v)
        elif k.endswith('_one'):
            continue
        else:
            if v in by_en:
                out[k] = by_en[v]
            else:
                out[k] = v
                if v in needs_set:
                    untranslated += 1
    return out

needs_set = set(needs)
res = conv(en)
for l in open(os.path.join(here,'ui_keys.tsv'),encoding='utf-8').read().splitlines():
    if not l: continue
    k,v=l.split(chr(9)); d=res
    ps=k.split('.')
    for x in ps[:-1]: d=d[x]
    d[ps[-1]]=v
print('untranslated strings (leaf keys still English):', untranslated)
out = os.path.join(root, r'ui\src\i18n\locales\ko.json')
txt = json.dumps(res, ensure_ascii=False, indent=2)
open(out, 'w', encoding='utf-8', newline='').write(txt.replace('\n', '\r\n') + '\r\n')
print('written', out)
