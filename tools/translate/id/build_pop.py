import json, collections, os
os.chdir(os.path.dirname(os.path.abspath(__file__)))
p = '../../../ui/src/i18n/populations/es.json'
raw = open(p, 'rb').read()
es = json.loads(raw.decode('utf-8'), object_pairs_hook=collections.OrderedDict)
vals = {}
for line in open('pop_out.txt', encoding='utf-8').read().split('\n'):
    if line.strip():
        k, _, v = line.partition('\t'); vals[int(k)] = v.strip()
assert len(vals) == len(es), (len(vals), len(es))
out_d = collections.OrderedDict((k, vals[i]) for i, k in enumerate(es))
assert all(out_d.values())
text = json.dumps(out_d, ensure_ascii=False, indent=2)
print('es roundtrip', json.dumps(es, ensure_ascii=False, indent=2).strip() == raw.decode('utf-8').replace('\r\n', '\n').strip(), b'\r\n' in raw, raw.endswith(b'\n'))
eol = '\r\n' if b'\r\n' in raw else '\n'
out = text.replace('\n', eol) + (eol if raw.endswith(b'\n') else '')
open('../../../ui/src/i18n/populations/id.json', 'wb').write(out.encode('utf-8'))
print(len(out_d))
