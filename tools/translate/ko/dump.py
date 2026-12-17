import json, re, collections, os
root = r'<repo>'
d = json.load(open(root + r'\ui\src\i18n\locales\en.json', encoding='utf-8'))

def walk(o, p=''):
    if isinstance(o, dict):
        for k, v in o.items():
            yield from walk(v, p + '.' + k if p else k)
    else:
        yield p, o

items = list(walk(d))
print(len(items))
# drop _one variants (ko only needs _other)
keep = [(p, v) for p, v in items if not p.endswith('_one')]
print('after dropping _one', len(keep))
uniq = collections.OrderedDict()
for p, v in keep:
    if not isinstance(v, str):
        print('non-str', p, type(v))
        continue
    uniq.setdefault(v, []).append(p)
print('unique', len(uniq), sum(len(v) for v in uniq))
needs = [v for v in uniq if re.search(r'[A-Za-z]{3,}', re.sub(r'\{\{.*?\}\}|<[^>]*>', '', v))]
print('need translate', len(needs), sum(len(v) for v in needs))
bs = [v for v in uniq if '\\' in v]
print('backslash', len(bs))
out = os.path.join(root, r'tools\translate\ko')
# chunks of ~9000 chars
chunks = []
cur = []; n = 0
for v in needs:
    cur.append(v); n += len(v) + 8
    if n > 9000:
        chunks.append(cur); cur = []; n = 0
if cur: chunks.append(cur)
idx = 0
for ci, ch in enumerate(chunks):
    with open(os.path.join(out, f'ui_in_{ci:03d}.txt'), 'w', encoding='utf-8', newline='\n') as f:
        for v in ch:
            f.write(f'{idx}|' + v.replace('\n', '\\n') + '\n')
            idx += 1
print('chunks', len(chunks), 'strings', idx)
json.dump(needs, open(os.path.join(out, 'ui_needs.json'), 'w', encoding='utf-8'), ensure_ascii=False)
