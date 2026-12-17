import json, glob, os
here = os.path.dirname(os.path.abspath(__file__))
root = os.path.abspath(os.path.join(here, '..', '..', '..'))
d = json.load(open(os.path.join(root, 'ui/src/i18n/locales/en.json'), encoding='utf8'))


def flat(d, p=''):
    for k, v in d.items():
        if isinstance(v, dict):
            yield from flat(v, p + k + '.')
        else:
            yield p + k, v


cur = dict(flat(d))
seen = set()
for f in sorted(glob.glob(os.path.join(here, 'in_ui_*.txt'))):
    for line in open(f, encoding='utf8'):
        a, k, v = line.rstrip('\n').split('\t', 2)
        seen.add(k)
        if k not in cur:
            print('REMOVED', k)
        elif cur[k].replace('\n', '\\n') != v:
            print('CHANGED', k, '\n  was', v, '\n  now', cur[k])
new = [k for k in cur if k not in seen]
print(len(new), [(k, cur[k]) for k in new if any(c.isalpha() for c in cur[k])])
