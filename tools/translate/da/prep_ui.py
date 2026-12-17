import json, re, os, collections
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(here, '..', '..', '..'))
d = json.load(open(os.path.join(root, 'ui/src/i18n/locales/en.json'), encoding='utf8'))


def flat(d, p=''):
    for k, v in d.items():
        if isinstance(v, dict):
            yield from flat(v, p + k + '.')
        else:
            yield p + k, v


it = list(flat(d))
print(len(it))
print('backslash', sum('\\' in v for k, v in it), 'tab', sum('\t' in v for k, v in it), 'nl', sum('\n' in v for k, v in it),
      'dq', sum('"' in v for k, v in it), 'lt', sum('<' in v for k, v in it), 'nonstr', sum(not isinstance(v, str) for k, v in it))
print(collections.Counter(k.split('.')[0] for k, v in it).most_common(40))
print(sum(len(v) for k, v in it))
print([(k, v) for k, v in it if '\\' in v][:3])
print(sorted(set(k.rsplit('_', 1)[1] for k, v in it if re.search(r'_(one|other|few|many|zero|two)$', k))))


def need(v):
    s = re.sub(r'\{\{[^}]*\}\}|</?\d+/?>', '', v)
    return bool(re.search(r'[A-Za-z]{2,}', s))


todo = [(i, k, v) for i, (k, v) in enumerate(it) if need(v)]
print('todo', len(todo))
chunks = []
cur = []
n = 0
for t in todo:
    l = len(t[1]) + len(t[2]) + 10
    if n + l > 16000 and cur:
        chunks.append(cur); cur = []; n = 0
    cur.append(t); n += l
chunks.append(cur)
for ci, c in enumerate(chunks):
    with open(os.path.join(here, 'in_ui_%02d.txt' % ci), 'w', encoding='utf8', newline='\n') as f:
        for i, k, v in c:
            f.write('%d\t%s\t%s\n' % (i, k, v.replace('\n', '\\n')))
print(len(chunks))
