import json, collections
raw = open('../../../ui/src/i18n/locales/en.json', 'rb').read().decode('utf-8')
d = json.loads(raw, object_pairs_hook=collections.OrderedDict)
flat = {}
def w(o, p):
    for k, v in o.items():
        if isinstance(v, dict): w(v, p + k + '.')
        else: flat[p + k] = v
w(d, '')
def is_one(k): return k.endswith('_one') and k[:-4] + '_other' in flat
uniq = []
seen = set()
for k, v in flat.items():
    if is_one(k): continue
    if v not in seen:
        seen.add(v); uniq.append(v)
json.dump(uniq, open('uniq.json', 'w', encoding='utf-8'), ensure_ascii=False)
def esc(s): return s.replace('\\', '\\\\').replace('\n', '\\n').replace('\t', '\\t')
chunks = []; cur = []; n = 0
for i, u in enumerate(uniq):
    line = f'{i}\t{esc(u)}'
    if n + len(line) > 16000 and cur:
        chunks.append(cur); cur = []; n = 0
    cur.append(line); n += len(line) + 1
chunks.append(cur)
for j, c in enumerate(chunks):
    open(f'ui_in_{j:02d}.txt', 'w', encoding='utf-8', newline='\n').write('\n'.join(c) + '\n')
print(len(uniq), len(chunks))
